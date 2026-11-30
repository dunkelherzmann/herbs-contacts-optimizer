//! Undo and Redo for the contacts. Nothing tells this module what changed: it compares the address
//! book with how it last was, whenever nothing is open over it, so no way of changing contacts can be
//! forgotten. What a work view did (a step, the wizard, the check) is one thing to undo.

use crate::ui::{AppState, Book};
use hco_core::Contact;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// An address book's identity while the app runs: two of the same name are not the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BookId(u64);

impl Default for BookId {
    fn default() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        BookId(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

/// The contacts at one moment. Those that did not change since the moment before are shared with it.
type Moment = Arc<Vec<Arc<Contact>>>;

/// How many steps can be undone.
const KEPT: usize = 50;

pub(crate) struct History {
    now: Moment,
    /// As last opened, saved or exported: going back to it, nothing is unsaved.
    clean: Option<Moment>,
    past: Vec<(Moment, String)>,
    future: Vec<(Moment, String)>,
}

fn same(moment: &Moment, contacts: &[Contact]) -> bool {
    moment.len() == contacts.len() && moment.iter().zip(contacts).all(|(a, b)| **a == *b)
}

fn moment(contacts: &[Contact], before: &[Arc<Contact>]) -> Moment {
    // Deletions shift what follows, so a contact is looked for a little further on too.
    let mut at = 0;
    let made = contacts.iter().map(|c| match before[at.min(before.len())..].iter().take(64).position(|b| **b == *c) {
        Some(found) => {
            at += found + 1;
            before[at - 1].clone()
        }
        None => Arc::new(c.clone()),
    });
    Arc::new(made.collect())
}

impl History {
    fn new(book: &Book) -> Self {
        let now = moment(&book.contacts, &[]);
        History { clean: (!book.changed).then(|| now.clone()), now, past: Vec::new(), future: Vec::new() }
    }

    fn note(&mut self, book: &Book, what: &str) {
        if !same(&self.now, &book.contacts) {
            let next = moment(&book.contacts, &self.now);
            self.past.push((std::mem::replace(&mut self.now, next), what.to_string()));
            if self.past.len() > KEPT {
                self.past.remove(0);
            }
            self.future.clear();
        }
        if !book.changed {
            self.clean = Some(self.now.clone());
        }
    }

    /// Goes one step back (or forward); returns what was undone or redone.
    fn go(&mut self, book: &mut Book, back: bool) -> Option<String> {
        let (from, to) = if back { (&mut self.past, &mut self.future) } else { (&mut self.future, &mut self.past) };
        let (there, what) = from.pop()?;
        to.push((std::mem::replace(&mut self.now, there), what.clone()));
        book.contacts = self.now.iter().map(|c| (**c).clone()).collect();
        book.changed = !self.clean.as_ref().is_some_and(|clean| Arc::ptr_eq(clean, &self.now) || same(clean, &book.contacts));
        Some(what)
    }
}

impl AppState {
    /// Keeps what changed since the last look, once nothing is open over the list.
    pub(crate) fn note_changes(&mut self) {
        let open: Vec<BookId> = self.books.iter().map(|b| b.id).collect();
        self.histories.retain(|id, _| open.contains(id));
        let closed = self.no_dialog();
        for book in &self.books {
            // While something is open, only an address book not seen before is looked at.
            match self.histories.get_mut(&book.id) {
                Some(history) if closed => history.note(book, &self.status),
                Some(_) => {}
                None => {
                    self.histories.insert(book.id, History::new(book));
                }
            }
        }
    }

    /// What Undo (or Redo) would take back (or do again), if anything.
    pub fn can_go(&self, back: bool) -> Option<&str> {
        let history = self.histories.get(&self.books.get(self.current)?.id)?;
        (if back { &history.past } else { &history.future }).last().map(|(_, what)| what.as_str())
    }

    /// Undo, or Redo.
    pub fn go(&mut self, back: bool) {
        if !self.no_dialog() {
            return;
        }
        let Some(book) = self.books.get_mut(self.current) else { return };
        let Some(history) = self.histories.get_mut(&book.id) else { return };
        // A change of this very frame is kept first, so it isn't lost under the step back.
        history.note(book, &self.status);
        let count = book.contacts.len();
        let Some(what) = history.go(book, back) else { return };
        if book.contacts.len() != count {
            // The ticks and the selection are places, which have moved.
            self.selected = None;
            self.checked.clear();
        }
        self.status = format!("{}: {what}", if back { "Undone" } else { "Done again" });
    }
}

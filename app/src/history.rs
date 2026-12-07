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

/// A step that changed two address books at once: Copy To or Move To.
#[derive(Clone, Copy)]
struct Link {
    /// The same number in both.
    id: u64,
    other: BookId,
    moving: bool,
    /// Whether this side is where the contacts came from.
    source: bool,
}

struct Change {
    /// The contacts on the other side of the change.
    there: Moment,
    what: String,
    link: Option<Link>,
}

pub(crate) struct History {
    now: Moment,
    /// As last opened, saved or exported: going back to it, nothing is unsaved.
    clean: Option<Moment>,
    past: Vec<Change>,
    future: Vec<Change>,
    /// How many duplicates there are now, once counted.
    duplicates: Option<usize>,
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
        History { clean: (!book.changed).then(|| now.clone()), now, past: Vec::new(), future: Vec::new(), duplicates: None }
    }

    /// Adds the change that led to the contacts as they are.
    fn step(&mut self, book: &Book, what: &str, link: Option<Link>) {
        let next = moment(&book.contacts, &self.now);
        self.past.push(Change { there: std::mem::replace(&mut self.now, next), what: what.to_string(), link });
        if self.past.len() > KEPT {
            self.past.remove(0);
        }
        self.future.clear();
        self.duplicates = None;
    }

    /// Keeps what changed. With `put_back`, a number came back: that takes its deletion off the list.
    fn note(&mut self, book: &mut Book, what: &str, put_back: bool) -> bool {
        let changed = !same(&self.now, &book.contacts);
        if changed && put_back && self.take_back(&book.contacts) {
            book.changed = !self.is_clean();
        } else if changed {
            self.step(book, what, None);
        }
        // Changed and taken back while a view was open: nothing is unsaved.
        if !changed && book.changed && self.is_clean() {
            book.changed = false;
        }
        if !book.changed {
            self.clean = Some(self.now.clone());
        }
        changed
    }

    fn is_clean(&self) -> bool {
        self.clean.as_ref().is_some_and(|clean| Arc::ptr_eq(clean, &self.now) || **clean == *self.now)
    }

    /// Takes the one change that the contacts are now without off the list, wherever it stands there.
    fn take_back(&mut self, contacts: &[Contact]) -> bool {
        let differ = |a: &Moment, b: &[Contact]| -> Option<usize> {
            let mut at = (0..b.len()).filter(|&i| *a[i] != b[i]);
            let first = at.next()?;
            at.next().is_none().then_some(first)
        };
        if self.now.len() != contacts.len() {
            return false;
        }
        let Some(at) = differ(&self.now, contacts) else { return false };
        let without = self.now[at].clone();
        for step in (0..self.past.len()).rev() {
            let before = &self.past[step].there;
            if before.len() != contacts.len() {
                return false;
            }
            if *before[at] == contacts[at] {
                let after = self.past.get(step + 1).map_or(&self.now, |change| &change.there);
                // The deletion changed this contact and no other, or it isn't the step looked for.
                if (0..contacts.len()).any(|i| i != at && before[i] != after[i]) {
                    return false;
                }
                let restored = before[at].clone();
                let change = self.past.remove(step);
                if step == self.past.len() {
                    // The last change: as Undo, so Redo deletes the number again.
                    self.future.push(Change { there: std::mem::replace(&mut self.now, change.there), ..change });
                } else {
                    let with = |moment: &Moment| -> Moment {
                        let mut contacts = (**moment).clone();
                        contacts[at] = restored.clone();
                        Arc::new(contacts)
                    };
                    for later in &mut self.past[step..] {
                        later.there = with(&later.there);
                    }
                    self.now = with(&self.now);
                    self.future.clear();
                }
                self.duplicates = None;
                return true;
            }
            if before[at] != without {
                return false;
            }
        }
        false
    }

    fn next(&self, back: bool) -> Option<&Change> {
        (if back { &self.past } else { &self.future }).last()
    }

    /// Goes one step back (or forward); returns what was undone or redone.
    fn go(&mut self, book: &mut Book, back: bool) -> Option<String> {
        let (from, to) = if back { (&mut self.past, &mut self.future) } else { (&mut self.future, &mut self.past) };
        let change = from.pop()?;
        let what = change.what.clone();
        to.push(Change { there: std::mem::replace(&mut self.now, change.there), ..change });
        book.contacts = self.now.iter().map(|c| (**c).clone()).collect();
        book.changed = !self.is_clean();
        self.duplicates = None;
        Some(what)
    }
}

impl AppState {
    /// Keeps what changed since the last look, once nothing is open over the list. True when something did.
    pub(crate) fn note_changes(&mut self) -> bool {
        let open: Vec<BookId> = self.books.iter().map(|b| b.id).collect();
        self.histories.retain(|id, _| open.contains(id));
        let closed = self.no_dialog();
        let mut changed = false;
        for book in &mut self.books {
            // While something is open, only an address book not seen before is looked at.
            match self.histories.get_mut(&book.id) {
                Some(history) if closed => changed |= history.note(book, &self.status, self.put_back),
                Some(_) => {}
                None => {
                    self.histories.insert(book.id, History::new(book));
                    changed = true;
                }
            }
        }
        if closed {
            self.put_back = false;
        }
        changed
    }

    /// How many exact duplicates the address book shown has.
    pub(crate) fn duplicate_count(&mut self) -> usize {
        let Some(book) = self.books.get(self.current) else { return 0 };
        let Some(history) = self.histories.get_mut(&book.id) else { return 0 };
        *history.duplicates.get_or_insert_with(|| hco_core::optimize::duplicate_groups(&book.contacts).iter().map(|group| group.len() - 1).sum())
    }

    /// Copies or moves the ticked contacts of the address book shown to another one, or to a new one, as one
    /// step of both.
    pub fn transfer(&mut self, to: Option<BookId>, moving: bool) {
        let Some(from) = self.books.get(self.current).map(|book| book.id) else { return };
        let mut places: Vec<usize> = self.checked.iter().copied().filter(|&at| at < self.books[self.current].contacts.len()).collect();
        places.sort_unstable();
        if places.is_empty() {
            return;
        }
        let fresh = to.is_none();
        let to = to.unwrap_or_else(|| {
            let free = |name: &String| !self.books.iter().any(|book| book.name == *name);
            let name = std::iter::once("New Address Book".to_string()).chain((2..).map(|n| format!("New Address Book {n}"))).find(free).unwrap_or_default();
            let book = Book { id: BookId::default(), name, path: None, format: hco_core::Format::VCard3, contacts: Vec::new(), changed: false };
            let id = book.id;
            self.books.push(book);
            id
        });
        // What changed until now is a step of its own.
        self.dialog = crate::ui::Dialog::None;
        self.note_changes();
        let Some(target) = self.books.iter().position(|book| book.id == to && to != from) else { return };
        let chosen: Vec<Contact> = places.iter().map(|&at| self.books[self.current].contacts[at].clone()).collect();
        let many = crate::ui::count(chosen.len(), "contact");
        self.books[target].contacts.extend(chosen);
        self.books[target].changed = true;
        if moving {
            let mut at = 0;
            self.books[self.current].contacts.retain(|_| {
                at += 1;
                places.binary_search(&(at - 1)).is_err()
            });
            self.books[self.current].changed = true;
            self.selected = None;
            self.checked.clear();
        }
        let keep = if fresh { " Export it to keep it." } else { "" };
        self.status = format!("{} {many} to {}.{keep}", if moving { "Moved" } else { "Copied" }, self.books[target].name);
        let BookId(id) = BookId::default();
        for (book, other, source) in [(self.current, to, true), (target, from, false)] {
            let book = &self.books[book];
            if let Some(history) = self.histories.get_mut(&book.id) {
                history.step(book, &self.status, Some(Link { id, other, moving, source }));
            }
        }
    }

    /// What Undo (or Redo) would take back (or do again), if anything.
    pub fn can_go(&self, back: bool) -> Option<&str> {
        let history = self.histories.get(&self.books.get(self.current)?.id)?;
        history.next(back).map(|change| change.what.as_str())
    }

    /// Undo, or Redo.
    pub fn go(&mut self, back: bool) {
        if !self.no_dialog() {
            return;
        }
        // A change of this very frame is kept first, so it isn't lost under the step back.
        self.note_changes();
        let Some(here) = self.books.get(self.current) else { return };
        let Some(link) = self.histories.get(&here.id).and_then(|history| history.next(back)).map(|change| change.link) else { return };
        let mut both = vec![self.current];
        if let Some(link) = link {
            let other = self.books.iter().position(|book| book.id == link.other);
            let ready = |history: &History| history.next(back).and_then(|change| change.link).is_some_and(|there| there.id == link.id);
            match other {
                Some(at) if self.histories.get(&link.other).is_some_and(ready) => both.push(at),
                // On one side alone contacts would be lost or doubled.
                Some(at) if !back || self.histories.get(&link.other).is_some_and(|history| history.past.iter().any(|change| change.link.is_some_and(|there| there.id == link.id))) => {
                    self.status = if back { format!("Take back what was done since in {} first.", self.books[at].name) } else { format!("{} has changed since, so this can't be done again.", self.books[at].name) };
                    return;
                }
                // Taking contacts away here, with the address book that had them closed, could lose them.
                _ if link.moving && link.source != back => {
                    self.status = "The other address book of this move is closed or has too many changes since, so it stays as it is.".into();
                    return;
                }
                _ => {}
            }
        }
        let count = here.contacts.len();
        let mut done = None;
        for at in both {
            let book = &mut self.books[at];
            let Some(history) = self.histories.get_mut(&book.id) else { continue };
            let what = history.go(book, back);
            done = done.or(what);
        }
        let Some(what) = done else { return };
        if self.books[self.current].contacts.len() != count {
            // The ticks and the selection are places, which have moved.
            self.selected = None;
            self.checked.clear();
        }
        self.status = format!("{}: {what}", if back { "Undone" } else { "Done again" });
    }
}

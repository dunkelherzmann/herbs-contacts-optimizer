//! The whole window: Main Menu and toolbar, address books, the contact list, the selected contact,
//! the status bar and the dialogs (About, duplicates, errors).

use crate::editor::Editor;
use crate::history::{BookId, History};
use crate::numbers;
use crate::theme;
use crate::toolbox::{self, Step, Wizard};
use crate::{APP_NAME, AUTHOR, ICON_PNG, PROJECT_URL, TAGLINE, VERSION};
use egui::{Align, Button, Color32, Key, KeyboardShortcut, Label, Layout, Modifiers, RichText, Sense};
use egui_extras::{Column, TableBuilder};
use hco_core::answers::Service;
use hco_core::filter::{Field, Filter, Rule};
use hco_core::{optimize, text::plain, Contact, Format, Typed};
use std::collections::{BTreeSet, HashSet};
use std::path::PathBuf;

const SAVE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);
/// How the delete key is written in menus and hover texts.
const DELETE_KEY: &str = if cfg!(target_os = "macos") { "⌫" } else { "Del" };
/// Keep on Top: ⌃⌘T on the Mac, Ctrl+Alt+T on Windows; Ctrl+Shift+T on Linux, where Ctrl+Alt+T opens a terminal.
#[cfg(target_os = "macos")]
const KEEP_ON_TOP: KeyboardShortcut = KeyboardShortcut::new(Modifiers { ctrl: true, ..Modifiers::COMMAND }, Key::T);
#[cfg(target_os = "linux")]
const KEEP_ON_TOP: KeyboardShortcut = KeyboardShortcut::new(Modifiers { shift: true, ..Modifiers::COMMAND }, Key::T);
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
const KEEP_ON_TOP: KeyboardShortcut = KeyboardShortcut::new(Modifiers { alt: true, ..Modifiers::COMMAND }, Key::T);
const KEEP_ON_TOP_HOVER: &str = "Keep this window above other windows";
const UNDO: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Z);
const REDO: KeyboardShortcut = KeyboardShortcut::new(Modifiers { shift: true, ..Modifiers::COMMAND }, Key::Z);
/// Redo's other key outside the Mac.
const REDO_Y: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Y);
const QUIT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Q);
const OPEN: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);
const EXPORT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::E);
const FIND: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::F);
const NEW: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::N);
const SELECT_ALL: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::A);
const DUPLICATES: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::D);
const MERGE_FIRST: &str = "Select two or more address books first";
const COPY_HOVER: &str = "Copy the ticked contacts to another address book";
const MOVE_HOVER: &str = "Move the ticked contacts to another address book";
const FILTER: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::F);

/// One opened file: an address book in the sidebar.
pub struct Book {
    pub id: BookId,
    pub name: String,
    pub path: Option<PathBuf>,
    pub format: Format,
    pub contacts: Vec<Contact>,
    /// Changed since it was opened or exported.
    pub changed: bool,
}

impl Book {
    /// Whether the file's layout can be read but not written.
    pub fn read_only(&self) -> bool {
        !Format::WRITABLE.contains(&self.format)
    }
}

/// Light, dark, or whatever the system is set to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Appearance {
    System,
    Light,
    Dark,
}

impl Appearance {
    fn label(self) -> &'static str {
        match self {
            Appearance::System => "As the System",
            Appearance::Light => "Light",
            Appearance::Dark => "Dark",
        }
    }

    fn word(self) -> &'static str {
        match self {
            Appearance::System => "system",
            Appearance::Light => "light",
            Appearance::Dark => "dark",
        }
    }
}

/// What the contact list is ordered by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort {
    /// The order of the file.
    None,
    Name,
    LastName,
    Phone,
    Email,
}

impl Sort {
    const ALL: [Sort; 5] = [Sort::None, Sort::Name, Sort::LastName, Sort::Phone, Sort::Email];

    fn label(self) -> &'static str {
        match self {
            Sort::None => "As in the File",
            Sort::Name => "Name",
            Sort::LastName => "Last Name",
            Sort::Phone => "Phone",
            Sort::Email => "Email",
        }
    }

    fn key(self, c: &Contact) -> String {
        match self {
            Sort::None => String::new(),
            Sort::Name => plain(&c.name()),
            Sort::LastName => {
                let last = if c.last.trim().is_empty() { c.name().split_whitespace().last().unwrap_or_default().to_string() } else { c.last.clone() };
                format!("{} {}", plain(&last), plain(&c.name()))
            }
            Sort::Phone => c.phones.first().map(|p| hco_core::text::phone_digits(&p.value)).unwrap_or_default(),
            Sort::Email => c.emails.first().map(|e| e.value.trim().to_lowercase()).unwrap_or_default(),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Command {
    Undo,
    Redo,
    Quit,
    KeepOnTop,
    Open,
    Save,
    Restore,
    Wizard,
    Export(Format),
    CloseBook,
    Find,
    ToggleFilters,
    ClearFilters,
    FindDuplicates,
    SelectAll,
    DeselectAll,
    EditTicked,
    MergeBooks,
    SortBy(Sort),
    Appear(Appearance),
    Toolbox,
    NewContact,
    EditContact,
    DeleteContact,
    /// The contact in the panel, whatever is ticked.
    DeleteShown,
    DeleteTicked,
    CopyTo,
    MoveTo,
    /// A number of the selected contact, by its place.
    DeleteNumber(usize),
    PutNumberBack,
    About,
}

// Only one dialog exists at a time, so its size does not matter.
#[allow(clippy::large_enum_variant)]
pub enum Dialog {
    None,
    About,
    Toolbox,
    Step(Step),
    /// The wizard's first page: its steps and which are ticked.
    ChooseSteps(Vec<(toolbox::Kind, bool)>),
    NumberTypes(numbers::TypesView),
    Check(Box<numbers::CheckView>),
    Summary(Wizard),
    /// Asks before putting this backup back over the current book's file.
    ConfirmRestore(PathBuf, bool),
    /// With what was open when it was asked: Cancel goes back to it.
    ConfirmQuit(Box<Dialog>),
    Editor(Editor),
    /// Asks before deleting the contact at this place in the current book.
    /// With the view it was asked in, to go back to.
    ConfirmDelete(usize, Option<Box<Dialog>>),
    ConfirmDeleteTicked,
    /// Asks where the ticked contacts of this address book go: to one that is open, or to a new one.
    Transfer { from: BookId, to: Option<BookId>, moving: bool },
    BulkEdit(crate::bulk::BulkForm),
    /// Groups of identical contacts in the current book, waiting for a yes or no.
    Duplicates(Vec<Vec<usize>>),
    Message { title: String, text: String },
}

/// A number deleted on its own: where it stood, and the contact as it is without it.
#[derive(Clone)]
pub(crate) struct DeletedNumber {
    book: BookId,
    /// The contact's place, and how many there were: another contact, though alike, is not this one.
    index: usize,
    of: usize,
    after: Contact,
    at: usize,
    pub(crate) number: Typed,
    /// The note as it was: the answers about the number left it with the number.
    note: String,
}

impl Dialog {
    /// True for a form with something typed into it that isn't kept yet.
    fn typed(&self) -> bool {
        match self {
            Dialog::Editor(editor) => editor.changed(),
            Dialog::BulkEdit(form) => !form.is_empty(),
            _ => false,
        }
    }
}

/// Pictures already turned into textures, by a mark made from their bytes; shared by every copy of this.
#[derive(Clone, Default)]
pub(crate) struct Pictures(std::rc::Rc<std::cell::RefCell<std::collections::HashMap<u64, Option<egui::TextureHandle>>>>);

impl Pictures {
    /// A contact's picture ready for drawing, made small once and kept. `None` when it cannot be read.
    pub(crate) fn picture(&self, ctx: &egui::Context, photo: &hco_core::Photo) -> Option<egui::TextureHandle> {
        let mark = fnv(&photo.data);
        self.0
            .borrow_mut()
            .entry(mark)
            .or_insert_with(|| {
                let small = image::load_from_memory(&photo.data).ok()?.thumbnail(256, 256).to_rgba8();
                let pixels = egui::ColorImage::from_rgba_unmultiplied([small.width() as usize, small.height() as usize], small.as_raw());
                Some(ctx.load_texture(format!("picture-{mark:x}"), pixels, egui::TextureOptions::LINEAR))
            })
            .clone()
    }
}

pub struct AppState {
    pub books: Vec<Book>,
    pub current: usize,
    pub selected: Option<usize>,
    /// The ticked contacts of the current address book, by position.
    pub checked: HashSet<usize>,
    pub sort: Sort,
    pub descending: bool,
    pub(crate) scroll_to_selected: bool,
    /// The address books selected in the sidebar; the current one is always among them.
    pub picked_books: BTreeSet<usize>,
    /// Whether ⌘A last belonged to the sidebar (address books) or to the contact list.
    books_have_focus: bool,
    /// Where a drag over the sidebar began.
    drag_from: Option<usize>,
    pub search: String,
    /// The list's filters; a contact is shown when every one lets it through.
    pub filters: Vec<Filter>,
    /// Whether the filter bar above the list is open.
    pub show_filters: bool,
    /// Where the app keeps its own files (backups).
    pub data_dir: PathBuf,
    quitting: bool,
    pub appearance: Appearance,
    /// The appearance still has to be handed to the window.
    appearance_changed: bool,
    /// Keep on Top, remembered between launches.
    pub keep_on_top: bool,
    pub(crate) histories: std::collections::HashMap<BookId, History>,
    /// The list's order and the filter bar as the settings file has them.
    remembered: (Sort, bool, bool),
    /// What the app knows about phone numbers: their country, types and recorded answers.
    pub numbers: numbers::Numbers,
    /// Numbers deleted on their own, for Put Back.
    pub(crate) deleted_numbers: Vec<DeletedNumber>,
    /// A number was put back since the changes were last looked at.
    pub(crate) put_back: bool,
    /// Files that came while something was open: they open once it is closed.
    waiting: Vec<PathBuf>,
    pub(crate) pictures: Pictures,
    pub(crate) dialog: Dialog,
    pub(crate) status: String,
    focus_search: bool,
    icon: Option<egui::TextureHandle>,
}

impl AppState {
    pub fn new(ctx: &egui::Context) -> Self {
        theme::install(ctx);
        let icon = eframe::icon_data::from_png_bytes(ICON_PNG).ok().map(|icon| {
            let image = egui::ColorImage::from_rgba_unmultiplied([icon.width as usize, icon.height as usize], &icon.rgba);
            ctx.load_texture("app-icon", image, egui::TextureOptions::LINEAR)
        });
        AppState {
            books: Vec::new(),
            current: 0,
            selected: None,
            checked: HashSet::new(),
            sort: Sort::None,
            descending: false,
            scroll_to_selected: false,
            picked_books: BTreeSet::new(),
            books_have_focus: false,
            drag_from: None,
            search: String::new(),
            filters: Vec::new(),
            show_filters: false,
            data_dir: default_data_dir(),
            quitting: false,
            appearance: Appearance::System,
            appearance_changed: false,
            keep_on_top: false,
            histories: Default::default(),
            remembered: (Sort::None, false, false),
            numbers: numbers::Numbers::default(),
            deleted_numbers: Vec::new(),
            put_back: false,
            waiting: Vec::new(),
            pictures: Default::default(),
            dialog: Dialog::None,
            status: String::new(),
            focus_search: false,
            icon,
        }
    }

    /// Opens a contacts file as a new address book and shows it.
    pub fn open_path(&mut self, path: PathBuf) {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let read = std::fs::read(&path).map_err(|e| e.to_string()).and_then(|bytes| hco_core::read(&bytes));
        match read {
            Ok((format, contacts)) => self.add_book(Book { id: Default::default(), name, path: Some(path), format, contacts, changed: false }),
            Err(error) => self.dialog = Dialog::Message { title: format!("“{name}” could not be opened"), text: plain_error(&path, error) },
        }
    }

    /// Opens files dropped on the window. While a question, form or view is open they wait: another address
    /// book coming to the front would put its contacts under what is open.
    pub fn take_files(&mut self, paths: Vec<PathBuf>) {
        if let (false, Some(path)) = (self.no_dialog(), paths.last()) {
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            self.status = format!("{name} opens once what is open here is closed.");
        }
        self.waiting.extend(paths);
        while self.no_dialog() && !self.waiting.is_empty() {
            let path = self.waiting.remove(0);
            self.open_path(path);
        }
    }

    pub fn add_book(&mut self, book: Book) {
        self.status = format!("Opened {} with {}.", book.name, count(book.contacts.len(), "contact"));
        self.books.push(book);
        self.current = self.books.len() - 1;
        self.picked_books = BTreeSet::from([self.current]);
        self.selected = None;
        self.checked.clear();
    }

    pub fn show_about(&mut self) {
        self.dialog = Dialog::About;
    }

    /// Switches between light, dark and the system's setting, and remembers the choice.
    pub fn set_appearance(&mut self, appearance: Appearance) {
        self.appearance = appearance;
        self.appearance_changed = true;
        self.save_settings();
    }

    /// Keeps the list's order and the filter bar for the next start, when they changed.
    pub fn remember_list(&mut self) {
        if self.remembered != (self.sort, self.descending, self.show_filters) {
            self.save_settings();
        }
    }

    /// Writes the settings file.
    pub(crate) fn save_settings(&mut self) {
        let text = format!("appearance={}\nkeep_on_top={}\ncountry={}\nsort={}\ndescending={}\nfilters={}\n", self.appearance.word(), u8::from(self.keep_on_top), self.numbers.chosen().unwrap_or(""), Sort::ALL.iter().position(|s| *s == self.sort).unwrap_or(0), u8::from(self.descending), u8::from(self.show_filters));
        self.remembered = (self.sort, self.descending, self.show_filters);
        let saved = std::fs::create_dir_all(&self.data_dir).and_then(|_| std::fs::write(self.data_dir.join("settings.txt"), text));
        if let Err(error) = saved {
            self.status = format!("The setting could not be kept: {error}");
        }
    }

    /// Reads the settings kept from the last run.
    pub fn load_settings(&mut self) {
        self.load_answers();
        let Ok(text) = std::fs::read_to_string(self.data_dir.join("settings.txt")) else { return };
        for line in text.lines() {
            if let Some(at) = line.strip_prefix("sort=").and_then(|at| at.trim().parse::<usize>().ok()) {
                self.sort = Sort::ALL.get(at).copied().unwrap_or(self.sort);
            }
            if let Some(on) = line.strip_prefix("descending=") {
                self.descending = on.trim() == "1";
            }
            if let Some(on) = line.strip_prefix("filters=") {
                self.show_filters = on.trim() == "1";
            }
            if let Some(iso) = line.strip_prefix("country=") {
                self.numbers.choose(hco_core::countries::COUNTRIES.iter().find(|c| c.iso == iso.trim()).map(|c| c.iso));
            }
            if let Some(on) = line.strip_prefix("keep_on_top=") {
                self.keep_on_top = on.trim() == "1";
            }
            if let Some(word) = line.strip_prefix("appearance=") {
                if let Some(found) = [Appearance::System, Appearance::Light, Appearance::Dark].into_iter().find(|a| a.word() == word.trim()) {
                    self.appearance = found;
                    self.appearance_changed = found != Appearance::System;
                }
            }
        }
        self.remembered = (self.sort, self.descending, self.show_filters);
    }

    /// Orders the list by this; asking for the same order again turns it around.
    pub fn sort_by(&mut self, sort: Sort) {
        self.descending = self.sort == sort && sort != Sort::None && !self.descending;
        self.sort = sort;
    }

    /// The keys of the contact list: arrows move, Return edits, Space ticks, ⌘A ticks all, Esc unticks.
    fn list_keys(&mut self, ui: &mut egui::Ui) -> Option<Command> {
        if !matches!(self.dialog, Dialog::None) || ui.ctx().text_edit_focused() || self.books.is_empty() {
            return None;
        }
        if ui.input_mut(|input| input.consume_shortcut(&SELECT_ALL)) {
            return Some(Command::SelectAll);
        }
        let pressed = |key: Key| ui.input(|input| input.key_pressed(key));
        let shown = self.shown();
        let at = self.selected.and_then(|selected| shown.iter().position(|&index| index == selected));
        let step = if pressed(Key::ArrowDown) {
            1
        } else if pressed(Key::ArrowUp) {
            -1
        } else {
            0
        };
        if step != 0 && !shown.is_empty() {
            let last = shown.len() as i64 - 1;
            let to = match at {
                Some(at) => (at as i64 + step).clamp(0, last),
                None if step > 0 => 0,
                None => last,
            };
            self.selected = Some(shown[to as usize]);
            self.scroll_to_selected = true;
            self.books_have_focus = false;
        }
        if pressed(Key::Home) || pressed(Key::End) {
            self.selected = if pressed(Key::Home) { shown.first().copied() } else { shown.last().copied() };
            self.scroll_to_selected = true;
        }
        if let Some(selected) = self.selected {
            if pressed(Key::Enter) {
                return Some(Command::EditContact);
            }
            if pressed(Key::Space) && !self.checked.remove(&selected) {
                self.checked.insert(selected);
            }
        }
        if (self.selected.is_some() || !self.checked.is_empty()) && (pressed(Key::Backspace) || pressed(Key::Delete)) {
            return Some(Command::DeleteContact);
        }
        if pressed(Key::Escape) {
            self.checked.clear();
        }
        None
    }

    pub fn find_duplicates(&mut self) {
        self.dialog = self.duplicates_dialog();
    }

    pub fn open_wizard(&mut self) {
        if !self.books.is_empty() {
            self.dialog = Dialog::ChooseSteps(toolbox::WIZARD_STEPS.iter().map(|&kind| (kind, true)).collect());
        }
    }

    pub(crate) fn backups(&self) -> PathBuf {
        self.data_dir.join("backups")
    }

    /// The backups of this file, oldest first. Their names begin with a mark made from the file's
    /// full path, so files of the same name in different folders stay apart.
    fn backups_of(&self, path: &std::path::Path) -> Vec<PathBuf> {
        let mark = format!("{:016x}-", fnv(path.to_string_lossy().as_bytes()));
        let mut found: Vec<PathBuf> = std::fs::read_dir(self.backups())
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&mark)))
            .collect();
        found.sort();
        found
    }

    /// Writes the current address book back to its file, after keeping a copy of the file as it was.
    pub fn save(&mut self) {
        let Some(book) = self.books.get(self.current) else { return };
        let Some(path) = book.path.clone() else { return self.run(Command::Export(Format::VCard3)) };
        let Some(text) = book.format.write(&book.contacts) else {
            self.dialog = Dialog::Message {
                title: "This file can't be saved in its own layout".into(),
                text: format!("{} is a CSV file in a layout the app reads but does not write yet. Use Export to save the contacts in another format.", book.name),
            };
            return;
        };
        let name = book.name.clone();
        // The changes go to a copy beside the file, which then stands for the address book.
        let original = path;
        let path = hco_core::optimized_copy(&original);
        let copy_name = path.file_name().map_or_else(|| name.clone(), |n| n.to_string_lossy().into_owned());
        self.back_up_answers();
        let result = (|| -> std::io::Result<()> {
            if path.exists() {
                std::fs::create_dir_all(self.backups())?;
                let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
                let mark = fnv(path.to_string_lossy().as_bytes());
                std::fs::copy(&path, self.backups().join(format!("{mark:016x}-{seconds:015}-{copy_name}")))?;
                let kept = self.backups_of(&path);
                for old in kept.iter().take(kept.len().saturating_sub(10)) {
                    std::fs::remove_file(old)?;
                }
            }
            // A hidden name of its own: "with_extension" would write over a file of the user's named "<stem>.saving".
            let fresh = path.with_file_name(format!(".{copy_name}.saving"));
            std::fs::write(&fresh, text)?;
            std::fs::rename(&fresh, &path)
        })();
        match result {
            Ok(()) => {
                let book = &mut self.books[self.current];
                book.changed = false;
                self.status = if path == original {
                    format!("Saved {name}. The file as it was is kept as a backup.")
                } else {
                    format!("Saved as {copy_name}. {name} is left as it was.")
                };
                book.path = Some(path);
                book.name = copy_name;
            }
            Err(error) => self.dialog = Dialog::Message { title: format!("“{name}” could not be saved"), text: error.to_string() },
        }
    }

    /// Asks whether to put the newest backup back over the current book's file.
    pub fn restore_backup(&mut self) {
        let Some(book) = self.books.get(self.current) else { return };
        let newest = book.path.as_ref().and_then(|path| self.backups_of(path).pop());
        self.dialog = match newest {
            Some(backup) => Dialog::ConfirmRestore(backup, false),
            None => Dialog::Message { title: "No backup".into(), text: format!("{} has not been saved by this app yet, so there is no earlier version to bring back.", book.name) },
        };
    }

    /// True while quitting would lose something, unless Quit Without Saving was pressed.
    pub fn unsaved(&self) -> bool {
        !self.quitting && (!self.waiting.is_empty() || self.books.iter().any(|book| book.changed) || self.dialog.typed() || matches!(self.dialog, Dialog::ConfirmQuit(_)))
    }

    /// Whether nothing is open over or in the window.
    pub fn no_dialog(&self) -> bool {
        matches!(self.dialog, Dialog::None)
    }

    /// Shows a message.
    pub fn say(&mut self, title: String, text: String) {
        self.dialog = Dialog::Message { title, text };
    }

    /// Whether a work view is open: the Toolbox, a step, the wizard or the editor. These open in the
    /// window itself, and the toolbar, the address books and the list rest meanwhile.
    pub fn working(&self) -> bool {
        self.in_main_area() || self.editing()
    }

    /// What is open: under the quit question, what it will go back to.
    fn view(&self) -> &Dialog {
        match &self.dialog {
            Dialog::ConfirmQuit(back) => back,
            other => other,
        }
    }

    fn editing(&self) -> bool {
        matches!(self.view(), Dialog::Editor(_))
    }

    /// Whether a work view takes the place of the list.
    fn in_main_area(&self) -> bool {
        matches!(self.dialog, Dialog::ConfirmDelete(_, Some(_))) || matches!(self.view(), Dialog::NumberTypes(_) | Dialog::Check(_) | Dialog::Toolbox | Dialog::Step(_) | Dialog::ChooseSteps(_) | Dialog::Summary(_))
    }

    pub fn open_toolbox(&mut self) {
        if !self.books.is_empty() {
            self.dialog = Dialog::Toolbox;
        }
    }

    /// Opens one Toolbox step on the current address book.
    pub fn open_step(&mut self, kind: toolbox::Kind) {
        if let Some(book) = self.books.get(self.current) {
            self.dialog = Dialog::Step(Step::new(kind, &book.contacts));
        }
    }

    /// The open editor, if any: for tests and for handing it a picture.
    pub fn editor_mut(&mut self) -> Option<&mut Editor> {
        match &mut self.dialog {
            Dialog::Editor(editor) => Some(editor),
            _ => None,
        }
    }

    /// Opens the editor on the selected contact, or on a new one.
    pub fn edit_contact(&mut self, new: bool) {
        if self.books.is_empty() {
            return;
        }
        if new {
            self.dialog = Dialog::Editor(Editor::new(None, Contact::default()));
        } else if let Some(contact) = self.selected_contact() {
            self.dialog = Dialog::Editor(Editor::new(self.selected, contact.clone()));
        }
    }

    /// Asks before deleting: the ticked contacts when there are any, else the selected one.
    pub fn ask_to_delete(&mut self) {
        if !self.checked.is_empty() {
            self.dialog = Dialog::ConfirmDeleteTicked;
        } else if let (Some(index), Some(_)) = (self.selected, self.selected_contact()) {
            self.dialog = Dialog::ConfirmDelete(index, None);
        }
    }

    /// Asks where the ticked contacts go.
    fn ask_where(&mut self, moving: bool) {
        let Some(from) = self.books.get(self.current).map(|book| book.id).filter(|_| !self.checked.is_empty()) else { return };
        let to = self.books.iter().find(|book| book.id != from && !book.read_only()).map(|book| book.id);
        self.dialog = Dialog::Transfer { from, to, moving };
    }

    pub(crate) fn duplicates_dialog(&self) -> Dialog {
        let Some(book) = self.books.get(self.current) else { return Dialog::None };
        let groups = optimize::duplicate_groups(&book.contacts);
        if groups.is_empty() {
            Dialog::Message { title: "No duplicates".into(), text: format!("Every contact in {} is different.", book.name) }
        } else {
            Dialog::Duplicates(groups)
        }
    }

    fn run(&mut self, command: Command) {
        match command {
            Command::Open => {
                let picked = rfd::FileDialog::new()
                    .set_title("Open contacts")
                    .add_filter("Contacts", &["vcf", "vcard", "csv", "tsv", "txt", "ldif", "ldi", "json", "xml", "xlsx"])
                    .add_filter("All files", &["*"])
                    .pick_files();
                self.take_files(picked.unwrap_or_default());
            }
            Command::Save => self.save(),
            Command::Restore => self.restore_backup(),
            Command::Wizard => self.open_wizard(),
            Command::Export(format) => self.export(format),
            Command::CloseBook => {
                let picked = std::mem::take(&mut self.picked_books);
                let mut index = 0;
                self.books.retain(|_| {
                    index += 1;
                    !picked.contains(&(index - 1))
                });
                self.current = self.current.min(self.books.len().saturating_sub(1));
                self.selected = None;
                self.checked.clear();
                self.status.clear();
            }
            Command::Find => self.focus_search = true,
            Command::ToggleFilters => {
                self.show_filters = !self.show_filters;
                if self.show_filters && self.filters.is_empty() {
                    self.filters.push(Filter { rule: Rule::Text(String::new()), negate: false });
                }
            }
            Command::ClearFilters => self.filters.clear(),
            Command::FindDuplicates => self.find_duplicates(),
            Command::SelectAll if self.books_have_focus => self.picked_books = (0..self.books.len()).collect(),
            Command::SelectAll => self.checked = self.shown().into_iter().collect(),
            Command::MergeBooks => self.merge_books(),
            Command::EditTicked => self.edit_ticked(),
            Command::DeselectAll => self.checked.clear(),
            Command::SortBy(sort) => self.sort_by(sort),
            Command::Appear(appearance) => self.set_appearance(appearance),
            Command::Toolbox => self.open_toolbox(),
            Command::NewContact => self.edit_contact(true),
            Command::EditContact => self.edit_contact(false),
            Command::DeleteContact => self.ask_to_delete(),
            Command::DeleteShown => {
                if let (Some(index), Some(_)) = (self.selected, self.selected_contact()) {
                    self.dialog = Dialog::ConfirmDelete(index, None);
                }
            }
            Command::DeleteTicked if self.checked.is_empty() => {}
            Command::DeleteTicked => self.dialog = Dialog::ConfirmDeleteTicked,
            Command::CopyTo => self.ask_where(false),
            Command::MoveTo => self.ask_where(true),
            Command::DeleteNumber(at) => {
                if let Some(index) = self.selected {
                    self.delete_number(index, at);
                }
            }
            Command::PutNumberBack => {
                if let Some(index) = self.selected {
                    self.put_number_back(index);
                }
            }
            Command::About => self.show_about(),
            Command::Undo => self.go(true),
            Command::Redo => self.go(false),
            Command::Quit => {}
            Command::KeepOnTop => {
                self.keep_on_top = !self.keep_on_top;
                self.save_settings();
            }
        }
    }

    fn export(&mut self, format: Format) {
        let Some(book) = self.books.get(self.current) else { return };
        let (stem, extension) = (book.name.rsplit_once('.').map_or(book.name.as_str(), |(stem, _)| stem), format.extension());
        let name = if self.checked.is_empty() { format!("{stem}.{extension}") } else { format!("{stem} (selection).{extension}") };
        if let Some(path) = rfd::FileDialog::new().set_title("Export contacts").set_file_name(name).save_file() {
            self.export_to(&path, format);
        }
    }

    /// Writes the ticked contacts of the current address book to a file, or all of them when none is ticked.
    pub fn export_to(&mut self, path: &std::path::Path, format: Format) {
        let Some(book) = self.books.get_mut(self.current) else { return };
        let all = self.checked.is_empty();
        let chosen: Vec<Contact> = book.contacts.iter().enumerate().filter(|(index, _)| all || self.checked.contains(index)).map(|(_, c)| c.clone()).collect();
        let written = format.write(&chosen).ok_or_else(|| format!("{} can only be read.", format.label())).and_then(|bytes| std::fs::write(path, bytes).map_err(|e| e.to_string()));
        match written {
            Ok(()) => {
                // An address book without a file of its own now has one, in effect.
                if all && book.path.is_none() {
                    book.changed = false;
                }
                let which = if all { count(chosen.len(), "contact") } else { format!("the {}", count(chosen.len(), "ticked contact")) };
                self.status = format!("Exported {which} to {}.", path.display());
            }
            Err(error) => self.dialog = Dialog::Message { title: "The file could not be written".into(), text: error },
        }
    }

    /// Puts the contacts of the address books selected in the sidebar into one new address book.
    pub fn merge_books(&mut self) {
        if self.picked_books.len() < 2 {
            return;
        }
        let mut contacts = Vec::new();
        for &index in &self.picked_books {
            if let Some(book) = self.books.get(index) {
                contacts.extend(book.contacts.iter().cloned());
            }
        }
        let name = format!("Merged ({} address books)", self.picked_books.len());
        let total = contacts.len();
        self.add_book(Book { id: Default::default(), name: name.clone(), path: None, format: Format::VCard3, contacts, changed: true });
        self.status = format!("{name}: {}. Export it to keep it.", count(total, "contact"));
    }

    /// Draws the window. Called for every frame.
    pub fn draw(&mut self, ui: &mut egui::Ui) {
        if std::mem::take(&mut self.appearance_changed) {
            ui.ctx().set_theme(match self.appearance {
                Appearance::System => egui::ThemePreference::System,
                Appearance::Light => egui::ThemePreference::Light,
                Appearance::Dark => egui::ThemePreference::Dark,
            });
        }
        self.picked_books.retain(|&index| index < self.books.len());
        if !self.books.is_empty() {
            self.picked_books.insert(self.current);
        }
        if let Some(book) = self.books.get(self.current) {
            self.numbers.guess_from(book.id, &book.contacts);
        }
        let mut command = None;
        // ⇧⌘F comes before ⌘F: a shortcut without Shift also takes the key with Shift.
        let (working, quiet) = (self.working(), self.no_dialog());
        let list_has_keys = self.no_dialog() && !ui.ctx().text_edit_focused();
        ui.input_mut(|input| {
            if input.consume_shortcut(&QUIT) {
                command = Some(Command::Quit);
            }
            if input.consume_shortcut(&KEEP_ON_TOP) {
                command = Some(Command::KeepOnTop);
            }
            // Under a question or form they would change what it is about.
            if working || !quiet {
                return;
            }
            // A text field keeps ⌘Z for what is typed in it. ⇧⌘Z first: ⌘Z also takes the key with Shift.
            if list_has_keys {
                if input.consume_shortcut(&REDO) || (!cfg!(target_os = "macos") && input.consume_shortcut(&REDO_Y)) {
                    command = Some(Command::Redo);
                }
                if input.consume_shortcut(&UNDO) {
                    command = Some(Command::Undo);
                }
            }
            for (shortcut, c) in [(EXPORT, Command::Export(Format::VCard3)), (OPEN, Command::Open), (SAVE, Command::Save), (FILTER, Command::ToggleFilters), (FIND, Command::Find), (DUPLICATES, Command::FindDuplicates), (NEW, Command::NewContact)] {
                if input.consume_shortcut(&shortcut) {
                    command = Some(c);
                }
            }
        });
        // Closing the window with unsaved changes asks first.
        if ui.input(|input| input.viewport().close_requested()) && self.unsaved() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if !matches!(self.dialog, Dialog::ConfirmQuit(_)) {
                ui.memory_mut(|memory| memory.stop_text_input());
                self.dialog = Dialog::ConfirmQuit(Box::new(std::mem::replace(&mut self.dialog, Dialog::None)));
            }
        }
        if let Some(key) = self.list_keys(ui) {
            command = Some(key);
        }
        let dropped: Vec<PathBuf> = ui.input(|input| input.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        if !dropped.is_empty() || !self.waiting.is_empty() {
            self.take_files(dropped);
        }

        // The app's own layout, in Finder's colours: toolbar across the top, address books at the
        // left, the list, the contact's panel at the right, the status bar along the bottom.
        let palette = theme::of(ui);
        let frame = |fill: Color32| egui::Frame::new().fill(fill);
        egui::Panel::top("toolbar").frame(frame(palette.bar).inner_margin(egui::Margin::symmetric(12, 8))).show(ui, |ui| {
            self.toolbar(ui, &mut command);
        });
        egui::Panel::bottom("status").frame(frame(palette.bar).inner_margin(egui::Margin::symmetric(12, 5))).show(ui, |ui| {
            self.status_bar(ui);
        });
        let width = ui.ctx().content_rect().width();
        // Wide enough for an address book's name, never so wide that what stands beside it is cut.
        let side = (width - 640.0).clamp(150.0, 400.0);
        egui::Panel::left("books")
            .default_size(200.0)
            .min_size(150.0)
            .max_size(side)
            .frame(frame(palette.sidebar).inner_margin(egui::Margin::same(12)))
            .show(ui, |ui| {
                ui.add_enabled_ui(!working, |ui| self.sidebar(ui, &mut command));
            });
        let listing = !self.books.is_empty() && !self.in_main_area();
        if listing && self.show_filters {
            egui::Panel::top("filters").frame(frame(palette.bar).inner_margin(egui::Margin::symmetric(12, 8))).show(ui, |ui| {
                ui.add_enabled_ui(!working, |ui| self.filter_bar(ui));
            });
        }
        // Under the list and the panel, so its buttons fit the smallest window too.
        if listing && !self.checked.is_empty() {
            egui::Panel::bottom("ticked").frame(frame(palette.bar).inner_margin(egui::Margin::symmetric(12, 8))).show(ui, |ui| {
                ui.add_enabled_ui(!working, |ui| self.ticked_bar(ui, &mut command));
            });
        }
        // The editor opens in the contact's panel, wider than the panel that shows the contact.
        let room = ui.available_width();
        if self.editing() {
            egui::Panel::right("editor")
                .default_size(440.0)
                .min_size(360.0)
                .frame(frame(palette.content).inner_margin(egui::Margin { left: 16, right: 16, top: 16, bottom: 0 }))
                .show(ui, |ui| self.work_view(ui));
        } else if listing {
            egui::Panel::right("details")
                .default_size((room * 0.44).clamp(368.0, 480.0))
                .min_size(240.0)
                .max_size((room - 290.0).max(240.0))
                .frame(frame(palette.content).inner_margin(egui::Margin::same(12)))
                .show(ui, |ui| self.details(ui, &mut command));
        }
        let margin = if listing { egui::Margin { left: 6, right: 6, top: 4, bottom: 0 } } else { egui::Margin::symmetric(12, 6) };
        egui::CentralPanel::default().frame(frame(palette.content).inner_margin(margin)).show(ui, |ui| {
            if self.in_main_area() {
                self.work_view(ui);
            } else if self.books.is_empty() {
                self.welcome(ui, &mut command);
            } else {
                ui.add_enabled_ui(!self.working(), |ui| self.contact_list(ui));
            }
        });

        self.dialogs(ui);
        if let Some(command) = command {
            if matches!(command, Command::Quit) {
                // Asks first when something is unsaved, as closing the window does.
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
            self.run(command);
        }
        if !self.waiting.is_empty() && self.no_dialog() {
            ui.ctx().request_repaint();
        }
        focus_ring(ui);
        if self.note_changes() {
            ui.ctx().request_repaint();
        }
    }

    fn toolbar(&mut self, ui: &mut egui::Ui, command: &mut Option<Command>) {
        let has_book = !self.books.is_empty();
        let key = |ui: &egui::Ui, shortcut: &KeyboardShortcut| ui.ctx().format_shortcut(shortcut);
        let has_book = has_book && !self.working();
        // Search and Filter at the left; the commands, Keep on Top and the Main Menu end at the right edge. Their
        // width is known once they are drawn, so it is kept for the next frame.
        let id = egui::Id::unique("toolbar commands");
        let commands: f32 = ui.data(|data| data.get_temp(id)).unwrap_or(0.0);
        let doubles = self.duplicate_count();
        // In a narrow window the count gives way: it is in the hover text.
        let find = if doubles > 0 && ui.available_width() > 880.0 { format!("Find Duplicates ({doubles})") } else { "Find Duplicates".to_string() };
        let found = if doubles > 0 { format!("\n{doubles} found") } else { String::new() };
        ui.horizontal(|ui| {
            let room = ui.available_width() - commands;
            // In a narrow window the search field gives way, so nothing is drawn over anything.
            let filter_width = ui.fonts_mut(|fonts| fonts.layout_no_wrap("Filter (2)".into(), egui::TextStyle::Button.resolve(ui.style()), Color32::WHITE).size().x) + 20.0;
            let width = (room - filter_width - 24.0).clamp(60.0, 180.0);
            let resting = self.working();
            let search = ui
                .scope(|ui| {
                    outline_fields(ui);
                    ui.add_enabled(!resting, egui::TextEdit::singleline(&mut self.search).hint_text("Search").desired_width(width).align(egui::Align2::LEFT_CENTER))
                })
                .inner;
            if std::mem::take(&mut self.focus_search) {
                search.request_focus();
            }
            search.on_hover_text(format!("Show only contacts with this text ({})", key(ui, &FIND)));
            let active = self.filters.iter().filter(|f| f.is_active()).count();
            let title = if active == 0 { "Filter".to_string() } else { format!("Filter ({active})") };
            let title = if self.show_filters { RichText::new(title).color(Color32::WHITE) } else { RichText::new(title) };
            let filter = ui.add_enabled(has_book, Button::new(title).selected(self.show_filters));
            if filter.on_hover_text(format!("Show or hide the filters: by text, by data and by group ({})", key(ui, &FILTER))).clicked() {
                *command = Some(Command::ToggleFilters);
            }
            ui.add_space((ui.available_width() - commands).max(0.0));
            let drawn = ui.horizontal(|ui| {
                if ui.add_enabled(!self.working(), Button::new("Open")).on_hover_text(format!("Open a contacts file ({})", key(ui, &OPEN))).clicked() {
                    *command = Some(Command::Open);
                }
                let save = ui.add_enabled(has_book, Button::new("Save"));
                if save.on_hover_text(format!("Save the changes as a copy beside the file, “… - optimized”, leaving the file itself as it was ({})", key(ui, &SAVE))).clicked() {
                    *command = Some(Command::Save);
                }
                let export = ui.add_enabled(has_book, Button::new("Export"));
                if export.on_hover_text(format!("Save the ticked contacts, or all when none is ticked, as a vCard file ({})", key(ui, &EXPORT))).clicked() {
                    *command = Some(Command::Export(Format::VCard3));
                }
                let duplicates = ui.add_enabled(has_book, Button::new(find));
                if duplicates.on_hover_text(format!("Look for identical contacts in this address book ({}){found}", key(ui, &DUPLICATES))).clicked() {
                    *command = Some(Command::FindDuplicates);
                }

                if ui.add_enabled(has_book, Button::new("Wizard")).on_hover_text("Go through the clean-up steps one after another").clicked() {
                    *command = Some(Command::Wizard);
                }
                if ui.add_enabled(has_book, Button::new("Toolbox")).on_hover_text("Every clean-up tool on its own: merging, repairs, mass delete").clicked() {
                    *command = Some(Command::Toolbox);
                }
                if ui.add_enabled(has_book, Button::new("New Contact")).on_hover_text(format!("Add a contact to this address book ({})", key(ui, &NEW))).clicked() {
                    *command = Some(Command::NewContact);
                }
                if pin_button(ui, self.keep_on_top, &key(ui, &KEEP_ON_TOP)).clicked() {
                    *command = Some(Command::KeepOnTop);
                }
                self.main_menu(ui, command);
            });
            let now = drawn.response.rect.width();
            if (now - commands).abs() > 0.5 {
                ui.data_mut(|data| data.insert_temp(id, now));
                ui.ctx().request_repaint();
            }
        });
    }

    /// The Main Menu: every command of the app, behind one button.
    fn main_menu(&mut self, ui: &mut egui::Ui, command: &mut Option<Command>) {
        let has_book = !self.books.is_empty();
        // While a work view is open, only View and Help work: the rest would change what it shows.
        let free = !self.working() && self.no_dialog();
        let key = |ui: &egui::Ui, shortcut: &KeyboardShortcut| ui.ctx().format_shortcut(shortcut);
        let (menu, _) = egui::containers::menu::MenuButton::from_button(Button::new("     ").min_size(egui::vec2(34.0, 26.0))).ui(ui, |ui| {
            ui.set_min_width(230.0);
            ui.menu_button("File", |ui| {
                if !free {
                    ui.disable();
                }
                item(ui, command, Command::Open, true, "Open…", &key(ui, &OPEN), "Open a contacts file as an address book");
                item(ui, command, Command::Save, has_book, "Save", &key(ui, &SAVE), "Save the changes as a copy beside the file, “… - optimized”, leaving the file itself as it was");
                item(ui, command, Command::Restore, has_book, "Restore Backup…", "", "Bring back the file as it was before the last save, after asking");
                ui.menu_button("Export", |ui| {
                    for format in Format::WRITABLE {
                        let shortcut = if format == Format::VCard3 { key(ui, &EXPORT) } else { String::new() };
                        let hover = format!("Save the ticked contacts, or all when none is ticked, as {}", format.label());
                        item(ui, command, Command::Export(format), has_book, &format!("{}…", format.label()), &shortcut, &hover);
                    }
                });
                ui.separator();
                item(ui, command, Command::MergeBooks, self.picked_books.len() > 1, "Merge Address Books", "", if self.picked_books.len() > 1 { "Put the contacts of the address books selected in the sidebar into one new address book" } else { MERGE_FIRST });
                item(ui, command, Command::CloseBook, has_book, "Close Address Book", "", "Take the selected address books off the list; their files stay as they are");
            });
            ui.menu_button("Edit", |ui| {
                if !free {
                    ui.disable();
                }
                let selected = self.selected.is_some();
                for (back, label, value, shortcut, nothing) in [(true, "Undo", Command::Undo, &UNDO, "Nothing to take back"), (false, "Redo", Command::Redo, if cfg!(target_os = "macos") { &REDO } else { &REDO_Y }, "Nothing to do again")] {
                    let what = self.can_go(back).map(str::to_string);
                    let hover = what.as_ref().map_or(nothing.to_string(), |what| format!("{label}: {what}"));
                    // Named by what it takes back, as far as it fits; the hover text has it whole.
                    let name = what.as_ref().map_or(label.to_string(), |what| {
                        let what = what.split(". ").next().unwrap_or_default().trim_end_matches('.');
                        let short: String = what.chars().take(34).collect();
                        format!("{label}: {short}{}", if short.len() < what.len() { "…" } else { "" })
                    });
                    item(ui, command, value, what.is_some(), &name, &key(ui, shortcut), &hover);
                }
                ui.separator();
                item(ui, command, Command::EditContact, selected, "Edit Contact", "", "Change the selected contact");
                item(ui, command, Command::NewContact, has_book, "New Contact", &key(ui, &NEW), "Add a contact to this address book");
                let ticked = !self.checked.is_empty();
                item(ui, command, Command::EditTicked, ticked, "Edit Ticked Contacts…", "", "Change company, address, groups or note of all ticked contacts at once");
                item(ui, command, Command::CopyTo, ticked, "Copy To…", "", COPY_HOVER);
                item(ui, command, Command::MoveTo, ticked, "Move To…", "", MOVE_HOVER);
                item(ui, command, Command::DeleteContact, selected || ticked, "Delete…", DELETE_KEY, "Delete the ticked contacts, or the selected one when none is ticked, after asking");
                ui.separator();
                item(ui, command, Command::Find, true, "Find", &key(ui, &FIND), "Search the contacts shown");
                ui.separator();
                item(ui, command, Command::SelectAll, has_book, "Select All", &key(ui, &SELECT_ALL), "Tick every contact shown");
                item(ui, command, Command::DeselectAll, !self.checked.is_empty(), "Deselect All", "Esc", "Untick every contact");
            });
            ui.menu_button("View", |ui| {
                let pin = Button::new("Keep on Top").selected(self.keep_on_top).shortcut_text(key(ui, &KEEP_ON_TOP));
                if ui.add(pin).on_hover_text(KEEP_ON_TOP_HOVER).clicked() {
                    *command = Some(Command::KeepOnTop);
                }
                ui.separator();
                let title = if self.show_filters { "Hide Filters" } else { "Show Filters" };
                item(ui, command, Command::ToggleFilters, has_book, title, &key(ui, &FILTER), "Show or hide the filters above the list: by text, by data and by group");
                item(ui, command, Command::ClearFilters, !self.filters.is_empty(), "Clear Filters", "", "Remove every filter and show all contacts again");
                ui.separator();
                ui.menu_button("Appearance", |ui| {
                    for appearance in [Appearance::System, Appearance::Light, Appearance::Dark] {
                        let button = Button::new(appearance.label()).selected(self.appearance == appearance);
                        if ui.add(button).on_hover_text("Light or dark, or the same as the system; the app remembers it").clicked() {
                            *command = Some(Command::Appear(appearance));
                        }
                    }
                });
                ui.menu_button("Sort By", |ui| {
                    for sort in [Sort::None, Sort::Name, Sort::LastName, Sort::Phone, Sort::Email] {
                        let mark = if self.sort == sort { if self.descending { "↓" } else { "↑" } } else { "" };
                        let button = Button::new(sort.label()).selected(self.sort == sort).shortcut_text(mark);
                        if ui.add(button).on_hover_text("Order the list by this; choose it again to turn the order around").clicked() {
                            *command = Some(Command::SortBy(sort));
                        }
                    }
                });
            });
            ui.menu_button("Tools", |ui| {
                if !free {
                    ui.disable();
                }
                item(ui, command, Command::FindDuplicates, has_book, "Find Duplicates", &key(ui, &DUPLICATES), "Look for identical contacts in this address book");
                item(ui, command, Command::Wizard, has_book, "Optimization Wizard…", "", "Go through the clean-up steps one after another");
                item(ui, command, Command::Toolbox, has_book, "Toolbox…", "", "Every clean-up tool on its own");
            });
            ui.menu_button("Help", |ui| {
                item(ui, command, Command::About, true, &format!("About {APP_NAME}"), "", "Version and project page");
            });
            ui.separator();
            let quit = if cfg!(target_os = "macos") { format!("Quit {APP_NAME}") } else if cfg!(windows) { "Exit".to_string() } else { "Quit".to_string() };
            item(ui, command, Command::Quit, true, &quit, &key(ui, &QUIT), "Close the app, asking first when something is unsaved");
        });
        // The three bars of the Main Menu, drawn so they are sharp at any size.
        let bars = menu.rect.center();
        let stroke = egui::Stroke::new(1.5, ui.visuals().widgets.inactive.fg_stroke.color);
        for dy in [-4.5, 0.0, 4.5] {
            ui.painter().hline(bars.x - 7.0..=bars.x + 7.0, bars.y + dy, stroke);
        }
        menu.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Main Menu"));
        menu.on_hover_text("Main Menu: every command of the app");
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, command: &mut Option<Command>) {
        // Merge Address Books stands at the foot, whatever the number of address books above it.
        let foot = 34.0;
        let place = ui.available_rect_before_wrap();
        let merge_at = egui::Rect::from_min_max(egui::pos2(place.left(), place.bottom() - 26.0), place.max);
        let several = self.picked_books.len() > 1;
        // On Linux the buttons have the sidebar's own colour.
        let line = theme::of(ui).separator;
        let merge = ui.add_enabled_ui(several, |ui| ui.put(merge_at, Button::new("Merge Address Books").truncate().stroke(egui::Stroke::new(1.0, line)))).inner;
        if merge.on_hover_text("Put the contacts of the selected address books into one new address book").on_disabled_hover_text(MERGE_FIRST).clicked() {
            *command = Some(Command::MergeBooks);
        }
        let above = egui::Rect::from_min_max(place.min, egui::pos2(place.right(), place.bottom() - foot));
        ui.scope_builder(egui::UiBuilder::new().max_rect(above), |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.address_books(ui, command));
        });
    }

    fn address_books(&mut self, ui: &mut egui::Ui, command: &mut Option<Command>) {
        let mut picked = None;
        let mut dragged = None;
        ui.add(Label::new(heading("ADDRESS BOOKS")).truncate());
        ui.add_space(2.0);
        ui.spacing_mut().item_spacing.y = 2.0;
        for (index, book) in self.books.iter().enumerate() {
            let label = format!("{}{}", book.name, if book.changed { " •" } else { "" });
            let on = self.picked_books.contains(&index);
            let row = book_row(ui, &label, book, on);
            let hover = match &book.path {
                Some(path) => path.display().to_string(),
                None => book.name.clone(),
            };
            let hover = if book.read_only() { format!("{hover} (read-only)") } else { hover };
            let row = row.on_hover_text(format!("{hover}\n{}-click, Shift-click or drag to select several", if cfg!(target_os = "macos") { "Command" } else { "Ctrl" }));
            if row.clicked() {
                picked = Some(index);
            }
            if row.drag_started() {
                dragged = Some((index, index));
            } else if ui.input(|input| input.pointer.primary_down()) && ui.rect_contains_pointer(row.rect) {
                if let Some(from) = self.drag_from {
                    dragged = Some((from, index));
                }
            }
        }
        if self.books.is_empty() {
            ui.horizontal(|ui| {
                ui.add_space(6.0);
                ui.label(RichText::new("None yet").weak());
            });
        }
        if !ui.input(|input| input.pointer.primary_down()) {
            self.drag_from = None;
        }
        if let Some((from, to)) = dragged {
            self.drag_from = Some(from);
            self.books_have_focus = true;
            self.picked_books = (from.min(to)..=from.max(to)).collect();
            picked = Some(to).filter(|&to| to != self.current);
        } else if let Some(index) = picked {
            let modifiers = ui.input(|input| input.modifiers);
            self.books_have_focus = true;
            if modifiers.command {
                // Command-click adds or removes one; the last one left stays.
                if !self.picked_books.remove(&index) || self.picked_books.is_empty() {
                    self.picked_books.insert(index);
                }
                picked = self.picked_books.iter().next_back().copied().filter(|_| !self.picked_books.contains(&self.current));
            } else if modifiers.shift {
                self.picked_books = (index.min(self.current)..=index.max(self.current)).collect();
                picked = None;
            } else {
                self.picked_books = BTreeSet::from([index]);
            }
        }
        if let Some(index) = picked.filter(|&index| index != self.current) {
            self.current = index;
            self.selected = None;
            self.checked.clear();
        }
        ui.add_space(4.0);
        let link = ui.horizontal(|ui| {
            ui.add_space(6.0);
            ui.link("Open a file…")
        });
        if link.inner.on_hover_text("Open a contacts file as an address book").clicked() {
            *command = Some(Command::Open);
        }
    }

    fn welcome(&mut self, ui: &mut egui::Ui, command: &mut Option<Command>) {
        ui.vertical_centered(|ui| {
            ui.add_space((ui.available_height() * 0.28).max(20.0));
            if let Some(icon) = &self.icon {
                ui.add(egui::Image::new(icon).fit_to_exact_size(egui::vec2(88.0, 88.0)));
            }
            ui.add_space(10.0);
            ui.label(RichText::new("Open a contacts file to begin").size(19.0).strong());
            ui.add_space(4.0);
            ui.label(RichText::new("vCard and CSV files work. You can also drop files on this window.").weak());
            ui.add_space(14.0);
            if toolbox::primary(ui, true, "Open…").on_hover_text("Open a contacts file as an address book").clicked() {
                *command = Some(Command::Open);
            }
        });
    }

    /// The positions, in the current book, of the contacts the search lets through.
    fn shown(&self) -> Vec<usize> {
        let Some(book) = self.books.get(self.current) else { return Vec::new() };
        let needle = plain(&self.search);
        let shown = book
            .contacts
            .iter()
            .enumerate()
            .filter(|(_, c)| hco_core::filter::matches_all_knowing(&self.filters, c, &hco_core::filter::Known { number_type: &|n| self.numbers.number_type(n), on_whatsapp: &|n| self.numbers.on(Service::WhatsApp, n), on_telegram: &|n| self.numbers.on(Service::Telegram, n) }))
            .filter(|(_, c)| {
                needle.is_empty()
                    || plain(&c.name()).contains(&needle)
                    || plain(&c.company).contains(&needle)
                    || c.emails.iter().any(|e| plain(&e.value).contains(&needle))
                    || c.phones.iter().any(|p| plain(&p.value).contains(&needle))
            })
            .map(|(index, _)| index)
            .collect::<Vec<usize>>();
        self.in_order(shown)
    }

    /// These contacts of the current book in the list's order.
    pub(crate) fn in_order(&self, mut shown: Vec<usize>) -> Vec<usize> {
        let Some(book) = self.books.get(self.current) else { return shown };
        if self.sort != Sort::None {
            // Contacts without the value sorted by go last, whichever way the order runs.
            shown.sort_by_cached_key(|&index| {
                let key = self.sort.key(&book.contacts[index]);
                (key.is_empty(), key)
            });
            if self.descending {
                let with_value = shown.iter().take_while(|&&index| !self.sort.key(&book.contacts[index]).is_empty()).count();
                shown[..with_value].reverse();
            }
        }
        shown
    }

    /// The filters above the list, one row each, with a way to add, remove and clear them.
    fn filter_bar(&mut self, ui: &mut egui::Ui) {
        let groups = self.books.get(self.current).map(|book| hco_core::filter::groups(&book.contacts)).unwrap_or_default();
        let mut remove = None;
        const ROW: f32 = 32.0;
        // With many filters they scroll, so the list keeps its room.
        let most = (ui.ctx().content_rect().height() * 0.26).max(ROW);
        if !self.filters.is_empty() {
            list(ui, (self.filters.len() as f32 * ROW).min(most), |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (at, filter) in self.filters.iter_mut().enumerate() {
                    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), ROW), Layout::left_to_right(Align::Center), |ui| {
                        ui.push_id(at, |ui| filter_row(ui, filter, &groups));
                        let button = minus_button(ui, true, ui.visuals().text_color());
                        button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Remove filter {}", at + 1)));
                        if button.on_hover_text("Take this filter away").clicked() {
                            remove = Some(at);
                        }
                    });
                }
            });
        }
        if let Some(at) = remove {
            self.filters.remove(at);
        }
        ui.horizontal(|ui| {
            if ui.add(Button::new("Add Filter")).on_hover_text("Add another filter; a contact is shown only when it matches every one").clicked() {
                self.filters.push(Filter { rule: Rule::Text(String::new()), negate: false });
            }
            let clear = ui.add_enabled(!self.filters.is_empty(), Button::new("Clear Filters"));
            if clear.on_hover_text("Remove every filter and show all contacts again").clicked() {
                self.filters.clear();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(Button::new("Done")).on_hover_text(format!("Hide the filters; they keep working ({})", ui.ctx().format_shortcut(&FILTER))).clicked() {
                    self.show_filters = false;
                }
            });
        });
    }

    /// What can be done with the ticked contacts, along the foot while any are ticked.
    fn ticked_bar(&self, ui: &mut egui::Ui, command: &mut Option<Command>) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{} ticked", self.checked.len())).variation("wght", 600.0));
            ui.add_space(6.0);
            for (label, hover, value) in [("Copy To…", COPY_HOVER, Command::CopyTo), ("Move To…", MOVE_HOVER, Command::MoveTo), ("Edit Ticked…", "Change the same thing in every ticked contact", Command::EditTicked)] {
                if ui.button(label).on_hover_text(hover).clicked() {
                    *command = Some(value);
                }
            }
            let delete = ui.add(danger_button(ui, "Delete"));
            delete.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), "Delete the ticked contacts"));
            if delete.on_hover_text(format!("Delete the ticked contacts, after asking ({DELETE_KEY})")).clicked() {
                *command = Some(Command::DeleteTicked);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("Deselect All").on_hover_text("Untick every contact (Esc)").clicked() {
                    *command = Some(Command::DeselectAll);
                }
            });
        });
    }

    fn selected_contact(&self) -> Option<&Contact> {
        self.books.get(self.current)?.contacts.get(self.selected?)
    }

    fn contact_list(&mut self, ui: &mut egui::Ui) {
        let shown = self.shown();
        let Some(book) = self.books.get(self.current) else { return };
        if shown.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(60.0);
                ui.label(RichText::new(if book.contacts.is_empty() { "This address book is empty" } else { "No contact matches the search and filters" }).weak());
            });
            return;
        }
        let cell = |ui: &mut egui::Ui, text: &str, strong: bool, selected: bool| {
            let text = match (selected, strong) {
                (true, _) => RichText::new(text).color(Color32::WHITE),
                (false, true) => RichText::new(text),
                (false, false) => RichText::new(text).weak(),
            };
            ui.add(Label::new(text).selectable(false).truncate());
        };
        let (mut clicked, mut toggled, mut all, mut sort) = (None, None, None, None);
        let (current_sort, descending) = (self.sort, self.descending);
        // The columns share the room; in a narrow list Email goes, whole.
        const TICK: f32 = 30.0;
        const HIGH: f32 = 34.0;
        let gap = ui.spacing().item_spacing.x;
        let with_email = ui.available_width() >= 390.0;
        let room = ui.available_width() - TICK - gap * if with_email { 3.0 } else { 2.0 } - 8.0;
        // A phone number of the usual length is whole; the name and the email share the rest.
        let usual = ui.fonts_mut(|fonts| fonts.layout_no_wrap("+00 00 0000 0000".into(), egui::TextStyle::Body.resolve(ui.style()), Color32::WHITE).size().x) - 4.0;
        let any_email = shown.iter().any(|&at| book.contacts[at].emails.first().is_some_and(|e| !e.value.is_empty()));
        let phone = if room > 560.0 { room * 0.3 } else { usual.min(room * 0.56) };
        let widths = if with_email { {
            // With no email in the list its column keeps only its heading.
            let email = if any_email { (room - phone) * 0.48 } else { 60.0 };
            vec![room - phone - email, phone, email]
        } } else { vec![room - phone, phone] };
        let across = ui.available_rect_before_wrap().x_range();
        let (line, stripe) = (theme::of(ui).separator, ui.visuals().faint_bg_color);
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut columns = vec![("Name", Sort::Name), ("Phone", Sort::Phone)];
        if with_email {
            columns.push(("Email", Sort::Email));
        }
        let this: &AppState = self;
        let scroll = this.scroll_to_selected;
        let mut table = TableBuilder::new(ui)
            .striped(false)
            .min_scrolled_height(0.0)
            .sense(Sense::click())
            .cell_layout(Layout::left_to_right(Align::Center))
            .column(Column::exact(TICK));
        for width in widths {
            table = table.column(Column::exact(width.max(40.0)).clip(true));
        }
        if scroll {
            if let Some(row) = self.selected.and_then(|selected| shown.iter().position(|&index| index == selected)) {
                table = table.scroll_to_row(row, None);
            }
        }
        table
            .header(28.0, |mut header| {
                header.col(|ui| {
                    let rect = ui.max_rect();
                    across_painter(ui, across, egui::Rangef::EVERYTHING).hline(across, rect.bottom() - 0.5, egui::Stroke::new(1.0, line));
                    ui.add_space(6.0);
                    let mut every = shown.iter().all(|index| self.checked.contains(index));
                    let box_ = checkbox(ui, &mut every, "", false);
                    box_.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, every, "Tick all"));
                    if box_.on_hover_text("Tick or untick every contact shown").changed() {
                        all = Some(every);
                    }
                });
                for (title, by) in columns {
                    header.col(|ui| {
                        if by == Sort::Name {
                            // Over the names, not over their pictures.
                            ui.add_space(22.0 + ui.spacing().item_spacing.x);
                        }
                        let sorted = current_sort == by || (by == Sort::Name && current_sort == Sort::LastName);
                        let title = if current_sort == Sort::LastName && by == Sort::Name { "Name (by last name)" } else { title };
                        let text = if sorted { format!("{title} {}", if descending { "▼" } else { "▲" }) } else { title.to_string() };
                        let button = ui.add(Button::new(RichText::new(text).small().weak()).frame(false).truncate());
                        if button.on_hover_text("Order the list by this column; click again to turn the order around").clicked() {
                            sort = Some(if sorted { current_sort } else { by });
                        }
                    });
                }
            })
            .body(|body| {
                body.rows(HIGH, shown.len(), |mut row| {
                    let index = shown[row.index()];
                    let contact = &book.contacts[index];
                    let striped = row.index() % 2 == 1;
                    // The whole row is drawn here: rounded, and as wide as the list.
                    row.set_hovered(false);
                    row.col(|ui| {
                        let rect = egui::Rect::from_x_y_ranges(across, ui.max_rect().y_range()).shrink2(egui::vec2(0.0, 1.0));
                        let painter = across_painter(ui, across, ui.clip_rect().y_range());
                        if self.selected == Some(index) {
                            painter.rect_filled(rect, 6.0, ui.visuals().selection.bg_fill);
                        } else if striped {
                            painter.rect_filled(rect, 6.0, stripe);
                        }
                        ui.add_space(6.0);
                        let mut ticked = self.checked.contains(&index);
                        let box_ = checkbox(ui, &mut ticked, "", false);
                        box_.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, ticked, format!("Tick {}", contact.name())));
                        if box_.on_hover_text("Tick this contact for Copy To, Move To, Edit Ticked, Delete and Export").changed() {
                            toggled = Some((index, ticked));
                        }
                    });
                    let selected = self.selected == Some(index);
                    row.col(|ui| {
                        crate::editor::circle(ui, &this.pictures, contact, 22.0, &format!("{}, picture or initials", contact.name()));
                        cell(ui, &contact.name(), true, selected);
                    });
                    row.col(|ui| cell(ui, contact.phones.first().map_or("", |p| &p.value), false, selected));
                    if with_email {
                        row.col(|ui| cell(ui, contact.emails.first().map_or("", |e| &e.value), false, selected));
                    }
                    if row.response().clicked() {
                        clicked = Some(index);
                    }
                });
            });
        self.scroll_to_selected = false;
        if clicked.is_some() || toggled.is_some() || all.is_some() {
            self.books_have_focus = false;
        }
        if let Some(index) = clicked {
            self.selected = if self.selected == Some(index) { None } else { Some(index) };
        }
        if let Some((index, ticked)) = toggled {
            if ticked {
                self.checked.insert(index);
            } else {
                self.checked.remove(&index);
            }
        }
        match all {
            Some(true) => self.checked.extend(shown.iter().copied()),
            Some(false) => self.checked.clear(),
            None => {}
        }
        if let Some(sort) = sort {
            self.sort_by(sort);
        }
    }

    fn details(&self, ui: &mut egui::Ui, command: &mut Option<Command>) {
        let Some(c) = self.selected_contact() else {
            ui.centered_and_justified(|ui| ui.label(RichText::new("No contact selected").size(15.0).weak()));
            return;
        };
        ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 28.0), Layout::right_to_left(Align::Center), |ui| {
            // The key is about the ticked contacts when there are any.
            let key = if self.checked.is_empty() { format!(" ({DELETE_KEY})") } else { String::new() };
            if ui.add(danger_button(ui, "Delete")).on_hover_text(format!("Delete this contact, after asking{key}")).clicked() {
                *command = Some(Command::DeleteShown);
            }
            if ui.button("Edit").on_hover_text("Change this contact").clicked() {
                *command = Some(Command::EditContact);
            }
        });
        egui::ScrollArea::vertical().auto_shrink(false).min_scrolled_height(0.0).show(ui, |ui| {
            let work: Vec<&str> = [c.title.as_str(), c.department.as_str(), c.company.as_str()].into_iter().filter(|s| !s.is_empty()).collect();
            ui.horizontal(|ui| {
                crate::editor::circle(ui, &self.pictures, c, 54.0, &format!("Picture of {}", c.name()));
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    let with_work = !work.is_empty() && work.join(", ") != c.name();
                    ui.add_space(if with_work { 4.0 } else { 14.0 });
                    ui.add(Label::new(RichText::new(c.name()).size(21.0).strong()).wrap());
                    if with_work {
                        ui.add(Label::new(RichText::new(work.join(", ")).weak()).wrap());
                    }
                });
            });
            self.numbers(ui, c, command);
            typed_section(ui, "EMAILS", &c.emails);
            if !c.addresses.is_empty() {
                section(ui, "ADDRESSES");
                for address in &c.addresses {
                    row(ui, &address.kind, &address.one_line());
                }
            }
            typed_section(ui, "WEBSITES", &c.websites);
            let other = [("nickname", &c.nickname), ("birthday", &c.birthday), ("anniversary", &c.anniversary)];
            if other.iter().any(|(_, value)| !value.is_empty()) || !c.groups.is_empty() {
                section(ui, "OTHER DETAILS");
                for (kind, value) in other {
                    if !value.is_empty() {
                        row(ui, kind, value);
                    }
                }
                if !c.groups.is_empty() {
                    row(ui, "groups", &c.groups.join(", "));
                }
            }
            if !c.note.is_empty() {
                section(ui, "NOTE");
                labelled(ui, "", &c.note);
            }
        });
    }

    /// The contact's numbers, each with a button that deletes it alone, and the way back.
    fn numbers(&self, ui: &mut egui::Ui, c: &Contact, command: &mut Option<Command>) {
        let back = self.selected.and_then(|index| self.number_to_put_back(index));
        if c.phones.is_empty() && back.is_none() {
            return;
        }
        section(ui, "PHONE NUMBERS");
        // A step works with the contacts as they are: while one is open the numbers rest.
        let free = !self.working();
        for (at, phone) in c.phones.iter().enumerate() {
            ui.push_id(("number", at), |ui| {
                ui.horizontal(|ui| {
                    ui.set_min_height(24.0);
                    kind_label(ui, if phone.kind.is_empty() { "other" } else { &phone.kind }, 24.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let delete = minus_button(ui, free, theme::of(ui).danger);
                        delete.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, free, format!("Delete {}", phone.value)));
                        if delete.on_hover_text("Delete this number only; Put Back brings it back").clicked() {
                            *command = Some(Command::DeleteNumber(at));
                        }
                        // The type and the answer, as far as there is room beside the number.
                        let needed = ui.fonts_mut(|fonts| fonts.layout_no_wrap(phone.value.clone(), egui::TextStyle::Body.resolve(ui.style()), Color32::WHITE).size().x) + 8.0;
                        let type_word = self.numbers.word_beside(&phone.value, &phone.kind);
                        // One small line for each: the type with the WhatsApp answer, then Telegram's. The type gives way first.
                        let answers: Vec<&str> = Service::ALL.into_iter().filter_map(|service| self.numbers.on(service, &phone.value).map(|yes| service.words(yes))).collect();
                        let mut lines: Vec<String> = answers.iter().map(|words| words.to_string()).collect();
                        let small = egui::TextStyle::Small.resolve(ui.style());
                        let wide = |ui: &egui::Ui, text: &str| ui.fonts_mut(|fonts| fonts.layout_no_wrap(text.to_string(), small.clone(), Color32::WHITE).size().x);
                        if let Some(word) = type_word {
                            let first = lines.first().map_or(word.to_string(), |line| format!("{word} · {line}"));
                            if needed + wide(ui, &first) + 8.0 <= ui.available_width() {
                                if lines.is_empty() {
                                    lines.push(first);
                                } else {
                                    lines[0] = first;
                                }
                            } else if lines.len() == 1 && needed + wide(ui, word) + 8.0 <= ui.available_width() {
                                // No room side by side: the second line is free.
                                lines.insert(0, word.to_string());
                            }
                        }
                        let width = lines.iter().map(|line| wide(ui, line)).fold(0.0, f32::max);
                        if !lines.is_empty() && needed + width <= ui.available_width() {
                            let height = if lines.len() > 1 { 28.0 } else { 16.0 };
                            let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
                            for (at, line) in lines.iter().enumerate() {
                                let place = egui::Rect::from_min_size(egui::pos2(rect.left(), rect.top() + at as f32 * 14.0), egui::vec2(width, 14.0));
                                ui.scope_builder(egui::UiBuilder::new().id_salt(("answer line", at)).max_rect(place).layout(Layout::right_to_left(Align::Center)), |ui| {
                                    ui.label(RichText::new(line).small().weak());
                                });
                            }
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.add(Label::new(&phone.value).wrap().sense(Sense::hover())).on_hover_text(self.numbers.hover(&phone.value));
                        });
                    });
                });
            });
        }
        if let Some(number) = back {
            ui.horizontal(|ui| {
                kind_label(ui, "", 24.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add_enabled(free, Button::new("Put Back")).on_hover_text("Bring the deleted number back, where it was").clicked() {
                        *command = Some(Command::PutNumberBack);
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.add(Label::new(RichText::new(format!("Deleted {}", number.value)).weak()).truncate());
                    });
                });
            });
        }
    }

    pub(crate) fn delete_number(&mut self, index: usize, at: usize) -> bool {
        let Some(book) = self.books.get_mut(self.current) else { return false };
        let (id, of) = (book.id, book.contacts.len());
        let Some(c) = book.contacts.get_mut(index) else { return false };
        if at >= c.phones.len() {
            return false;
        }
        let note = c.note.clone();
        let number = c.phones.remove(at);
        book.changed = true;
        self.status = format!("Deleted the number {}.", number.value);
        numbers::number_left(self, index, &number.value);
        let after = self.books[self.current].contacts[index].clone();
        self.deleted_numbers.push(DeletedNumber { book: id, index, of, after, at, number, note });
        true
    }

    /// The last number deleted from the selected contact, as long as nothing else changed in it.
    fn last_deleted(&self, index: usize) -> Option<usize> {
        let book = self.books.get(self.current)?;
        let c = book.contacts.get(index)?;
        self.deleted_numbers.iter().rposition(|d| d.book == book.id && d.index == index && d.of == book.contacts.len() && same_but_answers(&d.after, c))
    }

    pub(crate) fn number_to_put_back(&self, index: usize) -> Option<&Typed> {
        self.last_deleted(index).map(|at| &self.deleted_numbers[at].number)
    }

    /// Puts the last number deleted from this contact back; returns the place it has again.
    pub(crate) fn put_number_back(&mut self, index: usize) -> Option<usize> {
        let last = self.last_deleted(index)?;
        // It stays on the list: Redo deletes the number again, and then this is its way back again.
        let deleted = self.deleted_numbers[last].clone();
        let book = self.books.get_mut(self.current)?;
        let c = book.contacts.get_mut(index)?;
        self.status = format!("Put the number {} back.", deleted.number.value);
        let at = deleted.at.min(c.phones.len());
        let value = deleted.number.value.clone();
        c.phones.insert(at, deleted.number);
        if c.note == deleted.after.note {
            c.note = deleted.note;
        }
        book.changed = true;
        self.put_back = true;
        numbers::number_back(self, &value);
        Some(at)
    }

    fn status_bar(&self, ui: &mut egui::Ui) {
        ui.spacing_mut().interact_size.y = 16.0;
        ui.horizontal(|ui| {
            let text = match self.books.get(self.current) {
                Some(book) => {
                    let shown = self.shown().len();
                    if shown == book.contacts.len() {
                        count(shown, "contact")
                    } else {
                        format!("{shown} of {}", count(book.contacts.len(), "contact"))
                    }
                }
                None => "No address book open".to_string(),
            };
            let text = if self.checked.is_empty() { text } else { format!("{text}, {} ticked", self.checked.len()) };
            let unsaved = self.books.get(self.current).is_some_and(|book| book.changed);
            let text = if unsaved { format!("{text}, unsaved changes") } else { text };
            ui.label(RichText::new(text).small().weak());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add(Label::new(RichText::new(&self.status).small().weak()).truncate());
            });
        });
    }

    /// The Toolbox, a step or the wizard, in the place of the list.
    fn work_view(&mut self, ui: &mut egui::Ui) {
        let dialog = std::mem::replace(&mut self.dialog, Dialog::None);
        self.dialog = self.draw_view(ui, dialog);
    }

    /// Draws an open work view or editor; under a question it stays in sight, resting.
    fn draw_view(&mut self, ui: &mut egui::Ui, dialog: Dialog) -> Dialog {
        match dialog {
            Dialog::Toolbox => toolbox::menu(ui, self),
            Dialog::Step(step) => step.show(ui, self),
            Dialog::ChooseSteps(steps) => toolbox::choose_steps(steps, ui, self),
            Dialog::Summary(wizard) => wizard.summary(ui, self),
            Dialog::NumberTypes(view) => view.show(ui, self),
            Dialog::Check(view) => view.show(ui, self),
            Dialog::Editor(editor) => editor.show(ui, self),
            Dialog::ConfirmQuit(back) => {
                ui.disable();
                Dialog::ConfirmQuit(Box::new(self.draw_view(ui, *back)))
            }
            Dialog::ConfirmDelete(index, Some(back)) => {
                ui.disable();
                Dialog::ConfirmDelete(index, Some(Box::new(self.draw_view(ui, *back))))
            }
            other => other,
        }
    }

    fn dialogs(&mut self, ui: &mut egui::Ui) {
        // The form under the quit question, which is drawn over it and takes every click and key.
        if let Dialog::ConfirmQuit(back) = &mut self.dialog {
            match std::mem::replace(&mut **back, Dialog::None) {
                Dialog::BulkEdit(form) => {
                    let form = self.bulk_form(ui, form);
                    self.dialog = Dialog::ConfirmQuit(Box::new(form));
                }
                other => **back = other,
            }
        }
        let dialog = std::mem::replace(&mut self.dialog, Dialog::None);
        self.dialog = match dialog {
            Dialog::None => Dialog::None,
            Dialog::About => self.about(ui),
            // The work views are drawn in the window, by `work_view` and `editor_view`.
            view @ (Dialog::NumberTypes(_) | Dialog::Check(_) | Dialog::Toolbox | Dialog::Step(_) | Dialog::ChooseSteps(_) | Dialog::Summary(_) | Dialog::Editor(_)) => view,
            Dialog::ConfirmRestore(backup, answers) => self.confirm_restore(ui, backup, answers),
            Dialog::ConfirmQuit(back) => self.confirm_quit(ui, back),
            Dialog::ConfirmDeleteTicked => self.confirm_delete_ticked(ui),
            Dialog::Transfer { from, to, moving } => self.ask_transfer(ui, from, to, moving),
            Dialog::BulkEdit(form) => self.bulk_form(ui, form),
            Dialog::ConfirmDelete(index, back) => self.confirm_delete(ui, index, back),
            Dialog::Duplicates(groups) => self.duplicates(ui, groups),
            Dialog::Message { title, text } => {
                let mut close = false;
                close |= modal(ui, "message", 360.0, |ui| {
                    ui.label(RichText::new(&title).size(17.0).variation("wght", 600.0).strong());
                    ui.add_space(4.0);
                    ui.label(&text);
                    ui.add_space(12.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        close = toolbox::primary(ui, true, "OK").clicked() || ui.input(|i| i.key_pressed(Key::Enter));
                    });
                });
                if close {
                    Dialog::None
                } else {
                    Dialog::Message { title, text }
                }
            }
        };
    }

    fn about(&mut self, ui: &mut egui::Ui) -> Dialog {
        let mut close = false;
        close |= modal(ui, "about", 380.0, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(8.0);
                if let Some(icon) = &self.icon {
                    ui.add(egui::Image::new(icon).fit_to_exact_size(egui::vec2(96.0, 96.0)));
                }
                ui.add_space(6.0);
                ui.label(RichText::new(APP_NAME).size(17.0).variation("wght", 600.0).strong());
                ui.label(RichText::new(format!("Version {VERSION}")).weak());
                ui.add_space(10.0);
                ui.label(TAGLINE);
                ui.add_space(10.0);
                ui.label(format!("By {AUTHOR}"));
                ui.hyperlink_to(PROJECT_URL.trim_start_matches("https://"), PROJECT_URL).on_hover_text("Open the project page in the browser");
                ui.add_space(14.0);
                close = ui.add(Button::new("Close").min_size(egui::vec2(90.0, 26.0))).on_hover_text("Close this window (Esc)").clicked();
                ui.add_space(4.0);
            });
        });
        if close {
            Dialog::None
        } else {
            Dialog::About
        }
    }

    fn confirm_restore(&mut self, ui: &mut egui::Ui, backup: PathBuf, mut answers: bool) -> Dialog {
        let Some((name, Some(path))) = self.books.get(self.current).map(|book| (book.name.clone(), book.path.clone())) else { return Dialog::None };
        let (mut restore, mut close) = (false, false);
        close |= modal(ui, "restore", 400.0, |ui| {
            ui.label(RichText::new("Bring back the backup?").size(17.0).variation("wght", 600.0).strong());
            ui.add_space(4.0);
            ui.label(format!("{name} goes back to how it was before the last save. Changes made since then are lost."));
            checkbox(ui, &mut answers, "Also the recorded answers", false).on_hover_text("Bring the newest earlier copy of your recorded answers back too");
            ui.add_space(12.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let danger = Button::new(RichText::new("Restore").color(Color32::WHITE)).fill(theme::of(ui).danger_fill).min_size(egui::vec2(80.0, 26.0));
                restore = ui.add(danger).on_hover_text("Put the backup back over the file").clicked();
                let cancel = ui.add(Button::new("Cancel").min_size(egui::vec2(80.0, 26.0))).on_hover_text("Leave the file as it is (Esc or Return)");
                close = cancel.clicked() || ui.input(|i| i.key_pressed(Key::Enter));
            });
        });
        if restore {
            let read = std::fs::copy(&backup, &path).and_then(|_| std::fs::read(&path)).map_err(|e| e.to_string()).and_then(|bytes| hco_core::read(&bytes));
            return match read {
                Ok((format, contacts)) => {
                    // The backup has done its work; the next Restore reaches the one before it.
                    let _ = std::fs::remove_file(&backup);
                    let book = &mut self.books[self.current];
                    (book.format, book.contacts, book.changed) = (format, contacts, false);
                    self.selected = None;
                    self.checked.clear();
                    let with = if !answers { "" } else if self.restore_answers() { ", and the earlier answers" } else { "; there were no earlier answers to bring back" };
                    self.status = format!("Restored {name} from its backup{with}.");
                    Dialog::None
                }
                Err(error) => Dialog::Message { title: "The backup could not be restored".into(), text: error },
            };
        }
        if close {
            Dialog::None
        } else {
            Dialog::ConfirmRestore(backup, answers)
        }
    }

    fn confirm_quit(&mut self, ui: &mut egui::Ui, back: Box<Dialog>) -> Dialog {
        let unsaved = self.books.iter().filter(|book| book.changed).count();
        let typed = back.typed();
        let (mut quit, mut close) = (false, false);
        close |= modal_at(ui, "quit", 400.0, matches!(*back, Dialog::BulkEdit(_)), |ui| {
            ui.label(RichText::new("Quit without saving?").size(17.0).variation("wght", 600.0).strong());
            ui.add_space(4.0);
            if unsaved > 0 {
                ui.label(format!("{} changes that are not saved. They are lost if you quit now.", if unsaved == 1 { "1 address book has".to_string() } else { format!("{unsaved} address books have") }));
            }
            if typed {
                ui.label("What you typed in the open form is not kept yet. It is lost if you quit now.");
            }
            if !self.waiting.is_empty() {
                ui.label(format!("{} still waiting to be opened.", if self.waiting.len() == 1 { "1 file is".to_string() } else { format!("{} files are", self.waiting.len()) }));
            }
            ui.add_space(12.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let danger = Button::new(RichText::new("Quit Without Saving").color(Color32::WHITE)).fill(theme::of(ui).danger_fill).min_size(egui::vec2(80.0, 26.0));
                quit = ui.add(danger).on_hover_text("Close the app and lose the changes").clicked();
                let cancel = ui.add(Button::new("Cancel").min_size(egui::vec2(80.0, 26.0))).on_hover_text("Go back to the app (Esc or Return)");
                close = cancel.clicked() || ui.input(|i| i.key_pressed(Key::Enter));
            });
        });
        if quit {
            self.quitting = true;
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            Dialog::None
        } else if close {
            *back
        } else {
            Dialog::ConfirmQuit(back)
        }
    }

    fn confirm_delete(&mut self, ui: &mut egui::Ui, index: usize, back: Option<Box<Dialog>>) -> Dialog {
        let Some(name) = self.books.get(self.current).and_then(|book| book.contacts.get(index)).map(Contact::name) else { return Dialog::None };
        let mut gone = None;
        let (mut delete, mut close) = (false, false);
        close |= modal(ui, "delete", 380.0, |ui| {
            ui.label(RichText::new("Delete this contact?").size(17.0).variation("wght", 600.0).strong());
            ui.add_space(4.0);
            ui.label(format!("{} will be taken out of this address book. The file changes only when you save.", if name.is_empty() { "The contact" } else { &name }));
            ui.add_space(12.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let danger = Button::new(RichText::new("Delete Contact").color(Color32::WHITE)).fill(theme::of(ui).danger_fill).min_size(egui::vec2(80.0, 26.0));
                delete = ui.add(danger).on_hover_text("Delete the contact").clicked();
                let cancel = ui.add(Button::new("Cancel").min_size(egui::vec2(80.0, 26.0))).on_hover_text("Keep the contact (Esc or Return)");
                close = cancel.clicked() || ui.input(|i| i.key_pressed(Key::Enter));
            });
        });
        if delete {
            let book = &mut self.books[self.current];
            let contact = book.contacts.remove(index);
            book.changed = true;
            let ticked = self.checked.contains(&index);
            gone = Some((contact, ticked));
            self.selected = None;
            // The ticks stay on their contacts: those below the deleted one move up a place.
            self.checked = self.checked.iter().filter(|&&i| i != index).map(|&i| if i > index { i - 1 } else { i }).collect();
            self.status = format!("Deleted {}.", if name.is_empty() { "the contact" } else { &name });
        } else if !close {
            return Dialog::ConfirmDelete(index, back);
        }
        // Opened from a Toolbox or wizard step: back to it, with its lines worked out anew and
        // the ticks kept.
        match back.map(|back| *back) {
            Some(Dialog::Step(mut step)) => {
                let Some(book) = self.books.get(self.current) else { return Dialog::None };
                step.refresh_keeping(&book.contacts, delete.then_some(index));
                Dialog::Step(step)
            }
            Some(Dialog::Check(mut view)) => {
                if let Some((contact, ticked)) = gone {
                    view.contact_deleted(self, index, contact, ticked);
                }
                Dialog::Check(view)
            }
            _ => Dialog::None,
        }
    }

    /// Where the ticked contacts go.
    fn ask_transfer(&mut self, ui: &mut egui::Ui, from: BookId, mut to: Option<BookId>, moving: bool) -> Dialog {
        // Another address book came to the front meanwhile (a file dropped on the window): its ticks aren't these.
        let Some(name) = self.books.get(self.current).filter(|book| book.id == from).map(|book| book.name.clone()) else { return Dialog::None };
        let (verb, hover) = if moving { ("Move", "Take them out of this address book and into the chosen one. The files change only when you save.") } else { ("Copy", "Put a copy of them into the chosen address book. Its file changes only when you save.") };
        let (mut go, mut close) = (false, false);
        close |= modal(ui, "transfer", 340.0, |ui| {
            ui.label(RichText::new(format!("{verb} {} To", count(self.checked.len(), "Contact"))).size(17.0).variation("wght", 600.0).strong());
            ui.add_space(4.0);
            let rows = self.books.len() as f32;
            let most = (ui.ctx().content_rect().height() - 190.0).max(60.0);
            list(ui, (rows * 26.0).min(most), |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for book in self.books.iter().filter(|book| book.id != from) {
                    let label = if book.read_only() { format!("{} (read-only)", book.name) } else { book.name.clone() };
                    let chosen = ui.add_enabled_ui(!book.read_only(), |ui| radio(ui, to == Some(book.id), &label)).inner;
                    if chosen.on_hover_text("Put them into this address book").on_disabled_hover_text("This file's layout can be read but not written").clicked() {
                        to = Some(book.id);
                    }
                }
                if radio(ui, to.is_none(), "New Address Book").on_hover_text("Put them into a new address book; Export keeps it as a file").clicked() {
                    to = None;
                }
            });
            ui.label(RichText::new(if moving { format!("They leave {name}; Copy To keeps them there.") } else { format!("{name} keeps them; Move To takes them out of it.") }).weak());
            ui.add_space(8.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                go = toolbox::primary(ui, true, verb).on_hover_text(hover).clicked() || ui.input(|i| i.key_pressed(Key::Enter));
                close = ui.add(Button::new("Cancel").min_size(egui::vec2(80.0, 26.0))).on_hover_text("Change nothing (Esc)").clicked();
            });
        });
        // Cancel with the keyboard on it: Return is its press, not the other button's.
        if close {
            Dialog::None
        } else if go {
            self.transfer(to, moving);
            Dialog::None
        } else {
            Dialog::Transfer { from, to, moving }
        }
    }

    fn duplicates(&mut self, ui: &mut egui::Ui, groups: Vec<Vec<usize>>) -> Dialog {
        let extra: usize = groups.iter().map(|g| g.len() - 1).sum();
        let book = &mut self.books[self.current];
        let (mut delete, mut close) = (false, false);
        close |= modal(ui, "duplicates", 420.0, |ui| {
            ui.label(RichText::new(format!("{} found", count(extra, "duplicate"))).size(17.0).variation("wght", 600.0).strong());
            let which = if groups.len() == 1 { "1 contact is".to_string() } else { format!("{} contacts are", groups.len()) };
            ui.label(format!("{which} in {} more than once. One of each is kept.", book.name));
            ui.add_space(8.0);
            egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                for group in &groups {
                    ui.horizontal(|ui| {
                        ui.label(book.contacts[group[0]].name());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(format!("× {}", group.len())).weak());
                        });
                    });
                }
            });
            ui.add_space(12.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let danger = Button::new(RichText::new("Delete Duplicates").color(Color32::WHITE)).fill(theme::of(ui).danger_fill).min_size(egui::vec2(0.0, 26.0));
                delete = ui.add(danger).on_hover_text("Delete the extra copies from this address book. The file changes only when you save.").clicked();
                let cancel = ui.add(Button::new("Cancel").min_size(egui::vec2(80.0, 26.0))).on_hover_text("Keep everything as it is (Esc or Return)");
                close = cancel.clicked() || ui.input(|i| i.key_pressed(Key::Enter));
            });
        });
        if delete {
            let removed = optimize::remove_duplicates(&mut book.contacts);
            book.changed = true;
            self.selected = None;
            self.checked.clear();
            self.status = format!("Deleted {}.", count(removed, "duplicate"));
            Dialog::None
        } else if close {
            Dialog::None
        } else {
            Dialog::Duplicates(groups)
        }
    }
}

/// The same contact, whatever its note says about recorded answers: recording one changes nothing else in it.
fn same_but_answers(a: &Contact, b: &Contact) -> bool {
    use hco_core::answers::without_answers;
    let (a_note, b_note) = (without_answers(&a.note), without_answers(&b.note));
    // Compared only when the notes agree: the rest is then the same or not, whatever their lines.
    a_note == b_note && *a == Contact { note: a.note.clone(), ..b.clone() }
}

/// Why a file could not be opened, and what to do, in words.
fn plain_error(path: &std::path::Path, error: String) -> String {
    match std::fs::File::open(path).map_err(|e| e.kind()) {
        Err(std::io::ErrorKind::NotFound) => "The file isn't there any more. It may have been moved, renamed or deleted: look for it and open it again.".into(),
        Err(std::io::ErrorKind::PermissionDenied) => "The system doesn't let this app read the file. Check the file's permissions, or copy it to another folder and open the copy.".into(),
        _ if path.is_dir() => "This is a folder. Open the contacts file inside it.".into(),
        _ => error,
    }
}

/// A short, stable mark for a text (FNV-1a), used to tell apart backups of files with the same name.
pub(crate) fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |hash, &byte| (hash ^ byte as u64).wrapping_mul(0x100000001b3))
}

/// The app's own folder for the current system.
pub fn default_data_dir() -> PathBuf {
    let home = PathBuf::from(std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).unwrap_or_default());
    if cfg!(target_os = "macos") {
        home.join("Library/Application Support/HerbsContactsOptimizer")
    } else if cfg!(windows) {
        std::env::var_os("APPDATA").map_or(home, PathBuf::from).join("HerbsContactsOptimizer")
    } else {
        std::env::var_os("XDG_DATA_HOME").map_or(home.join(".local/share"), PathBuf::from).join("HerbsContactsOptimizer")
    }
}

/// A dialog over the window. Returns whether it was dismissed (Esc or a click outside).
pub(crate) fn modal(ui: &mut egui::Ui, id: &'static str, width: f32, add: impl FnOnce(&mut egui::Ui)) -> bool {
    modal_at(ui, id, width, false, add)
}

/// The same; `low` puts it near the foot, so what is open under it stays in sight.
fn modal_at(ui: &mut egui::Ui, id: &'static str, width: f32, low: bool, add: impl FnOnce(&mut egui::Ui)) -> bool {
    let frame = egui::Frame::popup(ui.style()).inner_margin(20);
    let id = egui::Id::unique(id);
    // Near the top, ending at the last line; higher up when a tall dialog needs the room.
    let height = ui.ctx().memory(|memory| memory.area_rect(id)).map_or(0.0, |rect| rect.height());
    let room = ui.ctx().content_rect().height();
    let top = if low { (room - height - 24.0).max(8.0) } else { ((room - height) / 2.0).clamp(8.0, 80.0) };
    egui::Modal::new(id)
        .area(egui::Modal::default_area(id).anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, top)))
        .frame(frame)
        .show(ui.ctx(), |ui| {
            ui.set_width(width);
            // In GNOME's dark a button has the dialog's own colour: the line gives it its shape.
            outline_fields(ui);
            add(ui);
        })
        .should_close()
}

/// A work view drawn in the window itself (the main area or the contact's panel). Returns whether
/// Esc was pressed, which leaves it as Esc left the dialogs.
pub(crate) fn pane(ui: &mut egui::Ui, id: &'static str, add: impl FnOnce(&mut egui::Ui)) -> bool {
    // Esc in an open menu is the menu's: it only closes that.
    let menu = egui::Popup::is_any_open(ui.ctx());
    ui.push_id(id, |ui| {
        outline_fields(ui);
        add(ui);
    });
    // Under a question the view rests: the key is the question's.
    // Taken, so the view it goes back to, drawn in this same frame, doesn't close on it too.
    !menu && ui.is_enabled() && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape))
}

/// A scrolling list of exactly this height. Dialogs size themselves to their content, so a list
/// that sizes itself too makes the dialog creep for many frames; a fixed height settles at once.
pub(crate) fn list(ui: &mut egui::Ui, height: f32, add: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), height), Layout::top_down(Align::Min), |ui| {
        ui.set_height(height);
        // Exactly this height, even below the scroll area's own minimum of 64 points.
        egui::ScrollArea::vertical().auto_shrink(false).min_scrolled_height(height).show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
    });
}

pub(crate) fn count(n: usize, noun: &str) -> String {
    format!("{n} {noun}{}", if n == 1 { "" } else { "s" })
}

/// The toolbar's Keep on Top: an upright outline push pin, drawn so it needs no font; highlighted while on.
fn pin_button(ui: &mut egui::Ui, on: bool, shortcut: &str) -> egui::Response {
    let (fill, color) = if on { (ui.visuals().selection.bg_fill, Color32::WHITE) } else { (ui.visuals().widgets.inactive.weak_bg_fill, ui.visuals().widgets.inactive.fg_stroke.color) };
    let response = ui.add(Button::new("     ").fill(fill).min_size(egui::vec2(34.0, 26.0)));
    let (c, v, stroke, p) = (response.rect.center(), egui::vec2, egui::Stroke::new(1.4, color), ui.painter());
    // Head, body narrowing to a collar, the collar, and the needle.
    for (from, to) in [(v(-4.0, -7.5), v(4.0, -7.5)), (v(-2.5, -7.5), v(-2.5, -2.0)), (v(2.5, -7.5), v(2.5, -2.0)), (v(-2.5, -2.0), v(-5.5, 1.5)), (v(2.5, -2.0), v(5.5, 1.5)), (v(-5.5, 1.5), v(5.5, 1.5)), (v(0.0, 1.5), v(0.0, 8.0))] {
        p.line_segment([c + from, c + to], stroke);
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, "Keep on Top"));
    response.on_hover_text(format!("{KEEP_ON_TOP_HOVER} ({shortcut})"))
}

fn item(ui: &mut egui::Ui, command: &mut Option<Command>, value: Command, enabled: bool, label: &str, shortcut: &str, hover: &str) {
    let button = Button::new(label).shortcut_text(shortcut);
    if ui.add_enabled(enabled, button).on_hover_text(hover).on_disabled_hover_text(hover).clicked() {
        *command = Some(value);
    }
}

pub(crate) fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(14.0);
    ui.label(heading(title));
    ui.add_space(2.0);
}

/// A small heading over a part of the window.
pub(crate) fn heading(title: &str) -> RichText {
    RichText::new(title).small().weak().variation("wght", 600.0)
}

/// Paints over a whole row of the list from within its first cell, which is clipped to itself.
fn across_painter(ui: &egui::Ui, x: egui::Rangef, y: egui::Rangef) -> egui::Painter {
    let mut painter = egui::Painter::new(ui.ctx().clone(), ui.layer_id(), egui::Rect::from_x_y_ranges(x, y));
    painter.set_opacity(ui.opacity());
    painter
}

/// The word before a value, ending where every other one ends.
pub(crate) fn kind_label(ui: &mut egui::Ui, kind: &str, height: f32) {
    const WIDTH: f32 = 58.0;
    ui.allocate_ui_with_layout(egui::vec2(WIDTH, height), Layout::right_to_left(Align::Center), |ui| {
        ui.set_min_size(egui::vec2(WIDTH, height));
        let wide = ui.fonts_mut(|fonts| fonts.layout_no_wrap(kind.to_string(), egui::TextStyle::Body.resolve(ui.style()), Color32::WHITE).size().x);
        let text = RichText::new(kind).weak();
        let label = ui.add(Label::new(if wide > WIDTH { text.small() } else { text }).truncate());
        if wide > WIDTH {
            label.on_hover_text(kind);
        }
    });
}

/// A button whose word and outline are red.
pub(crate) fn danger_button(ui: &egui::Ui, text: &str) -> Button<'static> {
    let red = theme::of(ui).danger;
    Button::new(RichText::new(text).color(red)).stroke(egui::Stroke::new(1.0, red))
}

/// A small button with a minus, drawn so it is sharp at any size.
pub(crate) fn minus_button(ui: &mut egui::Ui, enabled: bool, color: Color32) -> egui::Response {
    let button = ui.add_enabled(enabled, Button::new("   ").min_size(egui::vec2(26.0, 22.0)));
    let middle = button.rect.center();
    ui.painter().hline(middle.x - 5.0..=middle.x + 5.0, middle.y, egui::Stroke::new(1.6, if enabled { color } else { color.gamma_multiply(0.5) }));
    button
}

/// The text field with the keyboard gets a ring in the accent's colour: egui's own is white, unseen on light.
fn focus_ring(ui: &egui::Ui) {
    let ctx = ui.ctx();
    if !ctx.text_edit_focused() {
        return;
    }
    if let Some(field) = ctx.memory(|memory| memory.focused()).and_then(|id| ctx.read_response(id)) {
        let painter = ctx.layer_painter(field.layer_id).with_clip_rect(field.interact_rect.expand(1.5));
        painter.rect_stroke(field.rect, 6.0, egui::Stroke::new(1.5, ui.visuals().selection.bg_fill), egui::StrokeKind::Inside);
    }
}

/// Text fields as light as what is behind them get a thin outline; on buttons the line doesn't show.
pub(crate) fn outline_fields(ui: &mut egui::Ui) {
    let line = theme::of(ui).separator;
    let widgets = &mut ui.visuals_mut().widgets;
    widgets.inactive.bg_stroke = egui::Stroke::new(1.0, line);
    widgets.hovered.bg_stroke = egui::Stroke::new(1.0, line);
}

/// The space for a tick box or radio button with its word, and where the box stands in it.
fn choice(ui: &mut egui::Ui, text: egui::WidgetText) -> (egui::Response, egui::Rect) {
    const BOX: f32 = 14.0;
    let gap = if text.text().is_empty() { 0.0 } else { 7.0 };
    let wrap = ui.style().wrap_mode.unwrap_or(egui::TextWrapMode::Extend);
    let galley = text.into_galley(ui, Some(wrap), ui.available_width() - BOX - gap - 2.0, egui::TextStyle::Button);
    let size = egui::vec2(BOX + gap + 2.0 + galley.size().x, ui.spacing().interact_size.y.max(galley.size().y));
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let icon = egui::Rect::from_center_size(egui::pos2(rect.left() + 1.0 + BOX / 2.0, rect.center().y), egui::vec2(BOX, BOX));
    ui.painter().galley(egui::pos2(icon.right() + gap, rect.center().y - galley.size().y / 2.0), galley, ui.visuals().text_color());
    if response.has_focus() {
        ui.painter().rect_stroke(icon.expand(2.0), 5.0, egui::Stroke::new(1.5, ui.visuals().selection.bg_fill), egui::StrokeKind::Outside);
    }
    (response, icon)
}

/// A tick box with something, a contact's picture, between the box and its words.
pub(crate) fn checkbox_with(ui: &mut egui::Ui, on: &mut bool, text: &str, part: bool, face: impl FnOnce(&mut egui::Ui)) -> egui::Response {
    let box_ = checkbox(ui, on, "", part);
    face(ui);
    let galley = egui::WidgetText::from(text).into_galley(ui, Some(egui::TextWrapMode::Truncate), ui.available_width(), egui::TextStyle::Button);
    let (rect, words) = ui.allocate_exact_size(egui::vec2(galley.size().x, ui.spacing().interact_size.y), Sense::click());
    ui.painter().galley(egui::pos2(rect.left(), rect.center().y - galley.size().y / 2.0), galley, ui.visuals().text_color());
    // Only the box is a control for screen readers; a press on the words is a press on it.
    let enabled = ui.is_enabled();
    if words.clicked() {
        *on = !*on;
    }
    let ticked = *on;
    box_.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, ticked, text));
    box_.union(words)
}

/// A tick box with a clear outline, filled with the accent and a white tick when ticked (a dash for a part).
pub(crate) fn checkbox(ui: &mut egui::Ui, on: &mut bool, text: impl Into<egui::WidgetText>, part: bool) -> egui::Response {
    let text = text.into();
    let label = text.text().to_string();
    let (mut response, icon) = choice(ui, text);
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let (enabled, ticked) = (ui.is_enabled(), *on);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, ticked, &label));
    let (accent, outline, field) = (ui.visuals().selection.bg_fill, theme::of(ui).secondary, ui.visuals().text_edit_bg_color());
    let painter = ui.painter();
    if ticked {
        painter.rect_filled(icon, 3.5, accent);
        let (c, white) = (icon.center(), egui::Stroke::new(1.8, Color32::WHITE));
        if part {
            painter.hline(c.x - 3.5..=c.x + 3.5, c.y, white);
        } else {
            painter.line(vec![c + egui::vec2(-3.5, 0.2), c + egui::vec2(-1.0, 2.8), c + egui::vec2(3.6, -2.8)], white);
        }
        // On a selected row, which has the accent's colour too, the box still shows.
        painter.rect_stroke(icon, 3.5, egui::Stroke::new(1.0, Color32::from_white_alpha(150)), egui::StrokeKind::Inside);
    } else {
        painter.rect(icon, 3.5, field, egui::Stroke::new(if response.hovered() { 1.5 } else { 1.0 }, outline), egui::StrokeKind::Inside);
    }
    response
}

/// A radio button with a clear outline.
pub(crate) fn radio(ui: &mut egui::Ui, on: bool, label: &str) -> egui::Response {
    let (response, icon) = ui.scope(|ui| {
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
        choice(ui, label.into())
    }).inner;
    let enabled = ui.is_enabled();
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, enabled, on, label));
    let outline = if on { ui.visuals().selection.bg_fill } else { theme::of(ui).secondary };
    ui.painter().circle(icon.center(), 6.5, ui.visuals().text_edit_bg_color(), egui::Stroke::new(1.0, outline));
    if on {
        ui.painter().circle_filled(icon.center(), 3.5, outline);
    }
    response
}

/// How wide these words are.
fn wide_of(ui: &egui::Ui, words: &str, font: egui::FontId) -> f32 {
    ui.fonts_mut(|fonts| fonts.layout_no_wrap(words.to_string(), font, Color32::WHITE).size().x)
}

/// An address book's row in the sidebar: filled with the selection's colour when it is shown or chosen.
fn book_row(ui: &mut egui::Ui, label: &str, book: &Book, on: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 24.0), Sense::click_and_drag());
    let enabled = ui.is_enabled();
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, on, label));
    let visuals = ui.visuals();
    let (name, quiet) = if on { (Color32::WHITE, Color32::WHITE) } else { (visuals.text_color(), theme::of(ui).secondary) };
    if on {
        ui.painter().rect_filled(rect, 6.0, visuals.selection.bg_fill);
    } else if response.hovered() {
        ui.painter().rect_filled(rect, 6.0, theme::of(ui).capsule);
    }
    if response.has_focus() {
        ui.painter().rect_stroke(rect, 6.0, egui::Stroke::new(1.5, name), egui::StrokeKind::Inside);
    }
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect.shrink2(egui::vec2(6.0, 0.0))).layout(Layout::right_to_left(Align::Center)), |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let text = |text: RichText, color: Color32| Label::new(text.color(color)).selectable(false).truncate();
        ui.add(text(RichText::new(book.contacts.len().to_string()), quiet));
        if book.read_only() {
            let font = |style: egui::TextStyle| style.resolve(ui.style());
            let (body, small) = (font(egui::TextStyle::Body), font(egui::TextStyle::Small));
            let (needed, words) = (wide_of(ui, label, body), wide_of(ui, "(read-only)", small));
            if needed + words + 4.0 <= ui.available_width() {
                ui.add(text(RichText::new("(read-only)").small(), quiet));
            } else {
                // The name comes first: a small lock says the same.
                let (place, lock) = ui.allocate_exact_size(egui::vec2(10.0, 14.0), Sense::hover());
                lock.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, "(read-only)"));
                let c = place.center();
                ui.painter().rect_filled(egui::Rect::from_min_max(c + egui::vec2(-4.0, -1.0), c + egui::vec2(4.0, 5.0)), 1.5, quiet);
                let arc: Vec<egui::Pos2> = [(-2.5, -1.0), (-2.5, -3.5), (-1.5, -5.0), (1.5, -5.0), (2.5, -3.5), (2.5, -1.0)].into_iter().map(|(x, y)| c + egui::vec2(x, y)).collect();
                ui.painter().line(arc, egui::Stroke::new(1.2, quiet));
            }
        }
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            // For the eye only: the row itself has the name for screen readers.
            let galley = egui::WidgetText::from(label).into_galley(ui, Some(egui::TextWrapMode::Truncate), ui.available_width(), egui::TextStyle::Body);
            let place = ui.available_rect_before_wrap();
            ui.painter().galley(egui::pos2(place.left(), place.center().y - galley.size().y / 2.0), galley, name);
        });
    });
    response
}

fn row(ui: &mut egui::Ui, kind: &str, value: &str) {
    labelled(ui, if kind.is_empty() { "other" } else { kind }, value);
}

/// A value after its word, in the panel's two columns.
fn labelled(ui: &mut egui::Ui, word: &str, value: &str) {
    ui.horizontal_top(|ui| {
        let height = ui.text_style_height(&egui::TextStyle::Body);
        kind_label(ui, word, height);
        ui.add(Label::new(value).wrap());
    });
}

fn typed_section(ui: &mut egui::Ui, title: &str, values: &[Typed]) {
    if values.is_empty() {
        return;
    }
    section(ui, title);
    for value in values {
        row(ui, &value.kind, &value.value);
    }
}

/// The width of a filter's last box, so the Remove buttons line up.
const VALUE_WIDTH: f32 = 248.0;

/// The three kinds of filter, as the first box of a filter row offers them.
const KINDS: [&str; 6] = ["Text", "Data", "Group", "Number type", "WhatsApp", "Telegram"];

fn kind_of(rule: &Rule) -> usize {
    match rule {
        Rule::Text(_) => 0,
        Rule::Has(_) => 1,
        Rule::Group(_) => 2,
        Rule::Type(_) => 3,
        Rule::WhatsApp(_) => 4,
        Rule::Telegram(_) => 5,
    }
}

/// One filter: what it looks at, which way round, and its text, kind of data or group.
fn filter_row(ui: &mut egui::Ui, filter: &mut Filter, groups: &[String]) {
    outline_fields(ui);
    let mut kind = kind_of(&filter.rule);
    let combo = egui::ComboBox::from_id_salt("kind").selected_text(KINDS[kind]).width(110.0).show_ui(ui, |ui| {
        for (at, label) in KINDS.iter().enumerate() {
            ui.selectable_value(&mut kind, at, *label);
        }
    });
    combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, format!("Filter by: {}", KINDS[kind])));
    combo.response.on_hover_text("Filter by a text, a kind of data, a group, the type of a number, or your WhatsApp and Telegram answers");
    if kind != kind_of(&filter.rule) {
        filter.rule = match kind {
            0 => Rule::Text(String::new()),
            1 => Rule::Has(Field::Phone),
            3 => Rule::Type(hco_core::numbers::NumberType::Mobile),
            4 => Rule::WhatsApp(Some(true)),
            5 => Rule::Telegram(Some(true)),
            _ => Rule::Group(groups.first().cloned().unwrap_or_default()),
        };
    }

    let (yes, no) = match filter.rule {
        Rule::Text(_) => ("Contains", "Does not contain"),
        Rule::Has(_) | Rule::Type(_) | Rule::WhatsApp(_) | Rule::Telegram(_) => ("Has", "Lacks"),
        Rule::Group(_) => ("In group", "Not in group"),
    };
    let way = |negate: bool| if negate { no } else { yes };
    let combo = egui::ComboBox::from_id_salt("way").selected_text(way(filter.negate)).width(150.0).show_ui(ui, |ui| {
        ui.selectable_value(&mut filter.negate, false, yes);
        ui.selectable_value(&mut filter.negate, true, no);
    });
    let now = way(filter.negate);
    combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, format!("Match: {now}")));
    combo.response.on_hover_text("Show the contacts that match, or the ones that do not");

    match &mut filter.rule {
        Rule::Text(text) => {
            let field = ui.add(egui::TextEdit::singleline(text).hint_text("Text").desired_width(VALUE_WIDTH).align(egui::Align2::LEFT_CENTER));
            field.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Filter text"));
            field.on_hover_text("Looked for in every part of the contact: names, numbers, addresses, notes, groups");
        }
        Rule::Has(field) => {
            let combo = egui::ComboBox::from_id_salt("field").selected_text(field.label()).width(VALUE_WIDTH).show_ui(ui, |ui| {
                for f in Field::ALL {
                    ui.selectable_value(field, f, f.label());
                }
            });
            let now = field.label();
            combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, format!("Data: {now}")));
            combo.response.on_hover_text("The kind of data the contact has or lacks");
        }
        Rule::Type(kind) => {
            let combo = egui::ComboBox::from_id_salt("type").selected_text(kind.label()).width(VALUE_WIDTH).show_ui(ui, |ui| {
                for each in hco_core::numbers::NumberType::ALL {
                    ui.selectable_value(kind, each, each.label());
                }
            });
            let now = kind.label();
            combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, format!("Number type: {now}")));
            combo.response.on_hover_text("The kind of number, told from the number alone");
        }
        Rule::WhatsApp(answer) => answer_filter(ui, Service::WhatsApp, answer),
        Rule::Telegram(answer) => answer_filter(ui, Service::Telegram, answer),
        Rule::Group(group) => {
            if groups.is_empty() {
                ui.add_sized([VALUE_WIDTH, 20.0], Label::new(RichText::new("No contact here is in a group").weak()));
            } else {
                let shown = if group.is_empty() { "Choose a group" } else { group.as_str() }.to_string();
                let combo = egui::ComboBox::from_id_salt("group").selected_text(shown.as_str()).width(VALUE_WIDTH).show_ui(ui, |ui| {
                    for g in groups {
                        ui.selectable_value(group, g.clone(), g);
                    }
                });
                combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, format!("Group: {shown}")));
                combo.response.on_hover_text("The group the contact is in, or outside of");
            }
        }
    }
}

/// The value of a filter by recorded answer.
fn answer_filter(ui: &mut egui::Ui, service: Service, answer: &mut Option<bool>) {
    let label = |answer: Option<bool>| match answer {
        Some(yes) => format!("a number {}", service.words(yes)),
        None => format!("a number not checked{}", if service == Service::Telegram { " on Telegram" } else { "" }),
    };
    let now = label(*answer);
    let combo = egui::ComboBox::from_id_salt(("answer filter", service.name())).selected_text(now.as_str()).width(VALUE_WIDTH).show_ui(ui, |ui| {
        for each in [Some(true), Some(false), None] {
            ui.selectable_value(answer, each, label(each));
        }
    });
    combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, format!("{}: {now}", service.name())));
    combo.response.on_hover_text(match service {
        Service::WhatsApp => "The answer you recorded in Check Numbers. Not on WhatsApp is no proof that a number is dead",
        Service::Telegram => "The answer you recorded in Check Numbers. Not found on Telegram may only mean that the person hides from being found by number",
    });
}

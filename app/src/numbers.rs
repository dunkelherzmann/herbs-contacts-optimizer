//! Phone numbers' types and the answers recorded about them: the Number Types view, which only
//! looks, and Check Numbers, where the user opens each number and records what WhatsApp shows.
//! The app itself asks WhatsApp nothing.

use crate::history::BookId;
use crate::toolbox::{button, footer, group_header, shown_name, FOOTER};
use crate::ui::{count, list, pane, AppState, Dialog};
use egui::{Align, Button, Key, Label, Layout, Modifiers, RichText, Sense};
use hco_core::answers::{day, Answer, Answers, Service};
use hco_core::countries::COUNTRIES;
use hco_core::numbers::{read, NumberType, Read, Reason};
use hco_core::Contact;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

const FILE: &str = "number-answers.json";

/// What the app knows about phone numbers.
#[derive(Default)]
pub struct Numbers {
    /// The country for numbers without a code, as chosen, and else as most numbers here have it.
    chosen: Option<&'static str>,
    guess: Option<&'static str>,
    guessed_for: Option<BookId>,
    seen: RefCell<HashMap<String, Result<Read, Reason>>>,
    pub answers: Answers,
    /// The answers' file could not be read or set aside: it is never written over.
    blocked: bool,
    backed_up: Option<String>,
    /// Where the two views were, for this address book.
    types_at: Option<(BookId, NumberType, AnswerFilter, Service)>,
    check_at: Option<(BookId, usize)>,
    /// What Next Unchecked looks for in Check Numbers.
    pub seek: Seek,
}

fn country_name(iso: &str) -> &str {
    COUNTRIES.iter().find(|c| c.iso == iso).map_or("another country", |c| c.name)
}

fn country_label(iso: &str) -> String {
    COUNTRIES.iter().find(|c| c.iso == iso).map_or_else(|| iso.to_string(), |c| format!("{} (+{})", c.name, c.code))
}

fn reason_words(reason: Reason) -> String {
    match reason {
        Reason::NotANumber => "Not a phone number".into(),
        Reason::NoCountry => "No country code, and no country chosen".into(),
        Reason::TooShort(iso) => format!("Too short for {}", country_name(iso)),
        Reason::TooLong(iso) => format!("Too long for {}", country_name(iso)),
        Reason::NoSuchRange(iso) => format!("No such range in {}", country_name(iso)),
    }
}

impl Numbers {
    pub fn chosen(&self) -> Option<&'static str> {
        self.chosen
    }

    pub fn country(&self) -> Option<&'static str> {
        self.chosen.or(self.guess)
    }

    pub fn choose(&mut self, iso: Option<&'static str>) {
        self.chosen = iso;
        self.seen.borrow_mut().clear();
    }

    /// The country most of this address book's numbers have, for those without a code.
    pub fn guess_from(&mut self, book: BookId, contacts: &[Contact]) {
        // Once for an address book: an answer recorded under the guess must not lose its number when a contact goes.
        if self.guessed_for == Some(book) {
            return;
        }
        let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
        for read in contacts.iter().flat_map(|c| &c.phones).filter(|p| p.value.trim_start().starts_with('+')).filter_map(|p| read(&p.value, None).ok()) {
            *counts.entry(read.iso).or_default() += 1;
        }
        counts.remove("001");
        self.guess = counts.into_iter().max_by_key(|&(_, n)| n).map(|(iso, _)| iso);
        self.guessed_for = Some(book);
        self.seen.borrow_mut().clear();
    }

    pub fn read(&self, number: &str) -> Result<Read, Reason> {
        self.seen.borrow_mut().entry(number.to_string()).or_insert_with(|| read(number, self.country())).clone()
    }

    pub fn number_type(&self, number: &str) -> NumberType {
        self.read(number).map_or(NumberType::Unknown, |r| r.detail.number_type())
    }

    pub fn answer(&self, service: Service, number: &str) -> Option<&Answer> {
        self.answers.get(&self.read(number).ok()?.full, service.key())
    }

    pub fn on(&self, service: Service, number: &str) -> Option<bool> {
        self.answer(service, number).map(|a| a.yes)
    }

    pub fn on_whatsapp(&self, number: &str) -> Option<bool> {
        self.on(Service::WhatsApp, number)
    }

    /// The type to show beside a number; none where the saved label says it already.
    pub fn word_beside(&self, number: &str, label: &str) -> Option<&'static str> {
        let word = self.number_type(number).word();
        (word != label && !(word == "mobile" && label == "cell")).then_some(word)
    }

    /// A number's exact kind, country and answer, for its hover text.
    pub fn hover(&self, number: &str) -> String {
        let mut lines = match self.read(number) {
            Ok(r) => {
                let mut lines = vec![format!("{}, {}", r.detail.word(), country_name(r.iso))];
                if r.detail.number_type() == NumberType::FixedOrMobile {
                    lines.push("Its country shares one range for both".into());
                }
                if !number.trim_start().starts_with('+') {
                    if let Some(country) = self.country() {
                        lines.push(format!("read as {}", country_label(country)));
                    }
                }
                lines
            }
            Err(reason) => vec![reason_words(reason)],
        };
        for service in Service::ALL {
            if let Some(answer) = self.answer(service, number) {
                let words = service.words(answer.yes);
                lines.push(format!("{}{}, recorded {}", words[..1].to_uppercase(), &words[1..], answer.date));
                lines.push(match (service, answer.yes) {
                    (_, true) => "This shows it is in use, not whose it is".into(),
                    (Service::WhatsApp, false) => "That is no proof that the number is dead".into(),
                    (Service::Telegram, false) => "The person may only be hiding from being found by number".into(),
                });
            }
        }
        lines.join("\n")
    }
}

fn millis() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis())
}

fn answer_backups(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("number-answers-"))).collect();
    found.sort();
    found
}

impl AppState {
    /// Reads the recorded answers. A file that cannot be understood is set aside, never written over.
    pub fn load_answers(&mut self) {
        let path = self.data_dir.join(FILE);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
            Err(error) => {
                self.numbers.blocked = true;
                self.say("The recorded answers could not be read".into(), format!("{error}. The file stays as it is, and no answer can be recorded until it can be read."));
                return;
            }
        };
        match Answers::from_json(&text) {
            Some(answers) => {
                self.numbers.answers = answers;
                self.numbers.backed_up = None;
            }
            None => {
                let aside = self.data_dir.join(format!("number-answers-unreadable-{}.json", millis()));
                self.numbers.blocked = std::fs::rename(&path, &aside).is_err();
                let text = if self.numbers.blocked {
                    "The file is damaged and could not be set aside, so no answer can be recorded.".to_string()
                } else {
                    format!("The file is damaged. It was set aside as {}, and recording starts anew. Restore Backup can bring earlier answers back.", aside.display())
                };
                self.say("The recorded answers could not be read".into(), text);
            }
        }
    }

    /// Writes the answers; false, with the reason in the status line, when that failed.
    fn save_answers(&mut self) -> bool {
        if self.numbers.blocked {
            self.status = "The answer was not kept: the file of answers can't be read.".into();
            return false;
        }
        let path = self.data_dir.join(FILE);
        let fresh = path.with_extension("saving");
        let saved = std::fs::create_dir_all(&self.data_dir).and_then(|_| std::fs::write(&fresh, self.numbers.answers.to_json())).and_then(|_| std::fs::rename(&fresh, &path));
        if let Err(error) = &saved {
            self.status = format!("The answer was not kept: {error}");
        }
        saved.is_ok()
    }

    /// Copies the answers to the backups folder when they changed since the last copy; keeps ten.
    pub(crate) fn back_up_answers(&mut self) {
        let text = self.numbers.answers.to_json();
        if self.numbers.answers.is_empty() || self.numbers.backed_up.as_ref() == Some(&text) {
            return;
        }
        let dir = self.backups();
        let kept = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(dir.join(format!("number-answers-{:015}.json", millis())), &text));
        if kept.is_ok() {
            self.numbers.backed_up = Some(text);
            let all = answer_backups(&dir);
            for old in all.iter().take(all.len().saturating_sub(10)) {
                let _ = std::fs::remove_file(old);
            }
        }
    }

    /// Brings the newest earlier answers back, as Restore Backup's tick asks.
    pub(crate) fn restore_answers(&mut self) -> bool {
        let now = self.numbers.answers.to_json();
        let earlier = answer_backups(&self.backups()).into_iter().rev().find_map(|path| std::fs::read_to_string(path).ok().filter(|text| *text != now).and_then(|text| Answers::from_json(&text)));
        let Some(answers) = earlier else { return false };
        self.back_up_answers();
        let before = std::mem::replace(&mut self.numbers.answers, answers);
        if !self.save_answers() {
            self.numbers.answers = before;
            return false;
        }
        true
    }
}

/// "Numbers without a country code are from", and the country.
fn country_row(ui: &mut egui::Ui, state: &mut AppState, label: &str) {
    let without = state.books.get(state.current).map_or(0, |b| b.contacts.iter().flat_map(|c| &c.phones).filter(|p| !p.value.trim_start().starts_with('+') && p.value.chars().any(|c| c.is_ascii_digit())).count());
    ui.label(label);
    let before = state.numbers.country();
    let mut picked = before;
    let shown = before.map_or("Choose a country".to_string(), country_label);
    ui.add_enabled_ui(without > 0, |ui| {
        let combo = egui::ComboBox::from_id_salt("number country").selected_text(shown.as_str()).width(170.0).height(260.0).show_ui(ui, |ui| {
            for c in COUNTRIES.iter() {
                ui.selectable_value(&mut picked, Some(c.iso), format!("{} (+{})", c.name, c.code));
            }
        });
        combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, without > 0, format!("Country: {shown}")));
        combo.response.on_hover_text(format!("How to read numbers without a country code; {without} here have none. The numbers are not changed.")).on_disabled_hover_text("Every number has a country code.");
    });
    if picked != before {
        state.numbers.choose(picked);
        state.save_settings();
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum AnswerFilter {
    #[default]
    Any,
    Yes,
    No,
    Unchecked,
}

impl AnswerFilter {
    const ALL: [AnswerFilter; 4] = [AnswerFilter::Any, AnswerFilter::Yes, AnswerFilter::No, AnswerFilter::Unchecked];

    fn label(self, service: Service) -> &'static str {
        match (self, service) {
            (AnswerFilter::Any, _) => "Any answer",
            (AnswerFilter::Yes, Service::WhatsApp) => "On WhatsApp",
            (AnswerFilter::Yes, Service::Telegram) => "On Telegram",
            (AnswerFilter::No, Service::WhatsApp) => "Not on WhatsApp",
            (AnswerFilter::No, Service::Telegram) => "Not found on Telegram",
            (AnswerFilter::Unchecked, _) => "Not checked",
        }
    }

    fn lets_through(self, answer: Option<bool>) -> bool {
        match self {
            AnswerFilter::Any => true,
            AnswerFilter::Yes => answer == Some(true),
            AnswerFilter::No => answer == Some(false),
            AnswerFilter::Unchecked => answer.is_none(),
        }
    }
}

/// One distinct number of the address book.
struct Entry {
    shown: String,
    kind: NumberType,
    answer: Option<bool>,
    openable: bool,
    /// Who has it, and as what.
    holders: Vec<(usize, String)>,
}

/// Every distinct number, in the contacts' order.
fn entries(state: &AppState, service: Service) -> Vec<Entry> {
    let Some(book) = state.books.get(state.current) else { return Vec::new() };
    let mut at: HashMap<String, usize> = HashMap::new();
    let mut found: Vec<Entry> = Vec::new();
    for (index, c) in book.contacts.iter().enumerate() {
        for phone in c.phones.iter().filter(|p| !p.value.trim().is_empty()) {
            let read = state.numbers.read(&phone.value);
            // A number that can't be read is told apart by its digits, or by its text when it has none.
            let key = read.as_ref().map_or_else(|_| {
                let digits: String = phone.value.chars().filter(char::is_ascii_digit).collect();
                if digits.is_empty() { phone.value.trim().to_string() } else { digits }
            }, |r| r.full.clone());
            let place = *at.entry(key).or_insert_with(|| {
                found.push(Entry { shown: phone.value.clone(), kind: state.numbers.number_type(&phone.value), answer: state.numbers.on(service, &phone.value), openable: read.is_ok(), holders: Vec::new() });
                found.len() - 1
            });
            if !found[place].holders.iter().any(|(holder, _)| *holder == index) {
                found[place].holders.push((index, phone.kind.clone()));
            }
        }
    }
    found
}

/// Number Types: every number by its type, with the answers. It changes nothing.
pub struct TypesView {
    service: Service,
    kind: Option<NumberType>,
    answer: AnswerFilter,
}

impl TypesView {
    pub fn open(state: &mut AppState) -> Dialog {
        let book = state.books.get(state.current).map(|b| b.id);
        let at = state.numbers.types_at.filter(|(id, ..)| Some(*id) == book);
        Dialog::NumberTypes(TypesView { service: at.map_or(Service::WhatsApp, |a| a.3), kind: at.as_ref().map(|a| a.1), answer: at.map_or(AnswerFilter::Any, |a| a.2) })
    }

    pub fn show(mut self, ui: &mut egui::Ui, state: &mut AppState) -> Dialog {
        let (mut back, mut close, mut check, mut go) = (false, false, false, None);
        let closed = pane(ui, "number types", |ui| {
            let all = entries(state, self.service);
            let low = ui.available_height() < 460.0;
            let title = RichText::new("Number Types").size(17.0).variation("wght", 600.0).strong();
            ui.horizontal(|ui| {
                back = ui.add(Button::new("‹ Toolbox")).on_hover_text("Back to the Toolbox").clicked();
                if low {
                    ui.label(title.clone());
                }
            });
            if !low {
                ui.add_space(4.0);
                ui.label(title);
            }
            if all.is_empty() {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| ui.label(RichText::new("No phone numbers in this address book").weak()));
                footer(ui, |ui| close = button(ui, "Close").on_hover_text("Close Number Types (Esc)").clicked());
                return;
            }
            if low {
                let line = if self.service == Service::Telegram { "Told from the number alone. Not found on Telegram may only mean hidden; a Yes doesn't show whose it is." } else { "Told from the number alone. A No is no proof that it is dead, a Yes doesn't show whose it is." };
                ui.add(Label::new(RichText::new(line).small().weak()).truncate());
            }
            let lines = ["The type is told from the number alone; whether it is on WhatsApp is the answer you recorded. Nothing is changed here.", "A shop or office on an ordinary mobile or fixed number can't be told apart from a person.", "Not on WhatsApp is no proof that a number is dead, least of all in the USA; on WhatsApp doesn't show whose it is."];
            // All of them smaller where one would not fit its line.
            let too_wide = lines.iter().any(|line| ui.fonts_mut(|fonts| fonts.layout_no_wrap(line.to_string(), egui::TextStyle::Body.resolve(ui.style()), egui::Color32::WHITE).size().x) > ui.available_width());
            for line in lines.into_iter().filter(|_| !low) {
                ui.label(if too_wide { RichText::new(line).small().weak() } else { RichText::new(line).weak() });
            }
            if self.service == Service::Telegram && !low {
                ui.label(if too_wide { RichText::new(TELEGRAM_NO).small().weak() } else { RichText::new(TELEGRAM_NO).weak() });
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                // In the smallest window the long words would push the list under the next one.
                country_row(ui, state, if low { "No code:" } else { "Numbers without a country code are from" });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    check = button(ui, "Check Numbers").on_hover_text("Open each number in WhatsApp or Telegram yourself and record the answer").clicked();
                    let combo = egui::ComboBox::from_id_salt("service shown").selected_text(self.service.name()).width(90.0).show_ui(ui, |ui| {
                        for each in Service::ALL {
                            ui.selectable_value(&mut self.service, each, each.name());
                        }
                    });
                    combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, format!("Answers of: {}", self.service.name())));
                    combo.response.on_hover_text("Whose answers the figures and the list show");
                });
            });
            ui.separator();
            let of = |kind: NumberType| all.iter().filter(move |e| e.kind == kind);
            let kind = self.kind.filter(|&k| of(k).next().is_some()).or_else(|| NumberType::ALL.into_iter().find(|&k| of(k).next().is_some())).unwrap_or(NumberType::Mobile);
            self.kind = Some(kind);
            let height = (ui.available_height() - FOOTER - 4.0).max(40.0);
            // Both columns end above the footer, the line between them too.
            let columns = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(ui.available_width(), height));
            ui.scope_builder(egui::UiBuilder::new().max_rect(columns).layout(Layout::left_to_right(Align::Min)), |ui| {
                ui.set_clip_rect(ui.clip_rect().intersect(columns));
                let narrow = ui.available_width() < 560.0;
                ui.allocate_ui_with_layout(egui::vec2(if narrow { 190.0 } else { 330.0 }, height), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(if narrow { 190.0 } else { 330.0 });
                    ui.horizontal(|ui| {
                        group_header(ui, "TYPES");
                        if !narrow {
                            // Each heading ends where its figures end; ON WHATSAPP stands over the three answers.
                            // When the types scroll, their rows end before the scroll bar, and the headings with them.
                            let below = height - ui.min_rect().height() - 20.0;
                            let bar = if below < 28.0 * NumberType::ALL.len() as f32 { ui.spacing().scroll.allocated_width() } else { 0.0 };
                            let (end, y) = (ui.max_rect().right() - 8.0 - bar, ui.min_rect().center().y);
                            let (font, weak) = (egui::TextStyle::Small.resolve(ui.style()), ui.visuals().weak_text_color());
                            for (back, heading) in [(0.0, "Not Checked"), (82.0, "No"), (126.0, "Yes"), (174.0, "All")] {
                                ui.painter().text(egui::pos2(end - back, y + 14.0), egui::Align2::RIGHT_CENTER, heading, font.clone(), weak);
                            }
                            ui.painter().text(egui::pos2(end - 70.0, y), egui::Align2::CENTER_CENTER, format!("ON {}", self.service.name().to_uppercase()), font, weak);
                        }
                    });
                    if !narrow {
                        ui.add_space(14.0);
                    }
                    let room = (ui.max_rect().bottom() - ui.cursor().top()).max(28.0);
                    list(ui, room, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for each in NumberType::ALL {
                            let n = of(each).count();
                            let (yes, no) = (of(each).filter(|e| e.answer == Some(true)).count(), of(each).filter(|e| e.answer == Some(false)).count());
                            let (rect, row) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 28.0), if n > 0 { Sense::click() } else { Sense::hover() });
                            let on = each == kind;
                            row.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, n > 0, on, format!("{}: {n}, {yes} on {}, {no} not, {} not checked", each.title(), self.service.name(), n - yes - no)));
                            let visuals = ui.visuals();
                            if on {
                                ui.painter().rect_filled(rect, 6.0, visuals.selection.bg_fill);
                            } else if row.hovered() && n > 0 {
                                ui.painter().rect_filled(rect, 6.0, visuals.widgets.hovered.weak_bg_fill);
                            }
                            let (text, weak) = if on { (egui::Color32::WHITE, egui::Color32::WHITE) } else { (if n > 0 { visuals.text_color() } else { visuals.weak_text_color() }, visuals.weak_text_color()) };
                            let font = egui::TextStyle::Body.resolve(ui.style());
                            let y = rect.center().y;
                            let p = ui.painter();
                            p.text(egui::pos2(rect.left() + 8.0, y), egui::Align2::LEFT_CENTER, each.title(), font.clone(), text);
                            let end = rect.right() - 8.0;
                            if narrow {
                                p.text(egui::pos2(end, y), egui::Align2::RIGHT_CENTER, n.to_string(), font, weak);
                            } else {
                                // All, then Yes, No and Not Checked under their headings.
                                for (back, value) in [(0.0, n - yes - no), (82.0, no), (126.0, yes), (174.0, n)] {
                                    let figure = if value == 0 && back > 0.0 && back < 170.0 { "–".to_string() } else { value.to_string() };
                                    p.text(egui::pos2(end - back, y), egui::Align2::RIGHT_CENTER, figure, font.clone(), weak);
                                }
                            }
                            let closed_off = of(each).filter(|e| !e.openable).count();
                            let mut hover = if n > 0 { format!("Show the {}", count(n, "number")) } else { "No numbers of this type here".to_string() };
                            if closed_off > 0 {
                                hover.push_str(&format!("\n{closed_off} of these can't be opened"));
                            }
                            if row.on_hover_text(hover).clicked() && n > 0 {
                                self.kind = Some(each);
                            }
                        }
                    });
                });
                ui.separator();
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.horizontal(|ui| {
                        group_header(ui, &kind.title().to_uppercase());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let combo = egui::ComboBox::from_id_salt("answer shown").selected_text(self.answer.label(self.service)).width(if ui.available_width() < 260.0 { 110.0 } else { 160.0 }).show_ui(ui, |ui| {
                                for each in AnswerFilter::ALL {
                                    ui.selectable_value(&mut self.answer, each, each.label(self.service));
                                }
                            });
                            combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, format!("Answer: {}", self.answer.label(self.service))));
                            combo.response.on_hover_text("Show only the numbers with this answer");
                        });
                    });
                    ui.add(Label::new(if low { RichText::new(kind.line()).small().weak() } else { RichText::new(kind.line()).weak() }).wrap());
                    let Some(book) = state.books.get(state.current) else { return };
                    let mut rows: Vec<&Entry> = of(kind).filter(|e| self.answer.lets_through(e.answer)).collect();
                    rows.sort_by_cached_key(|e| hco_core::text::plain(&book.contacts[e.holders[0].0].name()));
                    if rows.is_empty() {
                        ui.add_space(14.0);
                        ui.label(RichText::new("No numbers with this answer").weak());
                        return;
                    }
                    let room = ui.available_height().max(40.0);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    egui::ScrollArea::vertical().id_salt(("numbers", kind.title())).max_height(room).min_scrolled_height(room).auto_shrink(false).show_rows(ui, 28.0, rows.len(), |ui, range| {
                        for at in range {
                            let e = rows[at];
                            let (rect, row) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 28.0), Sense::click());
                            let more = e.holders.len() - 1;
                            let name = shown_name(&book.contacts[e.holders[0].0]);
                            let who = if more == 0 { name } else { format!("{name} and {more} other{}", if more == 1 { "" } else { "s" }) };
                            row.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{who}, {}", e.shown)));
                            if row.hovered() || row.has_focus() {
                                ui.painter().rect_filled(rect, 6.0, ui.visuals().widgets.hovered.weak_bg_fill);
                            } else if at % 2 == 1 {
                                ui.painter().rect_filled(rect, 6.0, ui.visuals().faint_bg_color);
                            }
                            let inner = rect.shrink2(egui::vec2(8.0, 0.0));
                            ui.scope_builder(egui::UiBuilder::new().max_rect(inner).layout(Layout::right_to_left(Align::Center)), |ui| {
                                ui.add(Label::new(RichText::new("›").weak()).selectable(false));
                                // In a narrow list the number itself comes before the answer, which its hover text has.
                                if let Some(yes) = e.answer.filter(|_| self.answer == AnswerFilter::Any && inner.width() > 300.0) {
                                    ui.add(Label::new(RichText::new(self.service.words(yes)).small().weak()).selectable(false));
                                }
                                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                    // The number is what the list is for: the name ends in "…" before it does.
                                    let half = if inner.width() > 300.0 { (inner.width() * 0.42).min((ui.available_width() - 136.0).max(40.0)) } else { (ui.available_width() - 136.0).max(40.0) };
                                    ui.allocate_ui_with_layout(egui::vec2(half, 28.0), Layout::left_to_right(Align::Center), |ui| {
                                        ui.set_width(half);
                                        ui.add(Label::new(who.as_str()).selectable(false).truncate());
                                    });
                                    ui.add(Label::new(RichText::new(e.shown.as_str()).weak()).selectable(false).truncate());
                                });
                            });
                            let saved = e.holders.iter().map(|(index, kind)| format!("Saved in {}{}", shown_name(&book.contacts[*index]), if kind.is_empty() { String::new() } else { format!(" as {kind}") })).collect::<Vec<_>>().join("\n");
                            let row = row.on_hover_text(format!("{}\n{saved}\nClick to go to the contact", state.numbers.hover(&e.shown)));
                            if more == 0 {
                                if row.clicked() {
                                    go = Some(e.holders[0].0);
                                }
                            } else {
                                // Several contacts have it: which one?
                                egui::Popup::menu(&row).show(|ui| {
                                    for (index, _) in &e.holders {
                                        if ui.button(shown_name(&book.contacts[*index])).clicked() {
                                            go = Some(*index);
                                        }
                                    }
                                });
                            }
                        }
                    });
                });
            });
            footer(ui, |ui| close = button(ui, "Close").on_hover_text("Close Number Types (Esc)").clicked());
        });
        if let (Some(book), Some(kind)) = (state.books.get(state.current), self.kind) {
            state.numbers.types_at = Some((book.id, kind, self.answer, self.service));
        }
        if let Some(index) = go {
            state.selected = Some(index);
            state.scroll_to_selected = true;
            return Dialog::None;
        }
        if check {
            return CheckView::open(state, From::Types);
        }
        if back {
            return Dialog::Toolbox;
        }
        if close || closed { Dialog::None } else { Dialog::NumberTypes(self) }
    }
}

/// What a Telegram No is worth, always in sight where it stands.
const TELEGRAM_NO: &str = "A Telegram No may only mean that the person hides from being found by number.";

/// What Next Unchecked looks for.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Seek {
    #[default]
    WhatsApp,
    Telegram,
    Both,
}

impl Seek {
    const ALL: [Seek; 3] = [Seek::WhatsApp, Seek::Telegram, Seek::Both];

    fn label(self) -> &'static str {
        match self {
            Seek::WhatsApp => "WhatsApp",
            Seek::Telegram => "Telegram",
            Seek::Both => "Both",
        }
    }

    fn services(self) -> &'static [Service] {
        match self {
            Seek::WhatsApp => &[Service::WhatsApp],
            Seek::Telegram => &[Service::Telegram],
            Seek::Both => &Service::ALL,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum From {
    Toolbox,
    Types,
}

/// One note as it was and as it became, about one number.
struct NoteChange {
    index: usize,
    full: String,
    before: String,
    after: String,
}

/// Something done in Check Numbers, for Undo.
enum Done {
    /// With the notes it changed.
    Answer { service: Service, full: String, before: Option<Answer>, index: usize, row: usize, what: String, notes: Vec<NoteChange> },
    /// The notes given the answers recorded before, when the view opened.
    Noted { notes: Vec<NoteChange> },
    Deleted { index: usize, row: usize, what: String },
    /// A whole contact. What was done before it is undone after it, so its places are right again by then.
    Contact { index: usize, contact: Box<Contact>, ticked: bool, what: String },
    /// A contact changed in the editor, or a number's label: the contact as it was before.
    Edited { index: usize, before: Box<Contact>, what: String },
}

/// Check Numbers: contact by contact, every number, opened by the user's press and recorded by it.
pub struct CheckView {
    from: From,
    at: usize,
    row: usize,
    done: Vec<Done>,
    /// Set when the last unchecked number got its answer, or the view opened with none left.
    finished: bool,
    /// The last unchecked number was deleted: the contact stays, with its Put Back and a line saying so.
    gone_last: bool,
    /// Where to go on when the contact asked about is deleted.
    then: Option<usize>,
    /// What is typed in the label menu's own field.
    own: String,
}

impl CheckView {
    pub fn open(state: &mut AppState, from: From) -> Dialog {
        state.back_up_answers();
        let book = state.books.get(state.current).map(|b| b.id);
        let order = Self::order(state);
        let remembered = state.numbers.check_at.filter(|(id, at)| Some(*id) == book && order.contains(at)).map(|(_, at)| at);
        let selected = state.selected.filter(|at| order.contains(at));
        let mut view = CheckView { from, at: order.first().copied().unwrap_or(0), row: 0, done: Vec::new(), finished: false, gone_last: false, then: None, own: String::new() };
        match selected.or(remembered) {
            Some(at) => view.at = at,
            None => {
                if let Some(at) = order.iter().copied().find(|&at| Self::next_row(state, at, None).is_some()) {
                    view.at = at;
                }
            }
        }
        view.row = Self::next_row(state, view.at, None).unwrap_or(0);
        // What was recorded before goes into the notes too, as one thing Undo takes back.
        let numbers: std::collections::BTreeSet<String> = entries(state, Service::WhatsApp).iter().filter_map(|e| state.numbers.read(&e.shown).ok().map(|r| r.full)).collect();
        let mut notes = Vec::new();
        for full in numbers {
            if Service::ALL.iter().any(|service| state.numbers.answers.get(&full, service.key()).is_some()) {
                notes.extend(note_answers(state, &full));
            }
        }
        if !notes.is_empty() {
            let contacts: std::collections::BTreeSet<usize> = notes.iter().map(|n| n.index).collect();
            state.status = format!("The recorded answers are now in the notes of {}.", count(contacts.len(), "contact"));
            view.done.push(Done::Noted { notes });
        }
        view.finished = selected.is_none() && !order.iter().any(|&i| Self::next_row(state, i, None).is_some());
        Dialog::Check(Box::new(view))
    }

    /// Every contact with a number, in the list's order, whatever the search and filters hide.
    fn order(state: &AppState) -> Vec<usize> {
        let Some(book) = state.books.get(state.current) else { return Vec::new() };
        state.in_order((0..book.contacts.len()).filter(|&i| book.contacts[i].phones.iter().any(|p| !p.value.trim().is_empty())).collect())
    }

    /// True for a number that can be opened and has no answer yet in what Next Unchecked looks for.
    fn is_open(state: &AppState, number: &str) -> bool {
        state.numbers.read(number).is_ok() && state.numbers.seek.services().iter().any(|&service| state.numbers.answer(service, number).is_none())
    }

    /// The contact's first number that can be opened and has no answer, after `after`.
    fn next_row(state: &AppState, at: usize, after: Option<usize>) -> Option<usize> {
        let c = state.books.get(state.current)?.contacts.get(at)?;
        let open = |row: &usize| Self::is_open(state, &c.phones[*row].value);
        match after {
            Some(after) => (after + 1..c.phones.len()).find(open).or_else(|| (0..after.min(c.phones.len())).find(open)),
            None => (0..c.phones.len()).find(open),
        }
    }

    fn next_contact(&self, state: &AppState, order: &[usize]) -> Option<usize> {
        let here = order.iter().position(|&i| i == self.at).map_or(0, |p| p + 1);
        order[here.min(order.len())..].iter().chain(&order[..here.min(order.len())]).copied().find(|&i| i != self.at && Self::next_row(state, i, None).is_some())
    }

    /// Records an answer, or takes it back; true when it was kept.
    fn record(&mut self, state: &mut AppState, service: Service, row: usize, answer: Option<bool>) -> bool {
        let Some(number) = state.books.get(state.current).and_then(|b| b.contacts.get(self.at)).and_then(|c| c.phones.get(row)).map(|p| p.value.clone()) else { return false };
        let Ok(read) = state.numbers.read(&number) else { return false };
        let now = answer.map(|yes| Answer { yes, date: day((millis() / 1000) as u64) });
        let before = state.numbers.answers.set(&read.full, service.key(), now.clone());
        if !state.save_answers() {
            state.numbers.answers.set(&read.full, service.key(), before);
            return false;
        }
        let word = match answer {
            Some(true) => "Yes",
            Some(false) => "No",
            None => "not checked",
        };
        state.status = match answer {
            Some(yes) => format!("Recorded: {number} {} {}.", if service == Service::Telegram && !yes { "was" } else { "is" }, service.words(yes)),
            None => format!("Taken back: {number} is not checked in {}.", service.name()),
        };
        let notes = note_answers(state, &read.full);
        self.done.push(Done::Answer { service, full: read.full, before, index: self.at, row, what: format!("{number}, {}: {word}", service.name()), notes });
        true
    }

    /// The contact asked about is deleted: on to the next one.
    pub(crate) fn contact_deleted(&mut self, state: &mut AppState, index: usize, contact: Contact, ticked: bool) {
        let what = format!("{}, deleted", shown_name(&contact));
        self.done.push(Done::Contact { index, contact: Box::new(contact), ticked, what });
        self.at = self.then.take().map_or(0, |at| if at > index { at - 1 } else { at });
        self.row = Self::next_row(state, self.at, None).unwrap_or(0);
        self.gone_last = false;
        self.finished = !Self::order(state).iter().any(|&i| Self::next_row(state, i, None).is_some());
    }

    /// The contact was saved in the editor: one more thing Undo takes back.
    pub(crate) fn contact_edited(&mut self, state: &mut AppState, index: usize, before: Contact) {
        let Some(now) = state.books.get(state.current).and_then(|b| b.contacts.get(index)) else { return };
        if *now != before {
            let what = format!("{}, edited", shown_name(&before));
            self.done.push(Done::Edited { index, before: Box::new(before), what });
            self.finished = false;
            self.gone_last = false;
        }
    }

    /// Gives one number another label, in its row.
    fn relabel(&mut self, state: &mut AppState, row: usize, kind: &str) {
        let Some(book) = state.books.get_mut(state.current) else { return };
        let Some(c) = book.contacts.get_mut(self.at).filter(|c| c.phones.get(row).is_some_and(|p| p.kind != kind)) else { return };
        let before = Box::new(c.clone());
        let kind = &hco_core::Typed::new(kind, "").kind;
        if c.phones[row].kind == *kind {
            return;
        }
        c.phones[row].kind = kind.clone();
        book.changed = true;
        let what = format!("{}, {kind}", c.phones[row].value);
        state.status = format!("{} is now {kind}.", c.phones[row].value);
        self.done.push(Done::Edited { index: self.at, before, what });
    }

    fn undo(&mut self, state: &mut AppState) {
        match self.done.pop() {
            Some(Done::Edited { index, before, what }) => {
                let Some(book) = state.books.get_mut(state.current) else { return };
                if let Some(c) = book.contacts.get_mut(index) {
                    *c = *before;
                    book.changed = true;
                    state.status = format!("Undone: {what}.");
                    (self.at, self.row) = (index, 0);
                }
            }
            Some(Done::Contact { index, contact, ticked, what }) => {
                let Some(book) = state.books.get_mut(state.current) else { return };
                let index = index.min(book.contacts.len());
                book.contacts.insert(index, *contact);
                book.changed = true;
                // Ticks and the selection are places: those from here on move down one.
                state.checked = state.checked.iter().map(|&i| if i >= index { i + 1 } else { i }).collect();
                if ticked {
                    state.checked.insert(index);
                }
                state.selected = None;
                state.status = format!("Undone: {what}.");
                (self.at, self.row) = (index, 0);
            }
            Some(Done::Noted { notes }) => {
                undo_notes(state, notes);
                state.status = "Undone: the answers in the notes.".to_string();
            }
            Some(Done::Answer { service, full, before, index, row, what, notes }) => {
                let now = state.numbers.answers.get(&full, service.key()).cloned();
                state.numbers.answers.set(&full, service.key(), before.clone());
                if state.save_answers() {
                    undo_notes(state, notes);
                    state.status = format!("Undone: {what}.");
                    (self.at, self.row) = (index, row);
                } else {
                    state.numbers.answers.set(&full, service.key(), now);
                    self.done.push(Done::Answer { service, full, before, index, row, what, notes });
                }
            }
            Some(Done::Deleted { index, row, what }) => {
                if state.put_number_back(index).is_some() {
                    (self.at, self.row) = (index, row);
                } else {
                    state.status = format!("This can't be put back, because the contact changed since: {what}.");
                }
            }
            None => {}
        }
    }

    pub fn show(mut self: Box<Self>, ui: &mut egui::Ui, state: &mut AppState) -> Dialog {
        let order = Self::order(state);
        let all = entries(state, Service::WhatsApp);
        let total = all.len();
        let tally = |service: Service, yes: Option<bool>| all.iter().filter(|e| state.numbers.on(service, &e.shown).is_some_and(|a| yes.is_none_or(|yes| a == yes))).count();
        let figures: Vec<(Service, usize, usize, usize)> = Service::ALL.into_iter().map(|each| (each, tally(each, None), tally(each, Some(true)), tally(each, Some(false)))).collect();
        let closed_off = all.iter().filter(|e| !e.openable).count();
        let holders: HashMap<String, Vec<usize>> = all.iter().filter_map(|e| state.numbers.read(&e.shown).ok().map(|r| (r.full, e.holders.iter().map(|h| h.0).collect()))).collect();
        let (mut back, mut close, mut leave_finished, mut delete_contact, mut edit_contact, mut relabel) = (false, false, false, false, false, None);
        let (mut open, mut answer, mut take_back, mut delete, mut put_back, mut undo, mut previous, mut next) = (None, None, None, None, false, false, false, false);
        let was_unfocused = !ui.ctx().text_edit_focused() && !egui::Popup::is_any_open(ui.ctx()) && ui.is_enabled();
        let undo_key = egui::KeyboardShortcut::new(Modifiers::COMMAND, Key::Z);
        let closed = pane(ui, "check", |ui| {
            // Low: beside WhatsApp, every line that isn't needed gives way. Narrow: the type, then the date.
            let (low, narrow) = (ui.available_height() < 460.0, ui.available_width() < 700.0);
            let unopened = format!("{closed_off} can't be opened");
            ui.horizontal(|ui| {
                let (label, hover) = match self.from {
                    From::Toolbox => ("‹ Toolbox", "Back to the Toolbox"),
                    From::Types => ("‹ Number Types", "Back to Number Types"),
                };
                back = ui.add(Button::new(label)).on_hover_text(hover).clicked();
                if low {
                    ui.label(RichText::new("Check Numbers").size(15.0).variation("wght", 600.0).strong());
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if low {
                        let words = figures.iter().map(|(each, done, ..)| format!("{} {done}", each.name())).collect::<Vec<_>>().join(", ");
                        ui.label(RichText::new(format!("{words} of {total}")).small().weak()).on_hover_text(&unopened);
                    } else if total > 0 {
                        // In a column of its own, beside the title too, which keeps its place under the way back.
                        let corner = ui.available_rect_before_wrap();
                        let column = egui::Rect::from_min_size(egui::pos2(corner.right() - 250.0, corner.top() - 12.0), egui::vec2(250.0, 60.0));
                        let mut side = ui.new_child(egui::UiBuilder::new().max_rect(column).layout(Layout::top_down(Align::Max)));
                        side.allocate_ui_with_layout(egui::vec2(250.0, 52.0), Layout::top_down(Align::Max), |ui| {
                            ui.set_width(250.0);
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.spacing_mut().interact_size.y = 16.0;
                            for (each, done, ..) in &figures {
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.set_height(16.0);
                                    let (track, _) = ui.allocate_exact_size(egui::vec2(110.0, 5.0), Sense::hover());
                                    ui.label(RichText::new(format!("{} {done} of {total}", each.name())).small());
                                    let part = egui::Rect::from_min_size(track.min, egui::vec2(track.width() * *done as f32 / total as f32, track.height()));
                                    ui.painter().rect_filled(track, 2.5, ui.visuals().widgets.inactive.weak_bg_fill);
                                    ui.painter().rect_filled(part, 2.5, ui.visuals().selection.bg_fill);
                                });
                            }
                            if closed_off > 0 {
                                ui.label(RichText::new(&unopened).small().weak()).on_hover_text("Not valid, or without a country code");
                            }
                        });
                    }
                });
            });
            if !low {
                ui.add_space(4.0);
                ui.label(RichText::new("Check Numbers").size(17.0).variation("wght", 600.0).strong());
            }
            if total == 0 && state.number_to_put_back(self.at).is_none() {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| ui.label(RichText::new("No phone numbers in this address book").weak()));
                // The last contact may just have been deleted: the way back stays.
                footer(ui, |ui| {
                    close = button(ui, "Close").on_hover_text("Close Check Numbers (Esc)").clicked();
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        if !self.done.is_empty() {
                            undo = button(ui, "Undo").on_hover_text("Take back the last thing done here").clicked();
                        }
                    });
                });
                if was_unfocused && !self.done.is_empty() {
                    undo |= ui.input_mut(|input| input.consume_shortcut(&undo_key));
                }
                return;
            }
            if low {
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.add(Label::new(RichText::new("No is no proof that a number is dead, least of all in the USA; Yes doesn't show whose it is.").small().weak()).truncate());
                    ui.add(Label::new(RichText::new(TELEGRAM_NO).small().weak()).truncate());
                });
            } else {
                for line in ["You open a number in WhatsApp or Telegram and record what it shows. The app itself asks neither of them anything.", "No is no proof that a number is dead, least of all in the USA, where many people don't use WhatsApp.", "Yes shows that the number is in use, not whose it is.", TELEGRAM_NO] {
                    ui.label(RichText::new(line).weak());
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| country_row(ui, state, "Numbers without a country code are from"));
            }
            ui.separator();
            let left = order.iter().any(|&i| Self::next_row(state, i, None).is_some());
            // Finished: the figures alone. Previous, or Undo, goes back to a contact.
            if !left && self.finished && total > 0 {
                ui.add_space((ui.available_height() - FOOTER) * 0.3);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("Nothing left to check").size(17.0).variation("wght", 600.0).strong());
                    ui.add_space(4.0);
                    for &service in state.numbers.seek.services() {
                        if let Some((_, _, yes, no)) = figures.iter().find(|f| f.0 == service) {
                            ui.label(RichText::new(format!("{yes} on {}, {no} not{}", service.name(), if service == Service::Telegram { " found" } else { "" })).weak());
                        }
                    }
                    ui.label(RichText::new(format!("{closed_off} can't be opened")).weak());
                });
                footer(ui, |ui| {
                    ui.add_enabled(false, Button::new("Next Unchecked ›").min_size(crate::toolbox::BUTTON));
                    leave_finished = button(ui, "‹ Previous").on_hover_text("Back to the last contact (←)").clicked();
                    close = button(ui, "Close").on_hover_text("Close Check Numbers (Esc)").clicked();
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        undo = ui.add_enabled(!self.done.is_empty(), Button::new("Undo").min_size(crate::toolbox::BUTTON)).on_hover_text("Take back the last thing done here").clicked();
                        let before = state.numbers.seek;
                        seek_list(ui, &mut state.numbers.seek);
                        leave_finished |= state.numbers.seek != before;
                    });
                });
                if was_unfocused {
                    ui.input_mut(|input| {
                        undo |= input.consume_shortcut(&undo_key) && !self.done.is_empty();
                        leave_finished |= input.consume_key(Modifiers::NONE, Key::ArrowLeft);
                    });
                }
                return;
            }
            let Some(c) = state.books.get(state.current).and_then(|b| b.contacts.get(self.at)).cloned() else {
                footer(ui, |ui| close = button(ui, "Close").on_hover_text("Close Check Numbers (Esc)").clicked());
                return;
            };
            self.row = self.row.min(c.phones.len().saturating_sub(1));
            let here = |service: Service| c.phones.iter().filter(|p| state.numbers.answer(service, &p.value).is_some()).count();
            let mine = format!("{}: WhatsApp {}, Telegram {}", count(c.phones.len(), "number"), here(Service::WhatsApp), here(Service::Telegram));
            // In a low window the words give way to the buttons: the hover text of the progress has them.
            let mine_short = count(c.phones.len(), "number");
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let remove = ui.add(crate::ui::danger_button(ui, if low { "Delete" } else { "Delete Contact" }));
                    remove.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), "Delete Contact"));
                    delete_contact = remove.on_hover_text("Delete this contact with all its numbers, after asking; Undo brings it back").clicked();
                    let edit = ui.add(Button::new("Edit"));
                    edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), "Edit Contact"));
                    edit_contact = edit.on_hover_text("Open this contact in the editor, then come back here").clicked();
                    if low {
                        country_row_low(ui, state);
                    }
                    ui.label(RichText::new(if low { mine_short } else { mine }).small().weak());
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        let name = Label::new(RichText::new(shown_name(&c)).size(16.0).strong()).truncate();
                        if low {
                            ui.add(name);
                            return;
                        }
                        crate::editor::circle(ui, &state.pictures, &c, 40.0, "The contact's picture");
                        let work: Vec<&str> = [c.title.as_str(), c.company.as_str()].into_iter().filter(|t| !t.is_empty()).collect();
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.add(name);
                            if !work.is_empty() {
                                ui.add(Label::new(RichText::new(work.join(", ")).weak()).truncate());
                            }
                        });
                    });
                });
            });
            let deleted = state.number_to_put_back(self.at).map(|n| n.value.clone());
            let keys = !low;
            let under = FOOTER + 8.0 + if self.gone_last && !left { 24.0 } else { 0.0 } + if deleted.is_some() { 32.0 } else { 0.0 } + if keys { 24.0 } else { 0.0 };
            let room = (ui.available_height() - under).max(64.0);
            list(ui, (c.phones.len() as f32 * CHECK_ROW).min(room).max(1.0), |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (row, phone) in c.phones.iter().enumerate() {
                    let number = phone.value.as_str();
                    let read = state.numbers.read(number);
                    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), CHECK_ROW), Sense::click());
                    if response.clicked() {
                        self.row = row;
                    }
                    if row == self.row {
                        ui.painter().rect_filled(rect, 6.0, ui.visuals().selection.bg_fill.gamma_multiply(0.18));
                        ui.painter().rect_filled(egui::Rect::from_min_size(rect.min + egui::vec2(0.0, 6.0), egui::vec2(3.0, CHECK_ROW - 12.0)), 1.5, ui.visuals().selection.bg_fill);
                    } else if row % 2 == 1 {
                        ui.painter().rect_filled(rect, 6.0, ui.visuals().faint_bg_color);
                    }
                    let inside = egui::UiBuilder::new().id_salt(("check row", row)).max_rect(rect.shrink2(egui::vec2(10.0, 0.0))).layout(Layout::right_to_left(Align::Center));
                    ui.scope_builder(inside, |ui| {
                        // On the number's first line.
                        let minus = ui
                            .allocate_ui_with_layout(egui::vec2(32.0, CHECK_ROW), Layout::top_down(Align::Max), |ui| {
                                ui.set_width(32.0);
                                ui.spacing_mut().interact_size.y = 22.0;
                                ui.add_space(4.0);
                                crate::ui::minus_button(ui, true, crate::theme::of(ui).danger)
                            })
                            .inner;
                        minus.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Delete {number}")));
                        if minus.on_hover_text("Delete this number from the contact; Put Back restores it. Not on WhatsApp is no proof that it is dead").clicked() {
                            delete = Some(row);
                        }
                        match &read {
                            Ok(_) => {
                                // One line for each service: open it, Yes, No, and the day.
                                let width = if narrow { 236.0 } else { 320.0 };
                                ui.allocate_ui_with_layout(egui::vec2(width, CHECK_ROW), Layout::top_down(Align::Min), |ui| {
                                    ui.set_width(width);
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.spacing_mut().interact_size.y = 24.0;
                                    ui.add_space(4.0);
                                    // Both lines' buttons stand under each other, whatever the font.
                                    let words = ui.fonts_mut(|fonts| fonts.layout_no_wrap("Open in WhatsApp".into(), egui::TextStyle::Button.resolve(ui.style()), egui::Color32::WHITE).size().x);
                                    let open_width = (words + 2.0 * ui.spacing().button_padding.x).max(130.0);
                                    for service in Service::ALL {
                                        let recorded = state.numbers.answer(service, number).cloned();
                                        let shift = if service == Service::Telegram { "⇧" } else { "" };
                                        let (called, whose) = if service == Service::Telegram { (format!("{number} on Telegram"), "Telegram") } else { (number.to_string(), "WhatsApp") };
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 4.0;
                                            ui.spacing_mut().interact_size.y = 22.0;
                                            ui.spacing_mut().button_padding.y = 1.0;
                                            let press = ui.add(Button::new(format!("Open in {whose}")).min_size(egui::vec2(open_width, 22.0)));
                                            press.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Open {number} in {whose}")));
                                            if press.on_hover_text(format!("Open {number} in {whose} ({shift}O)")).clicked() {
                                                self.row = row;
                                                open = Some((service, row));
                                            }
                                            for (yes, label) in [(true, "Yes"), (false, "No")] {
                                                let on = recorded.as_ref().is_some_and(|a| a.yes == yes);
                                                let mut press = Button::new(if on { RichText::new(label).color(egui::Color32::WHITE) } else { RichText::new(label) }).min_size(egui::vec2(42.0, 22.0));
                                                if on {
                                                    press = press.fill(ui.visuals().selection.bg_fill);
                                                }
                                                let hover = match (service, yes) {
                                                    (_, true) => format!("{whose} has this number ({shift}Y): in use, not whose"),
                                                    (Service::WhatsApp, false) => format!("WhatsApp doesn't have this number ({shift}N): no proof that it is dead"),
                                                    (Service::Telegram, false) => format!("Telegram doesn't find this number ({shift}N): the person may only be hiding from being found by number"),
                                                };
                                                let press = ui.add(press);
                                                press.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, format!("{label}, {called}")));
                                                if press.on_hover_text(if on { format!("Press again to take it back ({shift}C)") } else { hover }).clicked() {
                                                    self.row = row;
                                                    if on {
                                                        take_back = Some((service, row));
                                                    } else {
                                                        answer = Some((service, row, yes, false));
                                                    }
                                                }
                                            }
                                            if !narrow {
                                                if let Some(a) = &recorded {
                                                    ui.label(RichText::new(&a.date).small().weak()).on_hover_text(format!("Recorded {}", a.date));
                                                }
                                            }
                                        });
                                    }
                                });
                            }
                            Err(reason) => {
                                let words = match reason {
                                    Reason::NoCountry => "No country code: choose a country above to open it".to_string(),
                                    other => format!("{}: it can't be opened", reason_words(*other)),
                                };
                                // Where the buttons would stand.
                                let place = ui.available_rect_before_wrap();
                                let width = (if narrow { 236.0_f32 } else { 320.0 }).min(place.width());
                                ui.allocate_ui_with_layout(egui::vec2(width, 24.0), Layout::left_to_right(Align::Center), |ui| {
                                    ui.set_width(width);
                                    ui.add(Label::new(RichText::new(words).small().weak()).truncate());
                                });
                            }
                        }
                        if !narrow && read.is_ok() {
                            if let Some(word) = state.numbers.word_beside(number, &phone.kind) {
                                ui.allocate_ui_with_layout(egui::vec2(96.0, 20.0), Layout::left_to_right(Align::Center), |ui| {
                                    ui.set_width(96.0);
                                    ui.add(Label::new(RichText::new(word).small().weak()).truncate());
                                });
                            }
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            let word = if phone.kind.is_empty() { "other" } else { &phone.kind };
                            let label = ui.add_sized([88.0, 24.0], Button::new(word).right_text("   ").truncate());
                            // The arrow every menu of the app has.
                            let (tip, ink) = (egui::pos2(label.rect.right() - 12.0, label.rect.center().y + 2.5), ui.visuals().text_color());
                            ui.painter().add(egui::Shape::convex_polygon(vec![tip + egui::vec2(-4.0, -5.0), tip + egui::vec2(4.0, -5.0), tip], ink, egui::Stroke::NONE));
                            label.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, ui.is_enabled(), format!("Label of {number}: {word}")));
                            let label = label.on_hover_text(format!("{word}: choose another label, or type one of your own"));
                            if label.clicked() {
                                self.row = row;
                                let usual = crate::editor::kinds("Phone").contains(&word);
                                self.own = if usual { String::new() } else { word.to_string() };
                            }
                            // The usual labels, then those of your own this address book has, then a field for a new one.
                            egui::Popup::menu(&label).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                                ui.spacing_mut().button_padding.x = 8.0;
                                let usual = crate::editor::kinds("Phone");
                                let used: std::collections::BTreeSet<&str> = state.books.get(state.current).into_iter().flat_map(|b| &b.contacts).flat_map(|c| &c.phones).map(|p| p.kind.as_str()).filter(|k| !k.trim().is_empty() && !usual.contains(k)).collect();
                                let most = (ui.ctx().content_rect().height() - 140.0).clamp(80.0, 320.0);
                                egui::ScrollArea::vertical().max_height(most).min_scrolled_height(80.0).show(ui, |ui| for usual in usual.iter().copied().chain(used) {
                                    if ui.add(Button::new(usual).selected(usual == phone.kind)).clicked() {
                                        relabel = Some((row, usual.to_string()));
                                        ui.close();
                                    }
                                });
                                ui.separator();
                                ui.horizontal(|ui| {
                                    // Menus draw plain words: the field and its button are drawn as in the window.
                                    crate::ui::outline_fields(ui);
                                    let (palette, dark) = (crate::theme::of(ui), ui.visuals().dark_mode);
                                    let widgets = &mut ui.visuals_mut().widgets;
                                    // GNOME's dark menus have the buttons' own colour: there the fill is a step lighter.
                                    widgets.inactive.weak_bg_fill = if cfg!(target_os = "linux") && dark { egui::Color32::from_rgb(0x42, 0x42, 0x47) } else { palette.capsule };
                                    widgets.hovered.weak_bg_fill = palette.capsule_on;
                                    widgets.active.weak_bg_fill = palette.capsule_on;
                                    let field = ui.add(egui::TextEdit::singleline(&mut self.own).hint_text("Your own label").desired_width(170.0).align(egui::Align2::LEFT_CENTER));
                                    field.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Label of your own"));
                                    let entered = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                                    field.on_hover_text("Any words. vCard, jCard, xCard, Google CSV and Excel files keep them; Outlook CSV and LDIF have no place for them");
                                    let typed = self.own.trim();
                                    let keep = ui.add_enabled(!typed.is_empty(), Button::new("Use").frame(true)).on_hover_text("Give the number this label (Return)").on_disabled_hover_text("Type a label first");
                                    keep.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, !typed.is_empty(), "Use Label"));
                                    if (keep.clicked() || entered) && !typed.is_empty() {
                                        relabel = Some((row, typed.to_string()));
                                        ui.close();
                                    }
                                });
                            });
                            ui.vertical(|ui| {
                                let mut notes = Vec::new();
                                if let Ok(r) = &read {
                                    if !number.trim_start().starts_with('+') {
                                        notes.push(format!("opens {}", spaced_number(&r.full)));
                                    }
                                    let others: Vec<String> = holders.get(&r.full).into_iter().flatten().filter(|&&i| i != self.at).filter_map(|&i| state.books[state.current].contacts.get(i)).map(shown_name).collect();
                                    if !others.is_empty() {
                                        notes.push(format!("also in {}", others.join(", ")));
                                    }
                                }
                                ui.spacing_mut().item_spacing.y = 0.0;
                                ui.add_space((CHECK_ROW - 18.0 - 14.0 * notes.len() as f32) / 2.0 + if notes.is_empty() { 2.0 } else { 0.0 });
                                ui.add(Label::new(number).truncate()).on_hover_text(state.numbers.hover(number));
                                // One line each, so neither is cut short by the other.
                                for note in notes {
                                    ui.add(Label::new(RichText::new(note).small().weak()).truncate());
                                }
                            });
                        });
                    });
                    ui.advance_cursor_after_rect(rect);
                }
            });
            if self.gone_last && !left {
                ui.label(RichText::new("Nothing left to check").variation("wght", 600.0));
            }
            if let Some(number) = deleted {
                let y = ui.cursor().top() - 3.0;
                ui.painter().hline(ui.max_rect().x_range(), y, egui::Stroke::new(1.0, crate::theme::of(ui).separator));
                ui.horizontal(|ui| {
                    ui.add(Label::new(RichText::new(format!("Deleted {number}")).weak()).truncate());
                    put_back = ui.add(Button::new("Put Back")).on_hover_text("Bring the deleted number back, where it was").clicked();
                });
            }
            if keys {
                // Always just above the footer; the keys darker than their words.
                ui.add_space((ui.available_height() - FOOTER - 26.0).max(0.0));
                let undo_key = ui.ctx().format_shortcut(&undo_key);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    for (key, word) in [("↑ ↓", "number"), ("O", "open"), ("Y", "yes"), ("N", "no"), ("C", "take back"), ("⇧ with O Y N C", "Telegram"), ("←", "previous"), ("→", "next unchecked"), (undo_key.as_str(), "undo")] {
                        ui.label(RichText::new(key).small().variation("wght", 600.0));
                        ui.label(RichText::new(word).small().weak());
                        ui.add_space(7.0);
                    }
                });
            }
            let here = order.iter().position(|&i| i == self.at);
            let can_next = self.next_contact(state, &order).is_some();
            let can_previous = here.map_or(!order.is_empty(), |p| p > 0);
            footer(ui, |ui| {
                next = ui.add_enabled(can_next, Button::new("Next Unchecked ›").min_size(crate::toolbox::BUTTON)).on_hover_text("The next contact with a number not checked (→)").clicked();
                previous = ui.add_enabled(can_previous, Button::new("‹ Previous").min_size(crate::toolbox::BUTTON)).on_hover_text("The contact before (←)").clicked();
                close = button(ui, "Close").on_hover_text("Close Check Numbers (Esc)").clicked();
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let last = self.done.last().map(|d| match d {
                        Done::Noted { .. } => "the answers added to the notes".to_string(),
                        Done::Answer { what, .. } | Done::Deleted { what, .. } | Done::Contact { what, .. } | Done::Edited { what, .. } => what.clone(),
                    });
                    let hover = last.map_or("Nothing to take back".to_string(), |what| format!("Take back the last thing done here ({}): {what}", ui.ctx().format_shortcut(&undo_key)));
                    undo = ui.add_enabled(!self.done.is_empty(), Button::new("Undo").min_size(crate::toolbox::BUTTON)).on_hover_text(&hover).on_disabled_hover_text(hover).clicked();
                    seek_list(ui, &mut state.numbers.seek);
                });
            });
            // A press with the mouse leaves no keyboard focus behind: Return is for opening, and on a focused Yes
            // it would take the answer back.
            if ui.input(|input| input.pointer.any_released()) && !ui.ctx().text_edit_focused() {
                if let Some(id) = ui.ctx().memory(|m| m.focused()) {
                    ui.ctx().memory_mut(|m| m.surrender_focus(id));
                }
            }
            // The keys work while no list or question is open.
            if was_unfocused {
                let rows = c.phones.len();
                ui.input_mut(|input| {
                    undo |= input.consume_shortcut(&undo_key) && !self.done.is_empty();
                    let modifiers = input.modifiers;
                    let mut key_with = |with: Modifiers, k: Key| input.consume_key(with, k);
                    if rows > 0 {
                        if key_with(Modifiers::NONE, Key::ArrowDown) {
                            self.row = (self.row + 1).min(rows - 1);
                        }
                        if key_with(Modifiers::NONE, Key::ArrowUp) {
                            self.row = self.row.saturating_sub(1);
                        }
                        for (service, with) in [(Service::Telegram, Modifiers::SHIFT), (Service::WhatsApp, Modifiers::NONE)] {
                            // Exactly: with Shift it is Telegram, without it WhatsApp, and never both.
                            let shift = with == Modifiers::SHIFT;
                            if modifiers.shift != shift || modifiers.command || modifiers.alt || modifiers.ctrl {
                                continue;
                            }
                            if key_with(with, Key::O) {
                                open = Some((service, self.row));
                            }
                            if key_with(with, Key::Y) {
                                answer = Some((service, self.row, true, true));
                            }
                            if key_with(with, Key::N) {
                                answer = Some((service, self.row, false, true));
                            }
                            if key_with(with, Key::C) {
                                take_back = Some((service, self.row));
                            }
                        }
                    }
                    next |= key_with(Modifiers::NONE, Key::ArrowRight) && can_next;
                    previous |= key_with(Modifiers::NONE, Key::ArrowLeft) && can_previous;
                });
                // Return opens, unless a button has the keyboard and takes it as its own press.
                if rows > 0 && ui.ctx().memory(|m| m.focused().is_none()) && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Enter)) {
                    open = Some((Service::WhatsApp, self.row));
                }
            }
        });
        let number_at = |state: &AppState, at: usize, row: usize| state.books.get(state.current).and_then(|b| b.contacts.get(at)).and_then(|c| c.phones.get(row)).map(|p| p.value.clone());
        if let Some((service, row)) = open {
            if let Some(read) = number_at(state, self.at, row).and_then(|n| state.numbers.read(&n).ok()) {
                // The number and no text: the browser hands it on. The app reads nothing back.
                ui.ctx().open_url(egui::OpenUrl::new_tab(service.link(&read.full)));
            }
        }
        if let Some((service, row, yes, by_key)) = answer {
            let now = number_at(state, self.at, row).and_then(|n| state.numbers.on(service, &n));
            // A chosen answer's own key just leaves it, and goes on.
            if now == Some(yes) || self.record(state, service, row, Some(yes)) {
                // Still something to check about this very number: it stays.
                let more = number_at(state, self.at, row).is_some_and(|n| Self::is_open(state, &n));
                match Self::next_row(state, self.at, Some(row)) {
                    _ if more => {}
                    Some(next_row) if by_key || now.is_none() => self.row = next_row,
                    // Changing an old answer, with all checked before, stays where it is.
                    None if self.next_contact(state, &order).is_none() => self.finished = now.is_none(),
                    None if by_key => next = true,
                    _ => {}
                }
            }
        }
        if let Some((service, row)) = take_back {
            if number_at(state, self.at, row).is_some_and(|n| state.numbers.answer(service, &n).is_some()) {
                self.record(state, service, row, None);
            }
        }
        if let Some(row) = delete {
            let what = number_at(state, self.at, row).unwrap_or_default();
            if state.delete_number(self.at, row) {
                self.done.push(Done::Deleted { index: self.at, row, what: format!("{what}, deleted") });
                // The last unchecked number may be gone with it; its Put Back stays in sight until the next look.
                self.finished = false;
                self.gone_last = !order.iter().any(|&i| Self::next_row(state, i, None).is_some());
            }
        }
        if put_back {
            if let Some(row) = state.put_number_back(self.at) {
                self.row = row;
                // The same step for Undo: it is off its list.
                if let Some(at) = self.done.iter().rposition(|d| matches!(d, Done::Deleted { index, .. } if *index == self.at)).filter(|&at| !self.done[at..].iter().any(|d| matches!(d, Done::Contact { .. } | Done::Edited { .. }))) {
                    self.done.remove(at);
                }
            }
        }
        if leave_finished || undo {
            self.finished = false;
        }
        if let Some((row, kind)) = relabel {
            self.relabel(state, row, &kind);
        }
        if edit_contact {
            if let Some(contact) = state.books.get(state.current).and_then(|b| b.contacts.get(self.at)).cloned() {
                let at = self.at;
                return Dialog::Editor(crate::editor::Editor::new(Some(at), contact).returning_to(Dialog::Check(self)));
            }
        }
        if delete_contact {
            let here = order.iter().position(|&i| i == self.at);
            let beside = here.and_then(|p| order.get(p + 1).or_else(|| p.checked_sub(1).and_then(|p| order.get(p)))).copied();
            self.then = self.next_contact(state, &order).or(beside);
            return Dialog::ConfirmDelete(self.at, Some(Box::new(Dialog::Check(self))));
        }
        if undo {
            self.undo(state);
        } else if next {
            if let Some(at) = self.next_contact(state, &order) {
                self.at = at;
                self.row = Self::next_row(state, at, None).unwrap_or(0);
            }
        } else if previous {
            let here = order.iter().position(|&i| i == self.at).unwrap_or(order.len());
            if let Some(&at) = here.checked_sub(1).and_then(|p| order.get(p)) {
                self.at = at;
                self.row = 0;
            }
        }
        if let Some(book) = state.books.get(state.current) {
            state.numbers.check_at = Some((book.id, self.at));
        }
        if back {
            return match self.from {
                From::Toolbox => Dialog::Toolbox,
                From::Types => TypesView::open(state),
            };
        }
        if close || closed { Dialog::None } else { Dialog::Check(self) }
    }
}

/// A full number in groups: "+506 8300 0132".
/// Puts a number's answers into one contact's note, or takes them out.
fn set_marks(state: &mut AppState, index: usize, full: &str, marks: [Option<bool>; 2], date: Option<&str>) -> Option<NoteChange> {
    let book = state.books.get_mut(state.current)?;
    let c = book.contacts.get_mut(index)?;
    let after = hco_core::answers::with_answers(&c.note, &spaced_number(full), marks, date);
    if after == c.note {
        return None;
    }
    let before = std::mem::replace(&mut c.note, after.clone());
    book.changed = true;
    Some(NoteChange { index, full: full.to_string(), before, after })
}

/// Notes go back to how they were, the last change first; in one changed since, only the number's answers do.
fn undo_notes(state: &mut AppState, notes: Vec<NoteChange>) {
    for change in notes.into_iter().rev() {
        let Some(book) = state.books.get_mut(state.current) else { return };
        let Some(c) = book.contacts.get_mut(change.index) else { continue };
        let shown = spaced_number(&change.full);
        c.note = if c.note == change.after { change.before } else { hco_core::answers::with_answers(&c.note, &shown, hco_core::answers::marks_in(&change.before, &shown), None) };
        book.changed = true;
    }
}

/// Brings a number's answers up to date in the note of every contact that has the number.
fn note_answers(state: &mut AppState, full: &str) -> Vec<NoteChange> {
    let recorded: Vec<Option<Answer>> = Service::ALL.into_iter().map(|service| state.numbers.answers.get(full, service.key()).cloned()).collect();
    let marks = [recorded[0].as_ref().map(|a| a.yes), recorded[1].as_ref().map(|a| a.yes)];
    let date = recorded.iter().flatten().map(|a| a.date.clone()).max().filter(|date| date.len() == 10);
    let Some(book) = state.books.get(state.current) else { return Vec::new() };
    let holders: Vec<usize> = (0..book.contacts.len()).filter(|&at| book.contacts[at].phones.iter().any(|p| state.numbers.read(&p.value).is_ok_and(|r| r.full == full))).collect();
    holders.into_iter().filter_map(|index| set_marks(state, index, full, marks, date.as_deref())).collect()
}

/// A number left this contact: its answers leave the note, unless the contact has the number twice.
pub(crate) fn number_left(state: &mut AppState, index: usize, number: &str) {
    let Ok(read) = state.numbers.read(number) else { return };
    let still = state.books.get(state.current).and_then(|b| b.contacts.get(index)).is_some_and(|c| c.phones.iter().any(|p| state.numbers.read(&p.value).is_ok_and(|r| r.full == read.full)));
    if !still {
        set_marks(state, index, &read.full, [None; 2], None);
    }
}

/// A number came back: the answers recorded about it are brought up to date in the notes.
pub(crate) fn number_back(state: &mut AppState, number: &str) {
    let Ok(read) = state.numbers.read(number) else { return };
    if Service::ALL.iter().any(|service| state.numbers.answers.get(&read.full, service.key()).is_some()) {
        note_answers(state, &read.full);
    }
}

fn spaced_number(full: &str) -> String {
    let code = hco_core::countries::code_of(full).unwrap_or_default();
    let rest = full.strip_prefix(&code).unwrap_or(full);
    let groups: Vec<String> = if rest.len() == 10 {
        vec![rest[..3].to_string(), rest[3..6].to_string(), rest[6..].to_string()]
    } else if rest.len() == 8 { rest.as_bytes().chunks(4).map(|c| String::from_utf8_lossy(c).into_owned()).collect() } else {
        let first = rest.len() % 3;
        let mut groups: Vec<String> = rest.as_bytes()[first..].chunks(3).map(|c| String::from_utf8_lossy(c).into_owned()).collect();
        if first > 0 {
            groups.insert(0, rest[..first].to_string());
        }
        groups
    };
    format!("{code} {}", groups.join(" "))
}

/// The country, short, on the contact's line of a low window (laid out right to left).
fn country_row_low(ui: &mut egui::Ui, state: &mut AppState) {
    // As wide as what is in it, so the list ends at the edge.
    let words = ui.fonts_mut(|fonts| fonts.layout_no_wrap("No code:".into(), egui::TextStyle::Body.resolve(ui.style()), egui::Color32::WHITE).size().x);
    let width = words + ui.spacing().item_spacing.x + 170.0;
    ui.allocate_ui_with_layout(egui::vec2(width, 26.0), Layout::left_to_right(Align::Center), |ui| {
        ui.set_width(width);
        country_row(ui, state, "No code:");
    });
}

/// The height of a number's row in Check Numbers.
const CHECK_ROW: f32 = 58.0;

/// What Next Unchecked looks for.
fn seek_list(ui: &mut egui::Ui, seek: &mut Seek) {
    ui.add_space(8.0);
    ui.label(RichText::new("Next:").small().weak());
    let combo = egui::ComboBox::from_id_salt("seek").selected_text(seek.label()).width(84.0).show_ui(ui, |ui| {
        for each in Seek::ALL {
            ui.selectable_value(seek, each, each.label());
        }
    });
    combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, format!("Next: {}", seek.label())));
    combo.response.on_hover_text("What Next Unchecked looks for: numbers not checked in WhatsApp, in Telegram, or in either");
}

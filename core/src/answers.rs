//! What the user recorded about a number in a messaging service, kept by the app and keyed by the
//! full number ("+50683000101"), never by contact. A line about each also goes into the contact's note.

use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

pub const WHATSAPP: &str = "whatsapp";
pub const TELEGRAM: &str = "telegram";

/// A messaging service numbers are checked in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Service {
    #[default]
    WhatsApp,
    Telegram,
}

impl Service {
    pub const ALL: [Service; 2] = [Service::WhatsApp, Service::Telegram];

    /// As the answers' file has it.
    pub fn key(self) -> &'static str {
        match self {
            Service::WhatsApp => WHATSAPP,
            Service::Telegram => TELEGRAM,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Service::WhatsApp => "WhatsApp",
            Service::Telegram => "Telegram",
        }
    }

    /// An answer in words. In Telegram people can hide from being found by number, so a No says no more than that.
    pub fn words(self, yes: bool) -> &'static str {
        match (self, yes) {
            (Service::WhatsApp, true) => "on WhatsApp",
            (Service::WhatsApp, false) => "not on WhatsApp",
            (Service::Telegram, true) => "on Telegram",
            (Service::Telegram, false) => "not found on Telegram",
        }
    }

    /// The link that opens a number ("+50683000101") in it, without any text.
    pub fn link(self, full: &str) -> String {
        let digits = full.trim_start_matches('+');
        match self {
            Service::WhatsApp => format!("https://wa.me/{digits}"),
            Service::Telegram => format!("https://t.me/+{digits}"),
        }
    }
}

/// One answer: whether the service has the number, and the day it was recorded ("2026-11-30").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub yes: bool,
    pub date: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answers {
    /// By full number, then by service.
    numbers: BTreeMap<String, BTreeMap<String, Answer>>,
}

impl Answers {
    pub fn get(&self, full: &str, service: &str) -> Option<&Answer> {
        self.numbers.get(full)?.get(service)
    }

    /// Records an answer, or takes it back with `None`; returns what was there.
    pub fn set(&mut self, full: &str, service: &str, answer: Option<Answer>) -> Option<Answer> {
        match answer {
            Some(answer) => self.numbers.entry(full.to_string()).or_default().insert(service.to_string(), answer),
            None => {
                let services = self.numbers.get_mut(full)?;
                let before = services.remove(service);
                if services.is_empty() {
                    self.numbers.remove(full);
                }
                before
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.numbers.is_empty()
    }

    pub fn to_json(&self) -> String {
        let numbers: Map<String, Value> = self
            .numbers
            .iter()
            .map(|(full, services)| (full.clone(), Value::Object(services.iter().map(|(service, a)| (service.clone(), json!({ "answer": if a.yes { "yes" } else { "no" }, "date": a.date }))).collect())))
            .collect();
        serde_json::to_string_pretty(&json!({ "version": 1, "numbers": numbers })).unwrap_or_default()
    }

    /// Reads what `to_json` wrote. `None` when anything in it is not understood: the file is then set
    /// aside by the app, never written over.
    pub fn from_json(text: &str) -> Option<Answers> {
        let value: Value = serde_json::from_str(text).ok()?;
        if value.get("version")?.as_u64()? != 1 {
            return None;
        }
        let mut answers = Answers::default();
        for (full, services) in value.get("numbers")?.as_object()? {
            for (service, entry) in services.as_object()? {
                let yes = match entry.get("answer")?.as_str()? {
                    "yes" => true,
                    "no" => false,
                    _ => return None,
                };
                answers.set(full, service, Some(Answer { yes, date: entry.get("date")?.as_str()?.to_string() }));
            }
        }
        Some(answers)
    }
}

/// The day, in UTC, of a moment in seconds since 1970 (Howard Hinnant's civil-from-days).
pub fn day(seconds: u64) -> String {
    let z = (seconds / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{month:02}-{:02}", yoe + era * 400 + i64::from(month <= 2), doy - (153 * mp + 2) / 5 + 1)
}

/// What one number's answers are in a note, by service.
type Marks = [Option<bool>; 2];

/// The part of a note the app writes: the day, and each number as written there with its answers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Block {
    /// "2026-11-30".
    date: String,
    numbers: Vec<(String, Marks)>,
}

const HEADER: &str = "Checked on ";

fn mark(yes: bool) -> &'static str {
    if yes { "yes" } else { "no" }
}

fn digits_of(shown: &str) -> String {
    shown.chars().filter(|c| *c != ' ').collect()
}

impl Block {
    fn lines(&self) -> Vec<String> {
        let parts: Vec<&str> = self.date.split('-').collect();
        let mut lines = vec![format!("{HEADER}{}/{}/{}", parts[2], parts[1], parts[0])];
        for (at, service) in Service::ALL.into_iter().enumerate() {
            let items: Vec<String> = self.numbers.iter().filter_map(|(shown, marks)| Some(format!("{shown}: {}", mark(marks[at]?)))).collect();
            if !items.is_empty() {
                lines.push(format!("{}: {}", service.name(), items.join(", ")));
            }
        }
        lines
    }

    /// The block that begins at the first of these lines, and how many it has. Anything not exactly as the app
    /// writes it is the user's own text.
    fn read(lines: &[&str]) -> Option<(Block, usize)> {
        let day = lines.first()?.trim_end_matches('\r').strip_prefix(HEADER)?;
        let parts: Vec<&str> = day.split('/').collect();
        let number = |text: &str, length: usize| text.len() == length && text.chars().all(|c| c.is_ascii_digit());
        if parts.len() != 3 || !number(parts[0], 2) || !number(parts[1], 2) || !number(parts[2], 4) {
            return None;
        }
        let mut block = Block { date: format!("{}-{}-{}", parts[2], parts[1], parts[0]), numbers: Vec::new() };
        let mut length = 1;
        for (at, service) in Service::ALL.into_iter().enumerate() {
            let Some(items) = lines.get(length).and_then(|line| line.trim_end_matches('\r').strip_prefix(service.name())?.strip_prefix(": ")) else { continue };
            let items: Option<Vec<(&str, bool)>> = items
                .split(", ")
                .map(|item| {
                    let (shown, answer) = item.split_once(": ")?;
                    let digits = digits_of(shown.strip_prefix('+')?);
                    let yes = [true, false].into_iter().find(|&yes| mark(yes) == answer)?;
                    (!digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())).then_some((shown, yes))
                })
                .collect();
            let Some(items) = items else { continue };
            for (shown, yes) in items {
                block.entry(shown)[at] = Some(yes);
            }
            length += 1;
        }
        (length > 1).then_some((block, length))
    }

    fn entry(&mut self, shown: &str) -> &mut Marks {
        let at = self.numbers.iter().position(|(each, _)| digits_of(each) == digits_of(shown)).unwrap_or_else(|| {
            self.numbers.push((shown.to_string(), [None; 2]));
            self.numbers.len() - 1
        });
        &mut self.numbers[at].1
    }
}

/// The note's blocks: where each begins, what it says, and how many lines it has.
fn blocks(lines: &[&str]) -> Vec<(usize, Block, usize)> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        match Block::read(&lines[at..]) {
            Some((block, length)) => {
                found.push((at, block, length));
                at += length;
            }
            None => at += 1,
        }
    }
    found
}

/// Takes the lines of a block out, with the two empty lines that set it off from the text before it.
fn take_out(lines: &mut Vec<&str>, at: usize, length: usize) {
    let set_off = at >= 3 && lines[at - 1].is_empty() && lines[at - 2].is_empty();
    lines.drain(if set_off { at - 2 } else { at }..at + length);
}

/// The note with this number's answers as they are now: in the block at its end, or where the block stands, two
/// empty lines after the user's own text, of which every character stays. With no answer the number leaves the
/// block, and a block with no number leaves the note. `date` is the day of the newest answer.
pub fn with_answers(note: &str, shown: &str, marks: [Option<bool>; 2], date: Option<&str>) -> String {
    let mut lines: Vec<&str> = if note.is_empty() { Vec::new() } else { note.split('\n').collect() };
    let found = blocks(&lines);
    let mut block = Block::default();
    for (_, each, _) in &found {
        block.date = block.date.clone().max(each.date.clone());
        for (other, theirs) in &each.numbers {
            let mine = block.entry(other);
            *mine = [mine[0].or(theirs[0]), mine[1].or(theirs[1])];
        }
    }
    let present = block.numbers.iter().find(|(each, _)| digits_of(each) == digits_of(shown)).map(|(_, marks)| *marks);
    if found.len() <= 1 && present.unwrap_or_default() == marks {
        return note.to_string();
    }
    *block.entry(shown) = marks;
    block.numbers.retain(|(_, marks)| marks.iter().any(Option::is_some));
    if let Some(date) = date {
        block.date = block.date.clone().max(date.to_string());
    }
    let place = found.first().map(|(at, _, _)| *at);
    for (at, _, length) in found.iter().skip(1).rev() {
        take_out(&mut lines, *at, *length);
    }
    let text = block.lines();
    if block.numbers.is_empty() {
        if let Some((at, _, length)) = found.first() {
            take_out(&mut lines, *at, *length);
        }
    } else if let Some(at) = place {
        lines.splice(at..at + found[0].2, text.iter().map(String::as_str));
    } else {
        if !lines.is_empty() {
            lines.extend(["", ""]);
        }
        lines.extend(text.iter().map(String::as_str));
    }
    lines.join("\n")
}

/// This number's answers in the note.
pub fn marks_in(note: &str, shown: &str) -> [Option<bool>; 2] {
    let lines: Vec<&str> = note.split('\n').collect();
    blocks(&lines).into_iter().flat_map(|(_, block, _)| block.numbers).find(|(each, _)| digits_of(each) == digits_of(shown)).map_or([None; 2], |(_, marks)| marks)
}

/// The note without what the app writes in it, for comparing contacts whatever is recorded about them.
pub fn without_answers(note: &str) -> String {
    let mut lines: Vec<&str> = note.split('\n').collect();
    for (at, _, length) in blocks(&lines.clone()).into_iter().rev() {
        take_out(&mut lines, at, length);
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn yes(date: &str) -> Option<Answer> {
        Some(Answer { yes: true, date: date.into() })
    }

    #[test]
    fn an_answer_is_recorded_changed_taken_back_and_kept() {
        let mut a = Answers::default();
        assert_eq!(a.set("+50683000101", WHATSAPP, yes("2026-10-02")), None);
        assert_eq!(a.set("+50683000101", WHATSAPP, Some(Answer { yes: false, date: "2026-11-30".into() })), yes("2026-10-02"));
        a.set("+34600111222", WHATSAPP, yes("2026-11-30"));
        let back = Answers::from_json(&a.to_json()).unwrap();
        assert_eq!(back, a);
        assert!(!back.get("+50683000101", WHATSAPP).unwrap().yes && back.get("+50683000101", "telegram").is_none());
        assert!(a.set("+50683000101", WHATSAPP, None).is_some() && a.set("+34600111222", WHATSAPP, None).is_some());
        assert!(a.is_empty() && a.set("+1", WHATSAPP, None).is_none());
    }

    #[test]
    fn what_is_not_understood_is_refused_whole() {
        for text in ["", "{", "{}", "[]", r#"{"version":2,"numbers":{}}"#, r#"{"version":1}"#, r#"{"version":1,"numbers":{"+1":{"whatsapp":{"answer":"maybe","date":"x"}}}}"#, r#"{"version":1,"numbers":{"+1":{"whatsapp":{"answer":"yes"}}}}"#] {
            assert_eq!(Answers::from_json(text), None, "{text}");
        }
        assert!(Answers::from_json(r#"{"version":1,"numbers":{}}"#).unwrap().is_empty());
    }

    #[test]
    fn days_are_told() {
        for (seconds, expected) in [(0, "1970-01-01"), (86_399, "1970-01-01"), (951_782_400, "2000-02-29"), (1_796_000_000, "2026-11-30"), (1_798_761_600, "2027-01-01")] {
            assert_eq!(day(seconds), expected);
        }
    }

    #[test]
    fn the_answers_stand_in_the_note_after_the_users_own_text_and_leave_it_as_it_was() {
        let (a, b) = ("+506 8300 0130", "+1 212 555 0134");
        let day = Some("2026-11-30");
        let one = with_answers("Mine", a, [Some(true), None], day);
        assert_eq!(one, "Mine\n\n\nChecked on 30/11/2026\nWhatsApp: +506 8300 0130: yes");
        let two = with_answers(&with_answers(&one, b, [Some(false), Some(true)], Some("2026-12-01")), a, [Some(true), Some(false)], day);
        assert_eq!(two, "Mine\n\n\nChecked on 01/12/2026\nWhatsApp: +506 8300 0130: yes, +1 212 555 0134: no\nTelegram: +506 8300 0130: no, +1 212 555 0134: yes");
        assert_eq!((marks_in(&two, "+50683000130"), marks_in(&two, b), marks_in(&two, "+1")), ([Some(true), Some(false)], [Some(false), Some(true)], [None; 2]));
        // The same again changes nothing, an earlier date included.
        assert_eq!(with_answers(&two, a, [Some(true), Some(false)], Some("2020-01-01")), two);
        // Only in Telegram: no line for WhatsApp.
        assert_eq!(with_answers("", a, [None, Some(true)], day), "Checked on 30/11/2026\nTelegram: +506 8300 0130: yes");
        for note in ["", "Mine", "Mine\n", "Mine\n\n\n", "\n", "\n\nMine\n\n  two ", "a\r\nb", "Checked on 30/11/2026", "Checked on 30/11/2026\nWhatsApp: he says yes", "Checked on Monday\nWhatsApp: +1: yes", "WhatsApp: +506 8300 0130: yes"] {
            let with = with_answers(&with_answers(note, a, [Some(true), None], day), b, [None, Some(false)], day);
            assert!(with.starts_with(note), "{note:?}");
            assert_eq!(marks_in(&with, a), [Some(true), None], "{note:?}");
            assert_eq!(without_answers(&with), note, "{note:?}");
            assert_eq!(with_answers(&with_answers(&with, a, [None; 2], None), b, [None; 2], None), note, "{note:?}");
            // Text the user adds after it stays too.
            let after = format!("{with}\nlater");
            let changed = with_answers(&after, a, [Some(false), None], day);
            assert!(changed.starts_with(note) && changed.ends_with("\nlater") && marks_in(&changed, a) == [Some(false), None], "{changed:?}");
        }
        // Two contacts merged: one block with the answers of both.
        let merged = with_answers(&format!("{one}\nHers\n\n\n{}", with_answers("", b, [None, Some(true)], day)), a, [Some(true), None], day);
        assert_eq!(merged, "Mine\n\n\nChecked on 30/11/2026\nWhatsApp: +506 8300 0130: yes\nTelegram: +1 212 555 0134: yes\nHers");
    }
}

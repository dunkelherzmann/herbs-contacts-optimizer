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

/// The line a contact's note has about a number: "+506 8300 0130: on WhatsApp, not found on Telegram (2026-11-30)".
/// `None` with nothing recorded.
pub fn note_line(shown: &str, recorded: &[(Service, Answer)]) -> Option<String> {
    let last = recorded.last()?;
    let one_day = recorded.iter().all(|(_, a)| a.date == last.1.date);
    let parts: Vec<String> = recorded
        .iter()
        .enumerate()
        .map(|(at, (service, a))| if one_day && at + 1 < recorded.len() { service.words(a.yes).to_string() } else { format!("{} ({})", service.words(a.yes), a.date) })
        .collect();
    Some(format!("{shown}: {}", parts.join(", ")))
}

/// The full number a line of a note is about, when `note_line` wrote it: anything else is the user's own text.
fn line_number(line: &str) -> Option<String> {
    let (number, answers) = line.trim_end_matches('\r').split_once(": ")?;
    let digits: String = number.strip_prefix('+')?.chars().filter(|c| *c != ' ').collect();
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let known = |part: &str| {
        let (words, date) = part.split_once(" (").map_or((part, None), |(words, date)| (words, Some(date)));
        let is_date = date.is_none_or(|d| d.strip_suffix(')').is_some_and(|d| d.len() == 10 && d.chars().enumerate().all(|(at, c)| if at == 4 || at == 7 { c == '-' } else { c.is_ascii_digit() })));
        is_date && Service::ALL.iter().any(|service| [true, false].iter().any(|&yes| service.words(yes) == words))
    };
    (answers.ends_with(')') && answers.split(", ").all(known)).then(|| format!("+{digits}"))
}

/// The note's line about this number, if it has one.
pub fn line_in(note: &str, full: &str) -> Option<String> {
    note.split('\n').find(|line| line_number(line).as_deref() == Some(full)).map(|line| line.trim_end_matches('\r').to_string())
}

/// The note with this line about the number, in the place of the one it had, or without any. Every other
/// character of the note stays.
pub fn with_line(note: &str, full: &str, line: Option<&str>) -> String {
    let mut put = line;
    let mut lines: Vec<&str> = Vec::new();
    if !note.is_empty() {
        for each in note.split('\n') {
            if line_number(each).as_deref() == Some(full) {
                lines.extend(put.take());
            } else {
                lines.push(each);
            }
        }
    }
    lines.extend(put);
    lines.join("\n")
}

/// The note without any of these lines, for comparing contacts whatever is recorded about them.
pub fn without_lines(note: &str) -> String {
    note.split('\n').filter(|line| line_number(line).is_none()).collect::<Vec<_>>().join("\n")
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
    fn a_notes_line_is_written_found_replaced_and_taken_out_and_nothing_else_changes() {
        let a = |yes: bool, date: &str| Answer { yes, date: date.into() };
        let both = note_line("+506 8300 0130", &[(Service::WhatsApp, a(true, "2026-11-30")), (Service::Telegram, a(false, "2026-11-30"))]).unwrap();
        assert_eq!(both, "+506 8300 0130: on WhatsApp, not found on Telegram (2026-11-30)");
        let two_days = note_line("+506 8300 0130", &[(Service::WhatsApp, a(false, "2026-11-30")), (Service::Telegram, a(true, "2026-12-01"))]).unwrap();
        assert_eq!(two_days, "+506 8300 0130: not on WhatsApp (2026-11-30), on Telegram (2026-12-01)");
        let one = note_line("+1 212 555 0134", &[(Service::Telegram, a(true, "2026-11-30"))]).unwrap();
        assert_eq!(note_line("+1 212 555 0134", &[]), None);
        for note in ["", "Mine", "Mine\n", "\nMine\n\n  two ", "a\r\nb", "+506 8300 0130: call after six", "+506 8300 0130: on WhatsApp, he says", "on WhatsApp (2026-11-30)", "x +506 8300 0130: on WhatsApp (2026-11-30)"] {
            let with = with_line(note, "+50683000130", Some(&both));
            assert_eq!(line_in(&with, "+50683000130").as_deref(), Some(both.as_str()), "{note:?}");
            assert_eq!(with_line(&with, "+50683000130", None), note, "{note:?}");
            assert_eq!(without_lines(&with), note, "{note:?}");
            // Another number's line and a changed one leave the rest alone.
            let more = with_line(&with, "+12125550134", Some(&one));
            let changed = with_line(&more, "+50683000130", Some(&two_days));
            assert_eq!(changed, more.replace(&both, &two_days));
            assert_eq!(with_line(&with_line(&changed, "+50683000130", None), "+12125550134", None), note);
            assert_eq!(line_in(&changed, "+5068300013"), None);
        }
        // Written twice (two copies merged), it becomes one.
        let twice = format!("{both}\nMine\n{both}");
        assert_eq!(with_line(&twice, "+50683000130", Some(&one)), format!("{one}\nMine"));
    }
}

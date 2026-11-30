//! What the user recorded about a number in a messaging service, kept by the app and keyed by the
//! full number ("+50683000101"): never by contact, and never in a contacts file.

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
}

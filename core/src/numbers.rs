//! What kind of number a phone number is, told from the number alone: its country's numbering plan
//! says which ranges are mobile, fixed and so on. The plans are libphonenumber's (`number_data.rs`),
//! and so are the steps for reading a number (written anew from its description, checked against it
//! in `tests/number_types.rs`).

use crate::number_data::PLANS;
use regex_lite::Regex;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

/// One country's numbering plan.
pub struct Plan {
    /// The two-letter code, or "001" for a code that belongs to no country.
    pub iso: &'static str,
    /// The country code without the plus.
    pub code: &'static str,
    /// What its numbers begin with, where a country code is shared; mostly empty.
    pub leading: &'static str,
    /// What is dialled before another country's code.
    pub idd: &'static str,
    /// What may stand in front of a national number, and what it becomes.
    pub trunk: &'static str,
    pub rule: &'static str,
    /// The lengths dialled only locally, a bit each.
    pub local: u32,
    /// For the plan as a whole and then each kind, in `Detail`'s order: the numbers and their
    /// lengths, a bit each.
    pub ranges: [(&'static str, u32); 11],
}

/// A number's exact kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Detail {
    Premium,
    TollFree,
    SharedCost,
    Voip,
    Personal,
    Pager,
    CompanyWide,
    Voicemail,
    Fixed,
    Mobile,
    FixedOrMobile,
}

/// A number's type, as shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum NumberType {
    Mobile,
    FixedLine,
    FixedOrMobile,
    BusinessLine,
    Internet,
    Other,
    Unknown,
}

/// Why a number's type can't be told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    NotANumber,
    /// No country code, and no country to read it by.
    NoCountry,
    TooShort(&'static str),
    TooLong(&'static str),
    NoSuchRange(&'static str),
}

/// A number as read: the country's two-letter code ("001" for none) and the number in full.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    pub iso: &'static str,
    pub detail: Detail,
    /// "+50683000101": the same for every way of writing the number.
    pub full: String,
}

impl NumberType {
    pub const ALL: [NumberType; 7] = [NumberType::Mobile, NumberType::FixedLine, NumberType::FixedOrMobile, NumberType::BusinessLine, NumberType::Internet, NumberType::Other, NumberType::Unknown];

    /// As a heading.
    pub fn title(self) -> &'static str {
        match self {
            NumberType::Mobile => "Mobile",
            NumberType::FixedLine => "Fixed Line",
            NumberType::FixedOrMobile => "Fixed or Mobile",
            NumberType::BusinessLine => "Business Line",
            NumberType::Internet => "Internet",
            NumberType::Other => "Other",
            NumberType::Unknown => "Unknown",
        }
    }

    /// What it means, in a line.
    pub fn line(self) -> &'static str {
        match self {
            NumberType::Mobile => "Numbers in a range used only for mobile phones.",
            NumberType::FixedLine => "Numbers in a range used only for fixed lines.",
            NumberType::FixedOrMobile => "The US, Canada and a few more countries share one range for both, so it can't be told.",
            NumberType::BusinessLine => "Toll-free, shared-cost, premium-rate and company-wide numbers.",
            NumberType::Internet => "Numbers in a range used for calls over the internet (VoIP).",
            NumberType::Other => "Pager, voicemail and personal numbers.",
            NumberType::Unknown => "Not a valid number in its country, or no country to read it by.",
        }
    }

    /// Beside a number.
    pub fn word(self) -> &'static str {
        match self {
            NumberType::Mobile => "mobile",
            NumberType::FixedLine => "fixed line",
            NumberType::FixedOrMobile => "fixed or mobile",
            NumberType::BusinessLine => "business line",
            NumberType::Internet => "internet",
            NumberType::Other => "other type",
            NumberType::Unknown => "unknown type",
        }
    }

    /// In a filter.
    pub fn label(self) -> &'static str {
        match self {
            NumberType::Mobile => "a mobile number",
            NumberType::FixedLine => "a fixed line",
            NumberType::FixedOrMobile => "a fixed or mobile number",
            NumberType::BusinessLine => "a business line",
            NumberType::Internet => "an internet number",
            NumberType::Other => "another kind of number",
            NumberType::Unknown => "an unknown number",
        }
    }
}

impl Detail {
    const ALL: [Detail; 8] = [Detail::Premium, Detail::TollFree, Detail::SharedCost, Detail::Voip, Detail::Personal, Detail::Pager, Detail::CompanyWide, Detail::Voicemail];

    pub fn word(self) -> &'static str {
        match self {
            Detail::Premium => "Premium-rate line",
            Detail::TollFree => "Toll-free line",
            Detail::SharedCost => "Shared-cost line",
            Detail::Voip => "Internet number",
            Detail::Personal => "Personal number",
            Detail::Pager => "Pager",
            Detail::CompanyWide => "Company-wide number",
            Detail::Voicemail => "Voicemail",
            Detail::Fixed => "Fixed line",
            Detail::Mobile => "Mobile",
            Detail::FixedOrMobile => "Fixed or mobile",
        }
    }

    pub fn number_type(self) -> NumberType {
        match self {
            Detail::Mobile => NumberType::Mobile,
            Detail::Fixed => NumberType::FixedLine,
            Detail::FixedOrMobile => NumberType::FixedOrMobile,
            Detail::Premium | Detail::TollFree | Detail::SharedCost | Detail::CompanyWide => NumberType::BusinessLine,
            Detail::Voip => NumberType::Internet,
            Detail::Personal | Detail::Pager | Detail::Voicemail => NumberType::Other,
        }
    }
}

/// The type of a number; `country` (a two-letter code) reads numbers without a country code.
pub fn number_type(number: &str, country: Option<&str>) -> NumberType {
    read(number, country).map_or(NumberType::Unknown, |read| read.detail.number_type())
}

const GENERAL: usize = 0;
const FIXED: usize = 9;
const MOBILE: usize = 10;

/// A pattern, made once and kept.
fn pattern(text: &'static str) -> Arc<Regex> {
    static MADE: OnceLock<Mutex<HashMap<&'static str, Arc<Regex>>>> = OnceLock::new();
    let made = MADE.get_or_init(Mutex::default);
    let mut made = made.lock().unwrap_or_else(|broken| broken.into_inner());
    made.entry(text).or_insert_with(|| Arc::new(Regex::new(&format!("^(?:{text})")).expect("libphonenumber's patterns are plain"))).clone()
}

/// True when the pattern matches the whole text. (The longest match must be tried, as alternatives
/// stop at the first that fits: the pattern is anchored at both ends.)
fn whole(text: &'static str, number: &str) -> bool {
    static MADE: OnceLock<Mutex<HashMap<&'static str, Arc<Regex>>>> = OnceLock::new();
    let made = MADE.get_or_init(Mutex::default);
    let regex = {
        let mut made = made.lock().unwrap_or_else(|broken| broken.into_inner());
        made.entry(text).or_insert_with(|| Arc::new(Regex::new(&format!("^(?:{text})$")).expect("libphonenumber's patterns are plain"))).clone()
    };
    regex.is_match(number)
}

fn plan_of(iso: &str) -> Option<&'static Plan> {
    PLANS.iter().find(|plan| plan.iso == iso && iso != "001")
}

/// The main plan of a country code.
fn plan_of_code(code: &str) -> Option<&'static Plan> {
    PLANS.iter().find(|plan| plan.code == code)
}

impl Plan {
    fn has_length(lengths: u32, number: &str) -> bool {
        number.len() < 32 && lengths & (1 << number.len()) != 0
    }

    fn in_range(&self, range: usize, number: &str) -> bool {
        let (text, lengths) = self.ranges[range];
        !text.is_empty() && Self::has_length(lengths, number) && whole(text, number)
    }

    /// The whole plan's pattern, whatever the length.
    fn viable(&self, number: &str) -> bool {
        whole(self.ranges[GENERAL].0, number)
    }

    fn shortest(&self) -> usize {
        self.ranges[GENERAL].1.trailing_zeros() as usize
    }

    fn longest(&self) -> usize {
        31 - self.ranges[GENERAL].1.leading_zeros().min(31) as usize
    }

    fn detail(&self, number: &str) -> Option<Detail> {
        if !self.in_range(GENERAL, number) {
            return None;
        }
        if let Some((_, detail)) = (1..FIXED).zip(Detail::ALL).find(|&(range, _)| self.in_range(range, number)) {
            return Some(detail);
        }
        let shared = self.ranges[FIXED].0 == self.ranges[MOBILE].0;
        match (self.in_range(FIXED, number), self.in_range(MOBILE, number)) {
            (true, mobile) if shared || mobile => Some(Detail::FixedOrMobile),
            (true, _) => Some(Detail::Fixed),
            (false, true) if !shared => Some(Detail::Mobile),
            _ => None,
        }
    }

    /// The number without what is only dialled inside the country, or as the plan rewrites it.
    fn without_trunk(&self, number: &str) -> String {
        let found = if self.trunk.is_empty() { None } else { pattern(self.trunk).captures(number) };
        let Some(found) = found else { return number.to_string() };
        let rest = &number[found.get(0).map_or(0, |m| m.end())..];
        let last = found.len() - 1;
        let shorter = if self.rule.is_empty() || (last > 0 && found.get(last).is_none()) {
            rest.to_string()
        } else {
            let mut made = self.rule.to_string();
            for group in 1..found.len() {
                made = made.replace(&format!("${group}"), found.get(group).map_or("", |m| m.as_str()));
            }
            made + rest
        };
        if self.viable(number) && !self.viable(&shorter) {
            number.to_string()
        } else {
            shorter
        }
    }
}

/// The digits of a number as written: full-width and Arabic digits too, letters of a vanity number as
/// on a phone's keys; what comes after an extension's mark is left off. The flag: it begins with a plus.
fn digits(number: &str) -> (bool, String) {
    let lower = number.trim().to_lowercase();
    let lower = lower.strip_prefix("tel:").unwrap_or(&lower);
    let cut = [";ext=", ";", "ext", "x", "#", ","].iter().filter_map(|mark| lower.find(mark).filter(|&at| lower[..at].chars().filter(char::is_ascii_digit).count() >= 3)).min().unwrap_or(lower.len());
    let lower = &lower[..cut];
    let letters = lower.chars().filter(|c| c.is_ascii_lowercase()).count();
    let plus = lower.chars().find(|c| c.is_alphanumeric() || matches!(c, '+' | '\u{FF0B}')).is_some_and(|c| matches!(c, '+' | '\u{FF0B}'));
    let mut out = String::new();
    for c in lower.chars() {
        let digit = match c {
            '0'..='9' => Some(c as u32 - '0' as u32),
            '\u{FF10}'..='\u{FF19}' => Some(c as u32 - 0xFF10),
            '٠'..='٩' => Some(c as u32 - '٠' as u32),
            '۰'..='۹' => Some(c as u32 - '۰' as u32),
            'a'..='z' if letters >= 3 => Some([2, 2, 2, 3, 3, 3, 4, 4, 4, 5, 5, 5, 6, 6, 6, 7, 7, 7, 7, 8, 8, 8, 9, 9, 9, 9][c as usize - 'a' as usize]),
            _ => None,
        };
        out.extend(digit.and_then(|d| char::from_digit(d, 10)));
    }
    (plus, out)
}

/// The country code a number in full begins with, and the rest.
fn split_code(digits: &str) -> Option<(&'static Plan, &str)> {
    if digits.starts_with('0') {
        return None;
    }
    (1..=3).filter(|&len| digits.len() > len).find_map(|len| plan_of_code(&digits[..len]).map(|plan| (plan, &digits[len..])))
}

/// Reads a number; `country` (a two-letter code) is for numbers without a country code.
pub fn read(number: &str, country: Option<&str>) -> Result<Read, Reason> {
    let (plus, all) = digits(number);
    if all.len() < 2 || all.len() > 20 {
        return Err(Reason::NotANumber);
    }
    let home = country.and_then(plan_of);
    let (plan, national) = if plus {
        split_code(&all).map(|(plan, rest)| (plan, rest.to_string())).or_else(|| home.and_then(|home| abroad(home, &all))).ok_or(Reason::NotANumber)?
    } else {
        let home = home.ok_or(Reason::NoCountry)?;
        match abroad(home, &all) {
            Some(found) => found,
            // The prefix for abroad with no country's code after it.
            None if dials_abroad(home, &all).is_some() => return Err(Reason::NoSuchRange(home.iso)),
            None => (home, with_code_left_out(home, &all)),
        }
    };
    // What is dialled only inside the country goes, unless too little is left.
    let shorter = plan.without_trunk(&national);
    let len = shorter.len();
    let too_little = len < plan.shortest() || Plan::has_length(plan.local, &shorter) || (len <= plan.longest() && !Plan::has_length(plan.ranges[GENERAL].1, &shorter));
    let national = if too_little { national } else { shorter };
    let full = format!("+{}{national}", plan.code);
    let sharing = PLANS.iter().filter(|other| other.code == plan.code);
    let owner = if PLANS.iter().filter(|other| other.code == plan.code).count() == 1 {
        Some(plan)
    } else {
        sharing.into_iter().find(|other| if other.leading.is_empty() { other.detail(&national).is_some() } else { pattern(other.leading).is_match(&national) })
    };
    match owner.and_then(|owner| owner.detail(&national).map(|detail| (owner, detail))) {
        Some((owner, detail)) => Ok(Read { iso: owner.iso, detail, full }),
        None if national.len() < plan.shortest() => Err(Reason::TooShort(plan.iso)),
        None if national.len() > plan.longest() => Err(Reason::TooLong(plan.iso)),
        None => Err(Reason::NoSuchRange(owner.unwrap_or(plan).iso)),
    }
}

/// A number dialled as from `home` to another country: the prefix for abroad and a country code.
fn abroad(home: &Plan, digits: &str) -> Option<(&'static Plan, String)> {
    split_code(dials_abroad(home, digits)?).map(|(plan, rest)| (plan, rest.to_string()))
}

/// What follows the prefix for abroad, when the number begins with it.
fn dials_abroad<'a>(home: &Plan, digits: &'a str) -> Option<&'a str> {
    if home.idd.is_empty() {
        return None;
    }
    let rest = &digits[pattern(home.idd).find(digits)?.end()..];
    (!rest.starts_with('0')).then_some(rest)
}

/// A home number written with its country code but no plus loses it, when that makes it fit the plan.
fn with_code_left_out(home: &Plan, digits: &str) -> String {
    if let Some(rest) = digits.strip_prefix(home.code) {
        let rest = home.without_trunk(rest);
        if (!home.viable(digits) && home.viable(&rest)) || digits.len() > home.longest() {
            return rest;
        }
    }
    digits.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn costa_rican_numbers_are_told_however_they_are_written() {
        for written in ["+506 8300 0101", "8300-0101", "00506 8300 0101", "50683000101", "tel:+50683000101", "8300 0101 ext 5"] {
            assert_eq!(number_type(written, Some("CR")), NumberType::Mobile, "{written}");
            assert_eq!(read(written, Some("CR")).unwrap().full, "+50683000101", "{written}");
        }
        assert_eq!(number_type("2663 6768", Some("CR")), NumberType::FixedLine);
        assert_eq!(number_type("800 000 0133", Some("CR")), NumberType::BusinessLine);
        assert_eq!(number_type("4000 1234", Some("CR")), NumberType::Internet);
    }

    #[test]
    fn what_cannot_be_told_says_why() {
        assert_eq!(number_type("+1 212 555 0134", None), NumberType::FixedOrMobile);
        assert_eq!(read("8300 0101", None), Err(Reason::NoCountry));
        assert_eq!(read("n/a", Some("CR")), Err(Reason::NotANumber));
        assert_eq!(read("", Some("CR")), Err(Reason::NotANumber));
        assert_eq!(read("8300", Some("CR")), Err(Reason::TooShort("CR")));
        assert_eq!(read("+506 8300 0101 0101", None), Err(Reason::TooLong("CR")));
        assert_eq!(read("1111 1111", Some("CR")), Err(Reason::NoSuchRange("CR")));
        assert_eq!(read("+999 123456", None), Err(Reason::NotANumber));
    }

    #[test]
    fn a_shared_code_goes_to_its_own_country() {
        assert_eq!(read("+1 416 555 0134", None).unwrap().iso, "CA");
        assert_eq!(read("+44 7400 123456", None).unwrap().iso, "GB");
        assert_eq!(read("+34 600 111 222", None).unwrap().detail, Detail::Mobile);
    }
}

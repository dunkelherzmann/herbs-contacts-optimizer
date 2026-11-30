//! Working on the name fields on their own: flattening the parts into one full name, splitting a
//! full name back into parts, and spotting the merge artefact where the Name field already holds
//! the full name while the middle and last fields repeat it.
//!
//! The "Name" field is the contact's `first` field (the editor's "First name"): it is the one that
//! can hold a whole name. These functions only ever touch `first`, `middle` and `last`.

use crate::model::Contact;
use crate::text::plain;

/// Joins the first, middle and last names into one full name, with single spaces and no empty
/// parts: `("Herbert", "Henry", "Harrison")` → `"Herbert Henry Harrison"`.
pub fn flatten(first: &str, middle: &str, last: &str) -> String {
    [first, middle, last].into_iter().map(str::trim).filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" ")
}

/// Splits a full name into first, middle and last. The first word is the first name, the last word
/// the last name, and whatever sits between is the middle name:
/// - `"Allan Michael Turing"` → `("Allan", "Michael", "Turing")`
/// - `"Allan Turing"` → `("Allan", "", "Turing")` (two words have no middle)
/// - `"Allan"` → `("Allan", "", "")`
/// - `""` → `("", "", "")`
///
/// It splits on spaces only, so real names it cannot know about (a particle like "van der", a
/// two-word surname, a suffix) come out wrong and want a look before they are kept.
pub fn split(full: &str) -> (String, String, String) {
    let words: Vec<&str> = full.split_whitespace().collect();
    match words.as_slice() {
        [] => (String::new(), String::new(), String::new()),
        [one] => (one.to_string(), String::new(), String::new()),
        [first, last] => (first.to_string(), String::new(), last.to_string()),
        [first, middle @ .., last] => (first.to_string(), middle.join(" "), last.to_string()),
    }
}

/// True when the Name field already holds the whole name and the middle and last fields merely
/// repeat its words — the artefact left when two copies of a contact are merged (Name
/// "Allan Michael Turing" with middle "Michael" and last "Turing").
///
/// It fires only when the parts are *redundant* with the Name field, never merely when both are
/// filled: a healthy contact keeps "Allan Turing" in its display name while first/last hold the
/// parts, and that is left alone.
pub fn redundant(first: &str, middle: &str, last: &str) -> bool {
    // The Name field must itself hold more than one word, and at least one part must be there to
    // repeat; otherwise there is nothing redundant.
    if first.split_whitespace().count() < 2 || (middle.trim().is_empty() && last.trim().is_empty()) {
        return false;
    }
    let (_, split_middle, split_last) = split(first);
    plain(&split_middle) == plain(middle) && plain(&split_last) == plain(last)
}

impl Contact {
    /// Moves the whole name into the Name field: first, middle and last become one line and the
    /// middle and last fields are emptied. Returns false when there was nothing to join.
    pub fn flatten_name(&mut self) -> bool {
        if self.middle.trim().is_empty() && self.last.trim().is_empty() {
            return false;
        }
        self.first = flatten(&self.first, &self.middle, &self.last);
        self.middle.clear();
        self.last.clear();
        true
    }

    /// Splits the Name field into first, middle and last. Returns false when the Name field holds
    /// at most one word, so there is nothing to split.
    pub fn split_name(&mut self) -> bool {
        if self.first.split_whitespace().count() < 2 {
            return false;
        }
        (self.first, self.middle, self.last) = split(&self.first);
        true
    }

    /// True when this contact's name parts are redundant with its Name field (see [`redundant`]).
    pub fn has_redundant_name(&self) -> bool {
        redundant(&self.first, &self.middle, &self.last)
    }

    /// Keeps the whole name in the Name field and empties the middle and last. For a contact whose
    /// Name field already holds the full name (`has_redundant_name`), this is the flatten fix: it
    /// drops the repeated parts without touching the Name field — unlike `flatten_name`, which
    /// joins the parts and so must not be used when they merely repeat the Name field.
    pub fn keep_full_name(&mut self) {
        self.middle.clear();
        self.last.clear();
    }

    /// What Tidy Names would make of this contact's name, as (first, middle, last), or None when the
    /// fix changes nothing. Joining puts the whole name in the Name field and empties the parts (a
    /// Name field that already repeats them keeps its text); splitting takes the whole name, joined
    /// first if it is spread over the fields, and splits it into the three parts.
    pub fn tidied_name(&self, split_it: bool) -> Option<(String, String, String)> {
        let full = if self.has_redundant_name() { self.first.trim().to_string() } else { flatten(&self.first, &self.middle, &self.last) };
        let parts = if split_it { split(&full) } else { (full, String::new(), String::new()) };
        let now = (self.first.trim(), self.middle.trim(), self.last.trim());
        (now != (parts.0.as_str(), parts.1.as_str(), parts.2.as_str()) && !parts.0.is_empty()).then_some(parts)
    }

    /// Applies [`Contact::tidied_name`]; returns false when nothing changed.
    pub fn tidy_name(&mut self, split_it: bool) -> bool {
        match self.tidied_name(split_it) {
            Some((first, middle, last)) => {
                (self.first, self.middle, self.last) = (first, middle, last);
                true
            }
            None => false,
        }
    }
}

/// Puts spaces between words written together: "LikeThis" → "Like This", "BACCredomatic" → "BAC
/// Credomatic". Underscores become spaces and runs of spaces one. A new word begins at a capital
/// after a small letter, and at the last capital of a run before a small letter. Left alone: web and
/// e-mail addresses ("AbanicosCostaRica.com"), "McDonald" and "MacDonald", and a single small letter
/// before a capital ("iPhone", "eBay"). Words all in capitals or all small have no seam to find.
pub fn spaced(text: &str) -> String {
    let fix = |word: &str| -> String {
        let address = word.contains(['@', '/', ':']);
        let chars: Vec<char> = word.chars().collect();
        let dotted = chars.windows(3).any(|w| w[1] == '.' && w[0].is_alphanumeric() && w[2].is_lowercase());
        if dotted || address {
            return word.to_string();
        }
        let chars: Vec<char> = word.replace('_', " ").chars().collect();
        let (mut out, mut start) = (String::new(), 0);
        for (i, &c) in chars.iter().enumerate() {
            let before: String = chars[start..i].iter().collect();
            let seam = i > 0 && c.is_uppercase() && (chars[i - 1].is_lowercase() || (chars[i - 1].is_uppercase() && chars.get(i + 1).is_some_and(|next| next.is_lowercase())));
            // "IBMs": a run of capitals with only a plural s after it is one word.
            let plural = chars.get(i + 1) == Some(&'s') && chars.get(i + 2).is_none_or(|c| !c.is_lowercase()) && i > 0 && chars[i - 1].is_uppercase();
            if seam && !plural && !matches!(before.as_str(), "Mc" | "Mac" | "Ph") && !(before.chars().count() == 1 && before.chars().all(char::is_lowercase)) {
                out.push(' ');
                start = i;
            }
            if c == ' ' {
                start = i + 1;
            }
            out.push(c);
        }
        out
    };
    let fixed = text.split_whitespace().map(fix).collect::<Vec<_>>().join(" ");
    fixed.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A business or job name in ordinary capitals: "FERRETERIA EL ÁNGEL" → "Ferreteria El Ángel", "jefe de
/// ventas" → "Jefe de Ventas". In a text all in capitals the little words ("EL", "DE", "Y") change too; other
/// words of up to four capitals ("BAC", "ICE", "S.A.") and words that mix both stay as they are.
fn in_capitals(text: &str) -> String {
    const LITTLE: [&str; 20] = ["el", "la", "los", "las", "un", "una", "de", "del", "y", "e", "en", "con", "para", "por", "al", "a", "the", "of", "and", "for"];
    let shouted = !text.chars().any(char::is_lowercase);
    let word = |word: &str| {
        if shouted && LITTLE.contains(&word.to_lowercase().as_str()) {
            let low = word.to_lowercase();
            return if matches!(low.as_str(), "de" | "del" | "y" | "e" | "of" | "and") { low } else { crate::optimize::capitalize(&low) };
        }
        let letters = word.chars().filter(|c| c.is_alphabetic()).count();
        let abbreviation = (letters <= 4 || word.contains('.')) && !word.chars().any(char::is_lowercase);
        if abbreviation { word.to_string() } else { crate::optimize::capitalize(word) }
    };
    text.split(' ').map(word).collect::<Vec<_>>().join(" ")
}

/// A text of a contact that Tidy Business and Job Names looks at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label {
    Business,
    Department,
    JobTitle,
    /// The name fields, where a business without a person often stands.
    Name,
}

impl Label {
    pub const ALL: [Label; 4] = [Label::Business, Label::Department, Label::JobTitle, Label::Name];

    pub fn word(self) -> &'static str {
        match self {
            Label::Business => "business",
            Label::Department => "department",
            Label::JobTitle => "job title",
            Label::Name => "name",
        }
    }

    /// Tidies this text; with `capitals` the case too, except of names (Capitalization does those).
    /// Returns the text before and after, or None when nothing changed.
    pub fn tidy(self, c: &mut Contact, capitals: bool) -> Option<(String, String)> {
        let fix = |text: &str| {
            let fixed = spaced(text);
            if capitals && self != Label::Name { in_capitals(&fixed) } else { fixed }
        };
        let mut texts: Vec<&mut String> = match self {
            Label::Business => vec![&mut c.company],
            Label::Department => vec![&mut c.department],
            Label::JobTitle => vec![&mut c.title],
            Label::Name => vec![&mut c.display_name, &mut c.first, &mut c.middle, &mut c.last],
        };
        let mut shown = None;
        for text in &mut texts {
            let fixed = fix(text);
            if fixed != text.trim() {
                let before = std::mem::replace(*text, fixed.clone());
                shown.get_or_insert((before, fixed));
            }
        }
        shown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tidying_works_on_any_name() {
        let named = |first: &str, middle: &str, last: &str| Contact { first: first.into(), middle: middle.into(), last: last.into(), ..Contact::default() };
        let parts = |a: &str, b: &str, c: &str| Some((a.to_string(), b.to_string(), c.to_string()));
        // Joining: a healthy contact's parts go into the Name field; an artefact keeps its Name.
        assert_eq!(named("Grace", "", "Hopper").tidied_name(false), parts("Grace Hopper", "", ""));
        assert_eq!(named("Allan Michael Turing", "Michael", "Turing").tidied_name(false), parts("Allan Michael Turing", "", ""));
        assert_eq!(named("Grace Hopper", "", "").tidied_name(false), None);
        // Splitting: the whole name, joined first when it is spread over the fields.
        assert_eq!(named("Grace Hopper", "", "").tidied_name(true), parts("Grace", "", "Hopper"));
        assert_eq!(named("Mary Ann", "", "Smith").tidied_name(true), parts("Mary", "Ann", "Smith"));
        assert_eq!(named("Allan Michael Turing", "Michael", "Turing").tidied_name(true), parts("Allan", "Michael", "Turing"));
        assert_eq!(named("Grace", "", "Hopper").tidied_name(true), None);
        assert_eq!(named("Cher", "", "").tidied_name(true), None);
        assert_eq!(named("", "", "").tidied_name(false), None);
        let mut c = named("Mary Ann", "", "Smith");
        assert!(c.tidy_name(false) && c.first == "Mary Ann Smith" && c.last.is_empty());
    }

    #[test]
    fn flatten_joins_the_parts() {
        assert_eq!(flatten("Herbert", "Henry", "Harrison"), "Herbert Henry Harrison");
        assert_eq!(flatten("Allan", "", "Turing"), "Allan Turing");
        assert_eq!(flatten("  Allan ", " ", " Turing "), "Allan Turing");
        assert_eq!(flatten("Allan", "", ""), "Allan");
        assert_eq!(flatten("", "", ""), "");
    }

    #[test]
    fn split_pulls_the_parts_apart() {
        assert_eq!(split("Allan Michael Turing"), ("Allan".into(), "Michael".into(), "Turing".into()));
        assert_eq!(split("Allan Turing"), ("Allan".into(), String::new(), "Turing".into()));
        assert_eq!(split("Allan"), ("Allan".into(), String::new(), String::new()));
        assert_eq!(split(""), (String::new(), String::new(), String::new()));
        assert_eq!(split("   "), (String::new(), String::new(), String::new()));
        // Extra spaces collapse.
        assert_eq!(split("Allan   Michael   Turing"), ("Allan".into(), "Michael".into(), "Turing".into()));
        // Four words: everything in the middle stays in the middle name.
        assert_eq!(split("John Fitzgerald Ronald Kennedy"), ("John".into(), "Fitzgerald Ronald".into(), "Kennedy".into()));
    }

    #[test]
    fn split_gets_hard_names_wrong_as_expected() {
        // A particle surname is split on the space like any other; the caller must correct it.
        assert_eq!(split("Vincent van Gogh"), ("Vincent".into(), "van".into(), "Gogh".into()));
        // A two-word surname loses its first word to the middle name.
        assert_eq!(split("Gabriel García Márquez"), ("Gabriel".into(), "García".into(), "Márquez".into()));
    }

    #[test]
    fn flatten_then_split_round_trips_a_plain_name() {
        let full = flatten("Allan", "Michael", "Turing");
        assert_eq!(split(&full), ("Allan".into(), "Michael".into(), "Turing".into()));
    }

    #[test]
    fn redundant_catches_the_merge_artefact() {
        assert!(redundant("Allan Michael Turing", "Michael", "Turing"));
        assert!(redundant("Allan Turing", "", "Turing"));
        // Case and accents do not matter when the parts are compared.
        assert!(redundant("Allan Michael Turing", "michael", "TURING"));
    }

    #[test]
    fn redundant_leaves_healthy_contacts_alone() {
        // A healthy contact: the parts are separate, the Name field holds only the first name.
        assert!(!redundant("Allan", "", "Turing"));
        assert!(!redundant("Allan", "Michael", "Turing"));
        // A genuine two-word first name with no parts is not redundant.
        assert!(!redundant("Mary Jane", "", ""));
        // The Name field holds a full name, but the parts do not match it — leave it to the editor.
        assert!(!redundant("Allan Michael Turing", "", "Watson"));
        // Only one word in the Name field: nothing is redundant.
        assert!(!redundant("Allan", "Michael", "Turing"));
    }

    #[test]
    fn contact_methods_flatten_and_split() {
        let mut c = Contact { first: "Herbert".into(), middle: "Henry".into(), last: "Harrison".into(), ..Contact::default() };
        assert!(c.flatten_name());
        assert_eq!((c.first.as_str(), c.middle.as_str(), c.last.as_str()), ("Herbert Henry Harrison", "", ""));
        // Nothing left to flatten the second time.
        assert!(!c.flatten_name());

        assert!(c.split_name());
        assert_eq!((c.first.as_str(), c.middle.as_str(), c.last.as_str()), ("Herbert", "Henry", "Harrison"));
        // A single-word Name does not split.
        let mut single = Contact { first: "Herbert".into(), ..Contact::default() };
        assert!(!single.split_name());
    }

    #[test]
    fn the_two_tidy_fixes_both_remove_the_redundancy() {
        // Keep the full name: the Name field is left whole, the repeated parts go.
        let mut keep = Contact { first: "Allan Michael Turing".into(), middle: "Michael".into(), last: "Turing".into(), ..Contact::default() };
        keep.keep_full_name();
        assert_eq!((keep.first.as_str(), keep.middle.as_str(), keep.last.as_str()), ("Allan Michael Turing", "", ""));
        assert!(!keep.has_redundant_name());

        // Split into parts: the Name field becomes the first name alone, the parts stay.
        let mut split = Contact { first: "Allan Michael Turing".into(), middle: "Michael".into(), last: "Turing".into(), ..Contact::default() };
        split.split_name();
        assert_eq!((split.first.as_str(), split.middle.as_str(), split.last.as_str()), ("Allan", "Michael", "Turing"));
        assert!(!split.has_redundant_name());
    }

    #[test]
    fn contact_spots_a_redundant_name() {
        let artefact = Contact { first: "Allan Michael Turing".into(), middle: "Michael".into(), last: "Turing".into(), ..Contact::default() };
        assert!(artefact.has_redundant_name());
        let healthy = Contact { first: "Allan".into(), last: "Turing".into(), display_name: "Allan Turing".into(), ..Contact::default() };
        assert!(!healthy.has_redundant_name());
    }

    #[test]
    fn joined_words_get_their_spaces() {
        for (joined, apart) in [("LikeThis", "Like This"), ("FerreteríaElÁngel", "Ferretería El Ángel"), ("BACCredomatic", "BAC Credomatic"), ("Like_This", "Like This"), ("  Like   This ", "Like This"), ("LaCasaDeLuis S.A.", "La Casa De Luis S.A."), ("JefeVentas", "Jefe Ventas"), ("ñandúÑandú", "ñandú Ñandú"), ("El_Rey", "El Rey"), ("_ElRey_", "El Rey"), ("S.A.DeCV", "S.A.De CV"), ("Pérez-GómezHnos", "Pérez-Gómez Hnos"), ("O'BrienHnos", "O'Brien Hnos"), ("Like\nThis", "Like This")] {
            assert_eq!(spaced(joined), apart);
            assert_eq!(spaced(apart), apart, "done once, it stays");
        }
        for whole in ["Like This", "McDonald", "MacDonald", "iPhone", "eBay", "AbanicosCostaRica.com", "ventas@LikeThis.com", "LIKETHIS", "likethis", "IBMs", "S.A.", "", "ICE", "PhD", "juan_perez@x.com", "mi_sitio.com", "https://mi_sitio.com/LikeThis", "4x4", "3M", "Peña", "De la O"] {
            assert_eq!(spaced(whole), whole);
        }
    }

    #[test]
    fn business_and_job_names_are_tidied_one_by_one() {
        let c = Contact { first: "JuanPérez".into(), display_name: "JuanPérez".into(), company: "FERRETERIA EL ÁNGEL".into(), title: "jefe de ventasExternas".into(), department: "Ventas".into(), ..Contact::default() };
        let tidy = |label: Label, capitals: bool| label.tidy(&mut c.clone(), capitals).map(|(_, after)| after);
        assert_eq!(tidy(Label::Business, false), None);
        assert_eq!(tidy(Label::Business, true).unwrap(), "Ferreteria El Ángel");
        assert_eq!(tidy(Label::JobTitle, false).unwrap(), "jefe de ventas Externas");
        assert_eq!(tidy(Label::JobTitle, true).unwrap(), "Jefe de Ventas Externas");
        assert_eq!(tidy(Label::Department, true), None);
        let mut both = c.clone();
        Label::Name.tidy(&mut both, true).unwrap();
        assert_eq!((both.first.as_str(), both.display_name.as_str()), ("Juan Pérez", "Juan Pérez"));
        assert_eq!(both.company, c.company, "only the text asked for");
    }
}

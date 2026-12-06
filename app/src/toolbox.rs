//! The Toolbox: every optimization step on its own. A step lists what it would change as a tick
//! list; nothing happens until its button is pressed.

use crate::editor::Editor;
use crate::ui::{count, list, pane, AppState, Dialog};
use egui::{Align, Button, Color32, Label, Layout, RichText, TextEdit};
use hco_core::countries::{self, COUNTRIES};
use hco_core::names;
use hco_core::optimize::{self, DataType};
use hco_core::Contact;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Duplicates,
    InnerDuplicates,
    Similar,
    Merging,
    ManualMerging,
    Invalid,
    Missing,
    FillNames,
    TidyNames,
    TidyBusiness,
    Capitalization,
    CountryCodes,
    SimplifyNumbers,
    SearchReplace,
    MassDelete,
    MassDeleteData,
}

const GROUPS: [(&str, &[Kind]); 3] = [
    ("DUPLICATES AND MERGING", &[Kind::Duplicates, Kind::InnerDuplicates, Kind::Similar, Kind::Merging, Kind::ManualMerging]),
    ("REPAIRS", &[Kind::Invalid, Kind::Missing, Kind::FillNames, Kind::TidyNames, Kind::TidyBusiness, Kind::Capitalization, Kind::CountryCodes, Kind::SimplifyNumbers, Kind::SearchReplace]),
    ("MASS DELETE", &[Kind::MassDelete, Kind::MassDeleteData]),
];

impl Kind {
    pub fn title(self) -> &'static str {
        match self {
            Kind::Duplicates => "Duplicates",
            Kind::InnerDuplicates => "Inner Duplicates",
            Kind::Similar => "Similar Contacts",
            Kind::Merging => "Merge Contacts",
            Kind::ManualMerging => "Merge Ticked Contacts",
            Kind::Invalid => "Invalid Contacts",
            Kind::Missing => "Missing Information",
            Kind::FillNames => "Fill In Empty Names",
            Kind::TidyNames => "Tidy Names",
            Kind::TidyBusiness => "Tidy Business and Job Names",
            Kind::Capitalization => "Capitalization",
            Kind::CountryCodes => "Country Codes",
            Kind::SimplifyNumbers => "Simplify Numbers",
            Kind::SearchReplace => "Find and Replace",
            Kind::MassDelete => "Delete Contacts",
            Kind::MassDeleteData => "Delete Data",
        }
    }

    /// One line for the Toolbox list and the hover text.
    fn short(self) -> &'static str {
        match self {
            Kind::Duplicates => "Delete identical contacts",
            Kind::InnerDuplicates => "Remove values repeated inside a contact",
            Kind::Similar => "Find contacts that are probably the same person",
            Kind::Merging => "Join similar contacts into one",
            Kind::ManualMerging => "Pick the contacts to join yourself",
            Kind::Invalid => "Find contacts that look wrong",
            Kind::Missing => "Find contacts without a name or a way to reach them",
            Kind::FillNames => "Name contacts that have none",
            Kind::TidyBusiness => "Put spaces between words written together, LikeThis",
            Kind::TidyNames => "Join every name into the Name field, or split it into parts",
            Kind::Capitalization => "Fix names in all capitals or all small letters",
            Kind::CountryCodes => "Put a country code in front of numbers that have none",
            Kind::SimplifyNumbers => "Strip spaces and punctuation from phone numbers",
            Kind::SearchReplace => "Replace a text in all contacts",
            Kind::MassDelete => "Delete the contacts you tick",
            Kind::MassDeleteData => "Delete one kind of data from the contacts you tick",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Kind::Duplicates => "Each line is a contact that is there more than once, or whose data is all held by a fuller one. Ticked ones keep the fullest and lose the rest.",
            Kind::InnerDuplicates => "These contacts hold the same value more than once. Ticked ones keep one of each.",
            Kind::Similar => "These contacts share a name, a phone number or an email address. Tick the ones to delete.",
            Kind::Merging => "Each line is a set of similar contacts. Ticked sets become one contact: the first keeps its data and gains what the others have.",
            Kind::ManualMerging => "Tick two or more contacts. The first one ticked in the list keeps its data and gains what the others have.",
            Kind::Invalid => "These contacts have no name and no data, a phone number without digits, or an email address without @. Tick the ones to delete.",
            Kind::Missing => "These contacts have no name, or neither a phone number nor an email address. Edit them to fill in what is missing.",
            Kind::FillNames => "These contacts have no name. Ticked ones are named after their company, email address or phone number.",
            Kind::TidyBusiness => "Business names, departments, job titles and names with words written together, LikeThis. Ticked ones get their spaces. Where a word begins is a guess from the capitals, so look them over: nothing comes ticked.",
            Kind::TidyNames => "Every contact whose name the fix would change. Joining puts the whole name in the Name field and empties the middle and last; splitting puts it in first, middle and last. Names that repeat the middle and last in the Name field (a leftover from merging) come ticked.",
            Kind::Capitalization => "These names are in all capitals or all small letters. Ticked ones are fixed.",
            Kind::CountryCodes => "These numbers have no country code. Choose the country for all of them, then change it line by line where it differs: pick a country or type a code. Ticked numbers get their code.",
            Kind::SimplifyNumbers => "Ticked contacts keep only the digits and a leading + in their phone numbers.",
            Kind::SearchReplace => "Every occurrence of the text is replaced in the ticked contacts. Upper and lower case matter.",
            Kind::MassDelete => "Tick the contacts to delete.",
            Kind::MassDeleteData => "Choose a kind of data, then tick the contacts to delete it from.",
        }
    }

    fn deletes(self) -> bool {
        matches!(self, Kind::Duplicates | Kind::Similar | Kind::Invalid | Kind::MassDelete | Kind::MassDeleteData)
    }

    fn ticked_in_advance(self) -> bool {
        matches!(self, Kind::Duplicates | Kind::InnerDuplicates | Kind::FillNames | Kind::TidyNames | Kind::Capitalization | Kind::CountryCodes | Kind::SimplifyNumbers | Kind::SearchReplace)
    }
}

/// One line of a step: a contact (or a set of them) and what would happen to it.
#[derive(Default)]
pub struct Proposal {
    /// Country Codes: which of the contact's phone numbers the line is about.
    pub phone: usize,
    /// Country Codes: the code for this number, as typed or picked ("+34"), and its country.
    pub code: String,
    pub country: Option<usize>,
    pub contacts: Vec<usize>,
    /// Merge Contacts: the contacts of the set that stay out of the merge.
    pub left_out: Vec<usize>,
    pub title: String,
    pub detail: String,
    pub ticked: bool,
    /// Lines with the same number belong together; a gap is drawn between sets.
    pub set: usize,
}

impl Proposal {
    /// The contacts of the set that merge, the one that keeps its data first.
    fn merge_set(&self) -> Vec<usize> {
        self.contacts.iter().copied().filter(|index| !self.left_out.contains(index)).collect()
    }

    /// True when ticked with something to do: a set to merge needs two ticked contacts.
    fn counts(&self, kind: Kind) -> bool {
        self.ticked && (kind != Kind::Merging || self.merge_set().len() >= 2)
    }

    /// Ticks or unticks the whole line. A choice of contacts that can merge stays as it is.
    fn tick(&mut self, on: bool, kind: Kind) {
        if !(on && self.counts(kind)) {
            self.left_out.clear();
        }
        self.ticked = on;
    }

    /// Ticks or unticks one contact of a set to merge.
    fn tick_contact(&mut self, index: usize, on: bool) {
        if !self.ticked {
            self.left_out = self.contacts.clone();
        }
        self.left_out.retain(|&out| out != index);
        if !on {
            self.left_out.push(index);
        }
        self.ticked = self.left_out.len() < self.contacts.len();
        if !self.ticked {
            self.left_out.clear();
        }
    }

    /// Puts the contact that keeps its data first.
    fn merge_into(&mut self, index: usize) {
        self.contacts.retain(|&other| other != index);
        self.contacts.insert(0, index);
    }

    /// Names a set to merge after the contact that keeps its data and those merged into it.
    fn describe_set(&mut self, contacts: &[Contact]) {
        let set = self.merge_set();
        let others: Vec<String> = set[1..].iter().map(|&i| shown_name(&contacts[i])).collect();
        self.title = shown_name(&contacts[set[0]]);
        self.detail = match (others.is_empty(), self.left_out.len()) {
            (true, _) => "Only one ticked: nothing to merge".to_string(),
            (false, 0) => format!("+ {}", others.join(", ")),
            (false, out) => format!("+ {} ({out} left out)", others.join(", ")),
        };
    }
}

pub struct Step {
    pub kind: Kind,
    pub proposals: Vec<Proposal>,
    pub pattern: String,
    pub replacement: String,
    pub data: DataType,
    /// Country Codes: the country and code for every line that has none of its own.
    pub country: Option<usize>,
    pub code: String,
    /// Tidy Names: how to fix a redundant name — false joins the whole name into the Name field
    /// (and empties the parts), true splits the Name field into first, middle and last.
    pub split_names: bool,
    /// Tidy Business and Job Names: fix the capitals too.
    pub capitals: bool,
    /// Shows one line at a time, at this place, when set.
    pub one_at_a_time: bool,
    pub at: usize,
    /// Merge Ticked Contacts: the contact the others are merged into; the first ticked one when not set.
    pub target: Option<usize>,
    /// The merged contact shown under the list: in Merge Contacts the line it is for, in Merge by
    /// Hand any value (it shows the ticked contacts merged).
    pub preview: Option<usize>,
    /// Set when the step is part of a wizard run.
    pub wizard: Option<Wizard>,
}

/// One value that tells the contact apart; the rest is in the hover text.
fn one_reach(c: &Contact) -> String {
    c.phones.iter().chain(&c.emails).map(|v| v.value.clone()).find(|v| !v.trim().is_empty()).unwrap_or_default()
}

fn reach(c: &Contact) -> String {
    let values: Vec<&str> = c.phones.iter().chain(&c.emails).map(|v| v.value.as_str()).collect();
    values.join(", ")
}

pub(crate) fn shown_name(c: &Contact) -> String {
    let name = c.name();
    if name.is_empty() {
        "(no name)".to_string()
    } else {
        name
    }
}

impl Step {
    pub fn new(kind: Kind, contacts: &[Contact]) -> Self {
        let mut step = Step { kind, proposals: Vec::new(), pattern: String::new(), replacement: String::new(), data: DataType::Note, country: None, code: String::new(), split_names: false, capitals: false, one_at_a_time: false, at: 0, target: None, preview: None, wizard: None };
        step.refresh(contacts);
        step
    }

    /// Works out the lines again after an Edit or a Delete (`removed`: the place of the deleted
    /// contact), keeping the ticks and choices made on the lines that are still there.
    pub fn refresh_keeping(&mut self, contacts: &[Contact], removed: Option<usize>) {
        let shift = |i: usize| match removed {
            Some(r) if i == r => None,
            Some(r) if i > r => Some(i - 1),
            _ => Some(i),
        };
        // The list of a set stays in view when the contact it was reached by is deleted.
        let stay = removed.filter(|&r| self.kind == Kind::Merging && self.at == r).and_then(|r| {
            let set = &self.proposals.iter().find(|p| p.contacts.contains(&r))?.contacts;
            set.iter().copied().filter(|&i| i != r).min().and_then(shift)
        });
        let old: Vec<Proposal> = std::mem::take(&mut self.proposals)
            .into_iter()
            .filter_map(|mut p| {
                p.contacts = p.contacts.iter().filter_map(|&i| shift(i)).collect();
                p.left_out = p.left_out.iter().filter_map(|&i| shift(i)).collect();
                (!p.contacts.is_empty()).then_some(p)
            })
            .collect();
        self.target = self.target.and_then(shift);
        if let Some(r) = removed {
            if self.one_at_a_time && self.at > r {
                self.at -= 1;
            }
        }
        if let Some(stay) = stay {
            self.at = stay;
        }
        self.refresh(contacts);
        if self.kind == Kind::Merging {
            self.keep_sets(old, contacts);
            return;
        }
        let sorted = |set: &[usize]| {
            let mut set = set.to_vec();
            set.sort_unstable();
            set
        };
        for p in &mut self.proposals {
            if let Some(o) = old.iter().find(|o| sorted(&o.contacts) == sorted(&p.contacts) && o.phone == p.phone) {
                // A text changed in the editor is a new one to look over.
                p.ticked = o.ticked && (self.kind != Kind::TidyBusiness || o.title == p.title);
                if self.kind == Kind::CountryCodes {
                    (p.code, p.country) = (o.code.clone(), o.country);
                }
            } else if let Some(o) = old.iter().find(|o| o.contacts.first() == p.contacts.first() && o.phone == p.phone && self.kind != Kind::TidyBusiness) {
                p.ticked = o.ticked;
            }
        }
    }

    /// Carries the ticks and the contacts chosen to merge into over to the sets as they are now. A
    /// contact that is new in a set waits for its own tick, so nothing unseen gets merged.
    fn keep_sets(&mut self, mut old: Vec<Proposal>, contacts: &[Contact]) {
        // The ticked sets last, so that their choice wins when sets have joined.
        // The preview stays with its set, wherever that is now.
        let previewed = self.preview.and_then(|line| old.get(line)).map(|o| o.contacts.clone());
        self.preview = previewed.and_then(|set| self.proposals.iter().position(|p| p.contacts.iter().any(|i| set.contains(i))));
        old.sort_by_key(|o| o.ticked);
        let chosen: Vec<usize> = old.iter().filter(|o| o.ticked).flat_map(Proposal::merge_set).collect();
        for p in &mut self.proposals {
            for o in &old {
                if let Some(&first) = o.merge_set().first().filter(|first| p.contacts.contains(first)) {
                    p.merge_into(first);
                }
            }
            p.ticked = p.contacts.iter().any(|i| chosen.contains(i));
            if p.ticked {
                p.left_out = p.contacts.iter().copied().filter(|i| !chosen.contains(i)).collect();
            }
            p.describe_set(contacts);
        }
    }

    /// Works out the lines again, from the contacts as they are now.
    pub fn refresh(&mut self, contacts: &[Contact]) {
        let ticked = self.kind.ticked_in_advance();
        let one = |index: usize, detail: String| Proposal { contacts: vec![index], title: shown_name(&contacts[index]), detail, ticked, ..Proposal::default() };
        let each = |change: &dyn Fn(&Contact) -> Option<String>| -> Vec<Proposal> {
            contacts.iter().enumerate().filter_map(|(index, c)| change(c).map(|detail| one(index, detail))).collect()
        };
        let capitals = self.capitals;
        self.proposals = match self.kind {
            Kind::Duplicates => optimize::duplicate_groups(contacts)
                .into_iter()
                .map(|group| Proposal { title: shown_name(&contacts[group[0]]), detail: format!("× {}", group.len()), contacts: group, ticked, ..Proposal::default() })
                .collect(),
            Kind::InnerDuplicates => each(&|c| {
                let repeated = optimize::remove_inner_duplicates(&mut c.clone());
                (repeated > 0).then(|| count(repeated, "repeated value"))
            }),
            Kind::Similar => optimize::similar_groups(contacts)
                .iter()
                .enumerate()
                .flat_map(|(set, group)| group.iter().map(move |&index| (set, index)))
                .map(|(set, index)| Proposal { set, ..one(index, one_reach(&contacts[index])) })
                .collect(),
            Kind::Merging => optimize::similar_groups(contacts)
                .into_iter()
                .map(|group| {
                    let mut set = Proposal { contacts: group, ticked, ..Proposal::default() };
                    set.describe_set(contacts);
                    set
                })
                .collect(),
            Kind::ManualMerging | Kind::MassDelete => each(&|c| Some(one_reach(c))),
            Kind::Invalid => each(&|c| optimize::is_invalid(c).then(|| reach(c))),
            Kind::Missing => each(&|c| {
                optimize::is_missing_information(c).then(|| if c.has_name() { "no phone number or email address" } else { "no name" }.to_string())
            }),
            Kind::FillNames => each(&|c| {
                let mut named = c.clone();
                optimize::fill_empty_name(&mut named).then(|| format!("→ {}", named.display_name))
            }),
            Kind::TidyBusiness => contacts
                .iter()
                .enumerate()
                .flat_map(|(index, c)| names::Label::ALL.into_iter().enumerate().filter_map(move |(field, label)| label.tidy(&mut c.clone(), capitals).map(|texts| (index, field, label, texts))))
                .map(|(index, field, label, (before, after))| Proposal { contacts: vec![index], phone: field, title: before, detail: format!("→ {after} ({})", label.word()), ..Proposal::default() })
                .collect(),
            Kind::TidyNames => {
                let split = self.split_names;
                contacts
                    .iter()
                    .enumerate()
                    .filter_map(|(index, c)| c.tidied_name(split).map(|parts| (index, c, parts)))
                    .map(|(index, c, (first, middle, last))| {
                        let detail = if split {
                            let parts: Vec<&str> = [first.as_str(), middle.as_str(), last.as_str()].into_iter().filter(|p| !p.is_empty()).collect();
                            format!("→ {}", parts.join(" · "))
                        } else {
                            format!("→ “{first}”")
                        };
                        // The name fields as they are now, each on its own: "Grace · Hopper".
                        let title = [c.first.trim(), c.middle.trim(), c.last.trim()].into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" · ");
                        // The merge artefacts are sure fixes; any other name waits for a tick.
                        Proposal { contacts: vec![index], title, detail, ticked: c.has_redundant_name(), ..Proposal::default() }
                    })
                    .collect()
            }
            Kind::Capitalization => each(&|c| {
                let mut fixed = c.clone();
                optimize::capitalize_contact(&mut fixed).then(|| format!("→ {}", fixed.name()))
            }),
            Kind::CountryCodes => contacts
                .iter()
                .enumerate()
                .flat_map(|(index, c)| c.phones.iter().enumerate().filter(|(_, p)| countries::lacks_country_code(&p.value)).map(move |(phone, p)| (index, phone, p.value.clone())))
                .map(|(index, phone, number)| Proposal { phone, code: self.code.clone(), country: self.country, ..one(index, number) })
                .collect(),
            Kind::SimplifyNumbers => each(&|c| {
                let mut simple = c.clone();
                (optimize::simplify_numbers(&mut simple) > 0).then(|| format!("→ {}", DataType::Phones.summary(&simple)))
            }),
            Kind::SearchReplace => each(&|c| {
                let found = optimize::count_text(c, &self.pattern);
                (found > 0).then(|| count(found, "occurrence"))
            }),
            Kind::MassDeleteData => each(&|c| Some(self.data.summary(c)).filter(|summary| !summary.is_empty())),
        };
    }

    fn ticked(&self) -> usize {
        self.proposals.iter().filter(|p| p.counts(self.kind)).count()
    }

    fn ready(&self) -> bool {
        match self.kind {
            Kind::ManualMerging => self.ticked() >= 2,
            Kind::CountryCodes => self.proposals.iter().any(|p| p.ticked && !p.code.trim_start_matches('+').is_empty()),
            Kind::Missing => false,
            _ => self.ticked() > 0,
        }
    }

    /// The contacts the preview merges, the one they go into first; None when no preview is shown.
    fn preview_set(&self, contacts: &[Contact]) -> Option<Vec<usize>> {
        self.preview?;
        let set = match self.kind {
            Kind::Merging => {
                let line = self.proposals.get(self.preview?)?;
                // On its own, a set shows its ticks: the preview is of those alone.
                if self.one_at_a_time && !line.counts(self.kind) {
                    return None;
                }
                line.merge_set()
            }
            Kind::ManualMerging => {
                let mut set: Vec<usize> = self.proposals.iter().filter(|p| p.ticked).map(|p| p.contacts[0]).collect();
                if let Some(at) = self.target.and_then(|target| set.iter().position(|&index| index == target)) {
                    set.swap(0, at);
                }
                set
            }
            _ => return None,
        };
        (set.len() >= 2 && set.iter().all(|&index| index < contacts.len())).then_some(set)
    }

    fn button(&self) -> String {
        let n = self.ticked();
        if n == 0 {
            return match self.kind {
                Kind::Duplicates => "Delete Duplicates",
                Kind::Similar | Kind::Invalid | Kind::MassDelete => "Delete Contacts",
                Kind::MassDeleteData => "Delete Data",
                Kind::Merging | Kind::ManualMerging => "Merge",
                Kind::SearchReplace => "Replace",
                Kind::CountryCodes => "Add Codes",
                _ => "Fix Contacts",
            }
            .to_string();
        }
        match self.kind {
            Kind::Duplicates => format!("Delete {}", count(self.proposals.iter().filter(|p| p.ticked).map(|p| p.contacts.len() - 1).sum(), "Duplicate")),
            Kind::Similar | Kind::Invalid | Kind::MassDelete => format!("Delete {}", count(n, "Contact")),
            Kind::MassDeleteData => format!("Delete {}", self.data.label()),
            Kind::Merging | Kind::ManualMerging => "Merge".to_string(),
            Kind::SearchReplace => "Replace".to_string(),
            Kind::CountryCodes => format!("Add {}", count(self.proposals.iter().filter(|p| p.ticked && !p.code.trim_start_matches('+').is_empty()).count(), "Code")),
            Kind::TidyBusiness => format!("Fix {}", count(n, "Text")),
            _ => format!("Fix {}", count(n, "Contact")),
        }
    }

    /// Carries out the ticked lines; returns what to say in the status bar.
    pub fn apply(&self, contacts: &mut Vec<Contact>) -> String {
        let ticked: Vec<&Proposal> = self.proposals.iter().filter(|p| p.counts(self.kind)).collect();
        let mut doomed: Vec<usize> = Vec::new();
        let mut merge = |contacts: &mut Vec<Contact>, set: &[usize]| {
            for &other in &set[1..] {
                let other_contact = contacts[other].clone();
                optimize::merge(&mut contacts[set[0]], &other_contact);
                doomed.push(other);
            }
        };
        let mut changed = 0;
        let message = match self.kind {
            Kind::Missing => String::new(),
            Kind::Duplicates => {
                doomed = ticked.iter().flat_map(|p| p.contacts[1..].iter().copied()).collect();
                format!("Deleted {}.", count(doomed.len(), "duplicate"))
            }
            Kind::Similar | Kind::Invalid | Kind::MassDelete => {
                let all: Vec<usize> = ticked.iter().map(|p| p.contacts[0]).collect();
                let message = format!("Deleted {}.", count(all.len(), "contact"));
                doomed = all;
                message
            }
            Kind::Merging => {
                for proposal in &ticked {
                    merge(contacts, &proposal.merge_set());
                }
                format!("Merged {} into {}.", count(doomed.len() + ticked.len(), "contact"), ticked.len())
            }
            Kind::ManualMerging => {
                let mut set: Vec<usize> = ticked.iter().map(|p| p.contacts[0]).collect();
                if let Some(at) = self.target.and_then(|target| set.iter().position(|&index| index == target)) {
                    set.swap(0, at);
                }
                merge(contacts, &set);
                format!("Merged {} into 1.", count(set.len(), "contact"))
            }
            Kind::CountryCodes => {
                for proposal in &ticked {
                    let country = proposal.country.map(|at| &COUNTRIES[at]).or_else(|| countries::by_code(&proposal.code));
                    let Some(phone) = contacts[proposal.contacts[0]].phones.get_mut(proposal.phone) else { continue };
                    if let Some(number) = countries::with_country_code(&phone.value, &proposal.code, country) {
                        phone.value = number;
                        changed += 1;
                    }
                }
                format!("Added a country code to {}.", count(changed, "number"))
            }
            _ => {
                for proposal in &ticked {
                    let c = &mut contacts[proposal.contacts[0]];
                    changed += 1;
                    match self.kind {
                        Kind::InnerDuplicates => drop(optimize::remove_inner_duplicates(c)),
                        Kind::FillNames => drop(optimize::fill_empty_name(c)),
                        Kind::TidyBusiness => drop(names::Label::ALL[proposal.phone].tidy(c, self.capitals)),
                        Kind::TidyNames => drop(c.tidy_name(self.split_names)),
                        Kind::Capitalization => drop(optimize::capitalize_contact(c)),
                        Kind::SimplifyNumbers => drop(optimize::simplify_numbers(c)),
                        Kind::SearchReplace => drop(optimize::replace_text(c, &self.pattern, &self.replacement)),
                        Kind::MassDeleteData => self.data.clear(c),
                        _ => {}
                    }
                }
                format!("Changed {}.", count(changed, if self.kind == Kind::TidyBusiness { "text" } else { "contact" }))
            }
        };
        doomed.sort_unstable();
        doomed.dedup();
        for index in doomed.into_iter().rev() {
            contacts.remove(index);
        }
        message
    }

    /// Draws the step; returns the dialog to show next.
    pub fn show(mut self, ui: &mut egui::Ui, state: &mut AppState) -> Dialog {
        let pictures = state.pictures.clone();
        let Some(book) = state.books.get_mut(state.current) else { return Dialog::None };
        let in_wizard = self.wizard.is_some();
        let (mut apply, mut close, mut back, mut skip, mut edit, mut delete) = (false, false, false, false, None, None);
        let closed = pane(ui, "step", |ui| {
            // In a low window the title stands beside the way back, as in Check Numbers.
            let small = self.wizard.is_none() && ui.available_height() < 460.0;
            if let Some(wizard) = &self.wizard {
                progress(ui, Some(wizard.at), wizard.kinds.len());
                ui.add_space(8.0);
                ui.label(RichText::new(format!("STEP {} OF {}", wizard.at + 1, wizard.kinds.len())).small().weak());
            } else {
                ui.horizontal(|ui| {
                    back = ui.add(Button::new("‹ Toolbox")).on_hover_text("Back to the list of tools").clicked();
                    if small {
                        ui.label(RichText::new(self.kind.title()).size(17.0).variation("wght", 600.0).strong());
                    }
                });
                if !small {
                    ui.add_space(4.0);
                }
            }
            let title = RichText::new(self.kind.title()).size(17.0).variation("wght", 600.0).strong();
            if !small {
                ui.label(title);
            }
            let description = if self.kind == Kind::Merging && self.one_at_a_time {
                "Ticked contacts of a set become one: the one marked Into keeps its data and gains what the others have."
            } else {
                self.kind.description()
            };
            if small {
                ui.add(Label::new(RichText::new(description).small().weak()).truncate());
            } else {
                ui.label(RichText::new(description).weak());
                ui.add_space(6.0);
            }

            let mut again = false;
            if self.kind == Kind::SearchReplace {
                ui.horizontal(|ui| {
                    let label = ui.label("Find");
                    again |= ui.add(TextEdit::singleline(&mut self.pattern).desired_width(170.0)).labelled_by(label.id).on_hover_text("The text to look for in every contact").changed();
                    let label = ui.label("Replace with");
                    ui.add(TextEdit::singleline(&mut self.replacement).desired_width(170.0)).labelled_by(label.id).on_hover_text("What takes its place; empty removes the text");
                });
            }
            if self.kind == Kind::MassDeleteData {
                ui.horizontal(|ui| {
                    ui.label("Data to delete");
                    let before = self.data;
                    let combo = egui::ComboBox::from_id_salt("data").selected_text(self.data.label()).show_ui(ui, |ui| {
                        for data in DataType::ALL {
                            ui.selectable_value(&mut self.data, data, data.label());
                        }
                    });
                    combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, format!("Data to delete: {}", self.data.label())));
                    combo.response.on_hover_text("The kind of data to take out of the ticked contacts");
                    again |= before != self.data;
                });
            }
            if self.kind == Kind::TidyBusiness {
                ui.horizontal(|ui| {
                    ui.label("Fix");
                    let before = self.capitals;
                    let label = |capitals: bool| if capitals { "Spaces and capitals" } else { "Spaces between words" };
                    let combo = egui::ComboBox::from_id_salt("tidy business").selected_text(label(self.capitals)).width(220.0).show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.capitals, false, label(false));
                        ui.selectable_value(&mut self.capitals, true, label(true));
                    });
                    combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, format!("Fix: {}", label(self.capitals))));
                    combo.response.on_hover_text("Also turn business, department and job names in all capitals or all small letters into ordinary ones");
                    again |= before != self.capitals;
                });
            }
            if self.kind == Kind::TidyNames {
                ui.horizontal(|ui| {
                    ui.label("Fix by");
                    let before = self.split_names;
                    let label = |split: bool| if split { "Splitting the Name into parts" } else { "Joining the whole name into the Name field" };
                    let combo = egui::ComboBox::from_id_salt("tidy").selected_text(label(self.split_names)).width(220.0).show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.split_names, false, label(false));
                        ui.selectable_value(&mut self.split_names, true, label(true));
                    });
                    combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, format!("Fix by: {}", label(self.split_names))));
                    combo.response.on_hover_text("Join first, middle and last into the Name field, or split the whole name into first, middle and last");
                    again |= before != self.split_names;
                });
            }
            if again {
                self.refresh(&book.contacts);
            }
            if self.kind == Kind::CountryCodes {
                let (old_code, old_country) = (self.code.clone(), self.country);
                ui.horizontal(|ui| {
                    ui.label("Country for all");
                    country_picker(ui, "all", &mut self.country, &mut self.code);
                });
                if (old_code.as_str(), old_country) != (self.code.as_str(), self.country) {
                    // Lines that followed the old choice follow the new one; lines changed by hand stay.
                    for line in self.proposals.iter_mut().filter(|p| p.code == old_code && p.country == old_country) {
                        (line.code, line.country) = (self.code.clone(), self.country);
                    }
                }
            }
            let kind = self.kind;

            let ticks = self.kind != Kind::Missing;
            ui.horizontal(|ui| {
                let found = self.proposals.len();
                let text = if !ticks {
                    count(found, "contact")
                } else {
                    format!("{} of {} selected", self.ticked(), found)
                };
                ui.label(RichText::new(text).small().weak());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !book.contacts.is_empty() {
                        let label = if self.one_at_a_time { "Show the List" } else { "One at a Time" };
                        if button(ui, label).on_hover_text("Go through every contact one by one, or see the list of what the step found").clicked() {
                            self.one_at_a_time = !self.one_at_a_time;
                            self.at = 0;
                        }
                    }
                    if ticks && found > 0 {
                        if button(ui, "Deselect All").on_hover_text("Untick every line").clicked() {
                            self.proposals.iter_mut().for_each(|p| p.tick(false, kind));
                        }
                        if button(ui, "Select All").on_hover_text("Tick every line").clicked() {
                            self.proposals.iter_mut().for_each(|p| p.tick(true, kind));
                        }
                    }
                });
            });
            ui.separator();
            // All of it scrolls when the window is too short, so the footer always keeps its place.
            let body = (ui.available_height() - FOOTER - ui.spacing().item_spacing.y).max(0.0);
            // Low: a set's preview takes the place of its list, so it is in sight at once.
            let low = body < 260.0;
            list(ui, body, |ui| {
                if kind == Kind::ManualMerging && self.ticked() >= 2 {
                    let chosen: Vec<usize> = self.proposals.iter().filter(|p| p.ticked).map(|p| p.contacts[0]).collect();
                    let mut target = self.target.filter(|t| chosen.contains(t)).unwrap_or(chosen[0]);
                    ui.horizontal(|ui| {
                        ui.label("Merge into");
                        let name = shown_name(&book.contacts[target]);
                        let combo = egui::ComboBox::from_id_salt("target").selected_text(name.as_str()).width(260.0).show_ui(ui, |ui| {
                            for &index in &chosen {
                                ui.selectable_value(&mut target, index, format!("{} — {}", shown_name(&book.contacts[index]), reach(&book.contacts[index])));
                            }
                        });
                        combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, format!("Merge into: {name}")));
                        combo.response.on_hover_text("The contact that keeps its data and gains what the others have");
                        let mut on = self.preview.is_some();
                        if preview_button(ui, &mut on) {
                            self.preview = on.then_some(0);
                        }
                    });
                    self.target = Some(target);
                }
                let len = self.proposals.len();
                let total = book.contacts.len();
                if self.one_at_a_time && total > 0 {
                    // Every contact in turn, with whatever lines of the step are about it.
                    self.at = self.at.min(total - 1);
                    let at = self.at;
                    let mut go = 0i64;
                    let c = &book.contacts[at];
                    let lines: Vec<usize> = (0..len).filter(|&line| self.proposals[line].contacts.contains(&at)).collect();
                    // A set to merge is a list of its contacts, each with its own details and buttons.
                    let set = lines.first().copied().filter(|_| kind == Kind::Merging);
                    if !low {
                        ui.add_space(4.0);
                    }
                    if !low {
                        group_header(ui, &format!("CONTACT {} OF {total}", at + 1));
                    }
                    if set.is_none() {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(shown_name(c)).size(16.0).strong());
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if delete_button(ui).on_hover_text("Delete this contact, after asking, then come back here").clicked() {
                                    delete = Some(at);
                                }
                                if button(ui, "Edit").on_hover_text("Open this contact in the editor, then come back here").clicked() {
                                    edit = Some(at);
                                }
                            });
                        });
                    }
                    let work: Vec<&str> = [c.title.as_str(), c.company.as_str()].into_iter().filter(|t| !t.is_empty()).collect();
                    let facts: Vec<String> = [reach(c), work.join(", "), c.addresses.first().map(|a| a.one_line()).unwrap_or_default()].into_iter().filter(|f| !f.is_empty()).collect();
                    if !facts.is_empty() && set.is_none() {
                        ui.add(Label::new(RichText::new(facts.join("  ·  ")).weak()).wrap());
                    }
                    ui.add_space(6.0);
                    if lines.is_empty() {
                        ui.label(RichText::new("Nothing for this step in this contact.").weak());
                    }
                    if let Some(line) = set {
                        let room = body - ui.min_rect().height() - if low { 40.0 } else { NAVIGATION } - if !low && self.preview == Some(line) && self.preview_set(&book.contacts).is_some() { PREVIEW_HEIGHT + 40.0 } else { 0.0 };
                        let mut on = self.preview == Some(line);
                        let only = low && on;
                        set_list(ui, &mut self.proposals[line], &book.contacts, at, room, &mut edit, &mut delete, &mut on, only);
                        self.preview = on.then_some(line);
                    }
                    for &line in lines.iter().filter(|_| set.is_none()) {
                        let proposal = &mut self.proposals[line];
                        let mut on = self.preview == Some(line);
                        ui.push_id(line, |ui| {
                            ui.horizontal(|ui| {
                                if ticks {
                                    crate::ui::checkbox(ui, &mut proposal.ticked, proposal.title.as_str(), false);
                                } else {
                                    ui.label(proposal.title.as_str());
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| line_controls(ui, kind, proposal, &book.contacts, &mut edit, &mut delete, &mut on, false, true));
                            });
                        });
                        if on != (self.preview == Some(line)) {
                            self.preview = on.then_some(line);
                        }
                    }
                    let found_after = (at + 1..total).find(|i| self.proposals.iter().enumerate().any(|(line, p)| p.contacts.contains(i) && set != Some(line)));
                    ui.add_space(if low { 2.0 } else { 8.0 });
                    ui.horizontal(|ui| {
                        if ui.add_enabled(at > 0, Button::new("Previous")).on_hover_text("Back to the contact before").clicked() {
                            go = -1;
                        }
                        if ui.add_enabled(found_after.is_some(), Button::new("Next Found")).on_hover_text("Skip to the next contact the step found something in").clicked() {
                            go = found_after.map_or(0, |i| (i - at) as i64);
                        }
                        if low {
                            ui.label(RichText::new(format!("Contact {} of {total}", at + 1)).small().weak());
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ticks && !lines.is_empty() {
                                if ui.button("Select").on_hover_text("Tick this contact's lines and go on").clicked() {
                                    lines.iter().for_each(|&line| self.proposals[line].tick(true, kind));
                                    go = 1;
                                }
                                if ui.button("Leave").on_hover_text("Untick this contact's lines and go on").clicked() {
                                    lines.iter().for_each(|&line| self.proposals[line].tick(false, kind));
                                    go = 1;
                                }
                                let parts: usize = lines.iter().map(|&line| self.proposals[line].left_out.len()).sum();
                                let on = lines.iter().filter(|&&line| self.proposals[line].ticked).count();
                                let state = if on == lines.len() && parts == 0 { "selected" } else if on == 0 { "not selected" } else { "partly selected" };
                                ui.label(RichText::new(state).small().weak());
                            } else if ui.button("Next").on_hover_text("Go on to the next contact").clicked() {
                                go = 1;
                            }
                        });
                    });
                    if go > 0 && at + 1 == total {
                        // The last contact: back to the list, to look it over and press the step's button.
                        self.one_at_a_time = false;
                    } else {
                        self.at = (at as i64 + go).clamp(0, total as i64 - 1) as usize;
                    }
                } else {
                    // The list as tall as its lines (room for "Nothing found" when it has none), up to the
                    // room left above the preview and the footer; the preview follows the last line.
                    let room = body - ui.min_rect().height() - if self.preview_set(&book.contacts).is_some() { PREVIEW_HEIGHT + 40.0 } else { 0.0 };
                    let sets = self.proposals.last().map_or(0, |p| p.set);
                    let height = if len == 0 { 64.0 } else { len as f32 * 32.0 + sets as f32 * 8.0 }.min(room.max(120.0));
                    let mut previewed = self.preview;
                    list(ui, height, |ui| {
                        if self.proposals.is_empty() {
                            ui.add_space(14.0);
                            ui.vertical_centered(|ui| ui.label(RichText::new("Nothing found for this step.").weak()));
                            ui.add_space(14.0);
                        }
                        let mut set = 0;
                        for (line, proposal) in self.proposals.iter_mut().enumerate() {
                            if proposal.set != set {
                                set = proposal.set;
                                ui.separator();
                            }
                            ui.push_id(line, |ui| {
                                ui.horizontal(|ui| {
                                    let face = |ui: &mut egui::Ui, at: usize| {
                                        let c = &book.contacts[at];
                                        crate::editor::circle(ui, &pictures, c, 22.0, &format!("{}, picture or initials", shown_name(c)));
                                    };
                                    let first = proposal.merge_set().first().copied().unwrap_or(proposal.contacts[0]);
                                    if ticks {
                                        let mut tick = proposal.ticked;
                                        let part = proposal.ticked && !proposal.left_out.is_empty();
                                        let box_ = crate::ui::checkbox_with(ui, &mut tick, proposal.title.as_str(), part, |ui| face(ui, first));
                                        if box_.clicked() {
                                            proposal.tick(tick, kind);
                                            if kind == Kind::Merging {
                                                proposal.describe_set(&book.contacts);
                                            }
                                        }
                                    } else {
                                        face(ui, first);
                                        ui.label(proposal.title.as_str());
                                    }
                                    let mut on = previewed == Some(line);
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| line_controls(ui, kind, proposal, &book.contacts, &mut edit, &mut delete, &mut on, true, true));
                                    if on != (previewed == Some(line)) {
                                        previewed = on.then_some(line);
                                    }
                                });
                            });
                        }
                    });
                    self.preview = previewed;
                }
                if kind == Kind::Merging {
                    self.proposals.iter_mut().for_each(|p| p.describe_set(&book.contacts));
                }
                if let Some(set) = self.preview_set(&book.contacts) {
                    // Down to the footer, so a long one shows as much as there is room for.
                    let height = (body - (ui.cursor().top() - ui.min_rect().top()) - 60.0).max(if low { 60.0 } else { PREVIEW_HEIGHT });
                    merged_preview(ui, &book.contacts, &set, height, &pictures);
                }
            });
            footer(ui, |ui| {
                if ticks {
                    let action = if self.kind.deletes() && self.ready() {
                    ui.add(Button::new(RichText::new(self.button()).color(Color32::WHITE)).fill(crate::theme::of(ui).danger_fill).min_size(BUTTON))
                } else {
                    primary(ui, self.ready(), &self.button())
                };
                apply = action.on_hover_text("Do this to the ticked lines. The file changes only when you save.").clicked();
                }
                if in_wizard {
                    let label = if ticks { "Skip" } else { "Next" };
                    skip = button(ui, label).on_hover_text("Go to the next step and leave these contacts as they are").clicked();
                    // Cancel Wizard at the far left, away from the buttons that go on.
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        back = button(ui, "Cancel Wizard").on_hover_text("Stop here and undo everything the wizard changed").clicked();
                    });
                } else {
                    close = button(ui, "Close").on_hover_text("Leave everything as it is (Esc)").clicked();
                }
            });
        });

        if let Some(index) = delete {
            return Dialog::ConfirmDelete(index, Some(Box::new(Dialog::Step(self))));
        }
        if let Some(index) = edit {
            let contact = book.contacts[index].clone();
            return Dialog::Editor(Editor::new(Some(index), contact).returning_to(Dialog::Step(self)));
        }
        if apply || skip {
            let message = if apply {
                book.changed = true;
                state.selected = None;
                state.checked.clear();
                self.apply(&mut book.contacts)
            } else if self.kind == Kind::Missing {
                format!("Looked at {}.", count(self.proposals.len(), "contact"))
            } else {
                "Skipped.".to_string()
            };
            return match self.wizard.take() {
                Some(mut wizard) => {
                    wizard.results.push((self.kind, message));
                    wizard.next(&book.contacts)
                }
                None => {
                    state.status = message;
                    Dialog::None
                }
            };
        }
        if back {
            return match self.wizard.take() {
                Some(wizard) => {
                    book.contacts = wizard.before;
                    state.selected = None;
                    state.checked.clear();
                    state.status = "The wizard's changes were undone.".to_string();
                    Dialog::None
                }
                None => Dialog::Toolbox,
            };
        }
        if !in_wizard && (close || closed) {
            return Dialog::None;
        }
        Dialog::Step(self)
    }
}

/// A run of steps one after another, with the contacts as they were before it began.
pub struct Wizard {
    pub kinds: Vec<Kind>,
    pub at: usize,
    pub before: Vec<Contact>,
    /// What each finished step did, in order.
    pub results: Vec<(Kind, String)>,
}

/// What every line of a step carries besides its tick box: Edit and Delete for its contact, the
/// choice of which contact a set is merged into, the country controls, and what would change.
/// `reversed` is for a right-to-left row, where the first thing added sits at the right edge.
#[allow(clippy::too_many_arguments)]
fn line_controls(ui: &mut egui::Ui, kind: Kind, proposal: &mut Proposal, contacts: &[Contact], edit: &mut Option<usize>, delete: &mut Option<usize>, previewing: &mut bool, contact_buttons: bool, reversed: bool) {
    type Part<'a> = Box<dyn FnMut(&mut egui::Ui, &mut Proposal) + 'a>;
    let mut parts: Vec<Part> = Vec::new();
    parts.push(Box::new(|ui, proposal| {
        if kind == Kind::CountryCodes {
            let country = proposal.country.map(|at| &COUNTRIES[at]).or_else(|| countries::by_code(&proposal.code));
            let result = countries::with_country_code(&proposal.detail, &proposal.code, country).unwrap_or_default();
            ui.add(Label::new(RichText::new(format!("{} → {result}", proposal.detail)).weak()).truncate());
        } else {
            let detail = ui.add(Label::new(RichText::new(proposal.detail.as_str()).weak()).truncate());
            let all = reach(&contacts[proposal.contacts[0]]);
            if matches!(kind, Kind::Similar | Kind::ManualMerging | Kind::MassDelete) && all != proposal.detail {
                detail.on_hover_text(all);
            }
        }
    }));
    if kind == Kind::CountryCodes {
        parts.push(Box::new(|ui, proposal| country_picker(ui, if reversed { "line" } else { "card" }, &mut proposal.country, &mut proposal.code)));
    }
    if kind == Kind::Merging {
        parts.push(Box::new(|ui, proposal| {
            let set = proposal.merge_set();
            let mut keep = set[0];
            let name = shown_name(&contacts[keep]);
            let combo = egui::ComboBox::from_id_salt("keep").selected_text(format!("Into {name}")).width(150.0).show_ui(ui, |ui| {
                for &index in &set {
                    ui.selectable_value(&mut keep, index, format!("{} — {}", shown_name(&contacts[index]), reach(&contacts[index])));
                }
            });
            combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, format!("Merge into: {name}")));
            combo.response.on_hover_text("The contact that keeps its data and gains what the others have");
            if keep != set[0] {
                proposal.merge_into(keep);
                proposal.describe_set(contacts);
            }
        }));
        parts.push(Box::new(|ui, _| {
            preview_button(ui, previewing);
        }));
    }
    if contact_buttons {
        parts.push(Box::new(|ui, proposal| {
            if button(ui, "Edit").on_hover_text("Open this contact in the editor, then come back here").clicked() {
                *edit = Some(proposal.contacts[0]);
            }
        }));
        parts.push(Box::new(|ui, proposal| {
            if delete_button(ui).on_hover_text("Delete this contact, after asking, then come back here").clicked() {
                *delete = Some(proposal.contacts[0]);
            }
        }));
    }
    if reversed {
        parts.reverse();
    }
    for part in &mut parts {
        part(ui, proposal);
    }
}

/// A set to merge on its own: a list of its contacts, in the address book's order. Ticked ones
/// merge; "Into" marks the one that keeps its data. The contact the view is at (`at`) is semibold.
/// Whole rows, at most `room` high but never fewer than one.
#[allow(clippy::too_many_arguments)]
fn set_list(ui: &mut egui::Ui, proposal: &mut Proposal, contacts: &[Contact], at: usize, room: f32, edit: &mut Option<usize>, delete: &mut Option<usize>, previewing: &mut bool, only_header: bool) {
    let mut members = proposal.contacts.clone();
    members.sort_unstable();
    let ticked = if proposal.ticked { proposal.merge_set().len() } else { 0 };
    ui.horizontal(|ui| {
        group_header(ui, &format!("{} SIMILAR CONTACTS", members.len()));
        ui.label(RichText::new(format!("{ticked} of {} ticked", members.len())).small().weak());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.add_enabled_ui(ticked >= 2, |ui| preview_button(ui, previewing)));
    });
    if only_header {
        return;
    }
    let rows = ((room - BUTTON.y - if room < 260.0 { 8.0 } else { 12.0 }) / SET_ROW).floor().max(1.0).min(members.len() as f32);
    let height = rows * SET_ROW;
    list(ui, height, |ui| {
        // Rows touch, every other one on a faint band, as in the Toolbox.
        ui.spacing_mut().item_spacing.y = 0.0;
        for (n, &index) in members.iter().enumerate() {
            let c = &contacts[index];
            let values: Vec<&str> = c.phones.iter().chain(&c.emails).map(|v| v.value.as_str()).filter(|v| !v.is_empty()).collect();
            // One value tells the entries apart; everything else is in the hover text.
            let value = values.first().copied().unwrap_or("no phone number or email address");
            let who = format!("{}, {value}", shown_name(c));
            let mut all: Vec<String> = values.iter().map(|v| v.to_string()).collect();
            all.extend([c.title.clone(), c.company.clone()].into_iter().chain(c.addresses.iter().map(|a| a.one_line())).chain([c.note.clone()]).filter(|t| !t.is_empty()));
            let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), SET_ROW), egui::Sense::hover());
            if n % 2 == 1 {
                ui.painter().rect_filled(rect, 6.0, ui.visuals().faint_bg_color);
            }
            let row = egui::UiBuilder::new().id_salt(("entry", index)).max_rect(rect).layout(Layout::right_to_left(Align::Center));
            ui.scope_builder(row, |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let remove = delete_button(ui).on_hover_text("Delete this contact, after asking, then come back here");
                remove.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Delete {who}")));
                if remove.clicked() {
                    *delete = Some(index);
                }
                let change = button(ui, "Edit").on_hover_text("Open this contact in the editor, then come back here");
                change.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Edit {who}")));
                if change.clicked() {
                    *edit = Some(index);
                }
                let mut on = proposal.ticked && !proposal.left_out.contains(&index);
                let target = on && proposal.merge_set().first() == Some(&index);
                let into = ui.add_enabled_ui(on, |ui| crate::ui::radio(ui, target, "Into")).inner;
                into.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, on, target, format!("Merge into {who}")));
                if into.on_hover_text("The ticked contact that keeps its data and gains what the others have").clicked() {
                    proposal.merge_into(index);
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                    ui.allocate_ui_with_layout(egui::vec2(NAME_COLUMN - 10.0, SET_ROW), Layout::left_to_right(Align::Center), |ui| {
                        ui.set_width(NAME_COLUMN - 10.0);
                        let mut name = RichText::new(shown_name(c));
                        if index == at {
                            name = name.variation("wght", 600.0);
                        }
                        let tick = crate::ui::checkbox(ui, &mut on, name, false);
                        tick.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, format!("Merge {who}")));
                        if tick.on_hover_text("Ticked contacts of the set become one; the others stay as they are").clicked() {
                            proposal.tick_contact(index, on);
                        }
                    });
                    let shown = ui.add(Label::new(RichText::new(value).weak()).truncate());
                    if !all.is_empty() {
                        shown.on_hover_text(all.join("\n"));
                    }
                });
            });
        }
    });
}

/// A country dropdown beside a code field: picking a country fills in its code, typing a code
/// finds its country. Laid out for a right-to-left row when `salt` is "line".
pub fn country_picker(ui: &mut egui::Ui, salt: &str, country: &mut Option<usize>, code: &mut String) {
    let field = |ui: &mut egui::Ui, country: &mut Option<usize>, code: &mut String| {
        let edit = ui.add(TextEdit::singleline(code).hint_text("+code").desired_width(66.0)).on_hover_text("The country code, typed by hand: +34, +1…");
        edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Country code"));
        if edit.changed() {
            *country = countries::by_code(code).and_then(|found| COUNTRIES.iter().position(|c| c.iso == found.iso));
        }
    };
    let dropdown = |ui: &mut egui::Ui, country: &mut Option<usize>, code: &mut String| {
        let shown = country.map_or("Country", |at| COUNTRIES[at].name);
        let before = *country;
        let combo = egui::ComboBox::from_id_salt(("country", salt)).selected_text(shown).width(150.0).height(260.0).show_ui(ui, |ui| {
            for (at, c) in COUNTRIES.iter().enumerate() {
                ui.selectable_value(country, Some(at), format!("{} (+{})", c.name, c.code));
            }
        });
        combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, format!("Country: {shown}")));
        combo.response.on_hover_text("The country whose code goes in front of the number");
        if *country != before {
            if let Some(at) = *country {
                *code = format!("+{}", COUNTRIES[at].code);
            }
        }
    };
    // In a right-to-left row the field goes in first, to end up at the right of the dropdown.
    if salt == "line" {
        field(ui, country, code);
        dropdown(ui, country, code);
    } else {
        dropdown(ui, country, code);
        field(ui, country, code);
    }
}

/// The steps the wizard offers, in the order it runs them.
pub const WIZARD_STEPS: [Kind; 11] = [
    Kind::Duplicates,
    Kind::InnerDuplicates,
    Kind::Similar,
    Kind::Merging,
    Kind::Invalid,
    Kind::Missing,
    Kind::FillNames,
    Kind::TidyNames,
    Kind::Capitalization,
    Kind::CountryCodes,
    Kind::SimplifyNumbers,
];

impl Wizard {
    /// Starts a run of these steps; returns the first dialog.
    pub fn start(kinds: Vec<Kind>, contacts: &[Contact]) -> Dialog {
        Wizard { kinds, at: 0, before: contacts.to_vec(), results: Vec::new() }.open(contacts)
    }

    fn next(mut self, contacts: &[Contact]) -> Dialog {
        self.at += 1;
        self.open(contacts)
    }

    /// Opens the step the run is at, passing over steps that find nothing; the summary after the last.
    fn open(mut self, contacts: &[Contact]) -> Dialog {
        while let Some(&kind) = self.kinds.get(self.at) {
            let mut step = Step::new(kind, contacts);
            if step.proposals.is_empty() {
                self.results.push((kind, "Nothing found.".to_string()));
                self.at += 1;
                continue;
            }
            step.wizard = Some(self);
            return Dialog::Step(step);
        }
        Dialog::Summary(self)
    }

    /// The summary after the last step; returns the dialog to show next.
    pub fn summary(self, ui: &mut egui::Ui, state: &mut AppState) -> Dialog {
        let Some(book) = state.books.get_mut(state.current) else { return Dialog::None };
        let (mut done, mut undo) = (false, false);
        let closed = pane(ui, "summary", |ui| {
            progress(ui, Some(self.kinds.len()), self.kinds.len());
            ui.add_space(8.0);
            ui.label(RichText::new("Summary").size(17.0).variation("wght", 600.0).strong());
            ui.label(RichText::new(format!("{} before, {} now. The file changes only when you save.", count(self.before.len(), "contact"), book.contacts.len())).weak());
            ui.add_space(8.0);
            list(ui, self.results.len().max(1) as f32 * 32.0 + 4.0, |ui| {
                for (kind, message) in &self.results {
                    ui.horizontal(|ui| {
                        ui.label(kind.title());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(message.as_str()).weak());
                        });
                    });
                }
            });
            footer(ui, |ui| {
                done = primary(ui, true, "Done").on_hover_text("Keep the changes (Esc or Return)").clicked() || (ui.is_enabled() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    undo = button(ui, "Undo All").on_hover_text("Put every contact back as it was before the wizard").clicked();
                });
            });
        });
        if undo {
            book.contacts = self.before;
            state.selected = None;
            state.checked.clear();
            state.status = "The wizard's changes were undone.".to_string();
            Dialog::None
        } else if done || closed {
            state.status = "The wizard is done.".to_string();
            Dialog::None
        } else {
            Dialog::Summary(self)
        }
    }
}

/// The wizard's first page: which steps to run. Returns the dialog to show next.
pub fn choose_steps(mut steps: Vec<(Kind, bool)>, ui: &mut egui::Ui, state: &mut AppState) -> Dialog {
    let (mut start, mut cancel) = (false, false);
    let closed = pane(ui, "wizard", |ui| {
        progress(ui, None, steps.iter().filter(|(_, ticked)| *ticked).count());
        ui.add_space(8.0);
        ui.label(RichText::new("Optimization Wizard").size(17.0).variation("wght", 600.0).strong());
        ui.label(RichText::new("The wizard goes through the steps you tick, one after another. Each step shows what it would change, and you can undo the whole run at the end.").weak());
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let on = steps.iter().filter(|(_, ticked)| *ticked).count();
            ui.label(RichText::new(format!("{on} of {} selected", steps.len())).small().weak());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button(ui, "Deselect All").on_hover_text("Untick every step").clicked() {
                    steps.iter_mut().for_each(|(_, ticked)| *ticked = false);
                }
                if button(ui, "Select All").on_hover_text("Tick every step").clicked() {
                    steps.iter_mut().for_each(|(_, ticked)| *ticked = true);
                }
            });
        });
        ui.separator();
        // Rows touch, every other one on a faint band, as in the Toolbox.
        ui.spacing_mut().item_spacing.y = 0.0;
        for (n, (kind, ticked)) in steps.iter_mut().enumerate() {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), ROW), egui::Sense::hover());
            if n % 2 == 1 {
                ui.painter().rect_filled(rect, 6.0, ui.visuals().faint_bg_color);
            }
            ui.scope_builder(egui::UiBuilder::new().max_rect(rect.shrink2(egui::vec2(10.0, 0.0))).layout(Layout::left_to_right(Align::Center)), |ui| {
                // The name in a column of its own, its line beside it, as in the Toolbox.
                ui.allocate_ui_with_layout(egui::vec2(NAME_COLUMN - 10.0, ROW), Layout::left_to_right(Align::Center), |ui| {
                    ui.set_width(NAME_COLUMN - 10.0);
                    crate::ui::checkbox(ui, ticked, kind.title(), false);
                });
                ui.add(Label::new(RichText::new(kind.short()).weak()).truncate());
            });
        }
        footer(ui, |ui| {
            let any = steps.iter().any(|(_, ticked)| *ticked);
            start = primary(ui, any, "Start").on_hover_text("Begin with the first ticked step").clicked();
            cancel = button(ui, "Cancel").on_hover_text("Close the wizard (Esc)").clicked();
        });
    });
    if start {
        let kinds = steps.iter().filter(|(_, ticked)| *ticked).map(|(kind, _)| *kind).collect();
        return match state.books.get(state.current) {
            Some(book) => Wizard::start(kinds, &book.contacts),
            None => Dialog::None,
        };
    }
    if cancel || closed {
        Dialog::None
    } else {
        Dialog::ChooseSteps(steps)
    }
}

/// The height of a row in the Toolbox and in the wizard's list of steps.
const ROW: f32 = 26.0;

/// The height of a row in the list of a set to merge, with room for its buttons.
const SET_ROW: f32 = 32.0;

/// The room Previous, Next Found and the buttons beside them take under a contact.
const NAVIGATION: f32 = 56.0;

/// Where a row's line starts, after the column of names.
const NAME_COLUMN: f32 = 210.0;

/// A group's name over its rows: small capitals in the secondary colour, semibold.
pub(crate) fn group_header(ui: &mut egui::Ui, title: &str) -> egui::Response {
    ui.label(RichText::new(title).small().variation("wght", 600.0).color(ui.visuals().weak_text_color()))
}

/// One tool in the Toolbox: its name, a line about it and "›"; the whole row opens it.
fn tool_row(ui: &mut egui::Ui, title: &str, short: &str, band: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), ROW), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, title));
    let visuals = ui.visuals();
    if response.hovered() {
        ui.painter().rect_filled(rect, 6.0, visuals.widgets.hovered.weak_bg_fill);
    } else if band {
        ui.painter().rect_filled(rect, 6.0, visuals.faint_bg_color);
    }
    let (text, weak) = (visuals.text_color(), visuals.weak_text_color());
    let body = egui::TextStyle::Body.resolve(ui.style());
    let y = rect.center().y;
    // The name in a column of its own, its line beside it, "›" at the right end.
    ui.painter().text(egui::pos2(rect.left() + 10.0, y), egui::Align2::LEFT_CENTER, title, body.clone(), text);
    let line = ui.painter().layout_no_wrap(short.to_string(), body.clone(), weak);
    let room = rect.right() - 36.0 - (rect.left() + NAME_COLUMN);
    if line.size().x <= room {
        ui.painter().galley(egui::pos2(rect.left() + NAME_COLUMN, y - line.size().y / 2.0), line, weak);
    }
    ui.painter().text(egui::pos2(rect.right() - 12.0, y), egui::Align2::RIGHT_CENTER, "›", body, weak);
    response.on_hover_text(short)
}

/// The room a work view's footer takes at the foot of the main area.
pub(crate) const FOOTER: f32 = 52.0;

/// The size of every button in a work view: the footer's, and the Select All row's above a list.
pub(crate) const BUTTON: egui::Vec2 = egui::vec2(80.0, 26.0);

/// A button of the standard work-view size.
pub(crate) fn button(ui: &mut egui::Ui, text: impl Into<egui::WidgetText>) -> egui::Response {
    ui.add(Button::new(text).min_size(BUTTON))
}

/// The button a work view is there for, in the accent colour while it can be pressed.
pub(crate) fn primary(ui: &mut egui::Ui, enabled: bool, text: &str) -> egui::Response {
    let button = if enabled {
        Button::new(RichText::new(text).color(Color32::WHITE)).fill(ui.visuals().selection.bg_fill).stroke(egui::Stroke::NONE)
    } else {
        Button::new(text)
    };
    ui.add_enabled(enabled, button.min_size(BUTTON))
}

/// A row's button that deletes: its word and outline in red, so a list of them doesn't shout.
fn delete_button(ui: &mut egui::Ui) -> egui::Response {
    ui.add(crate::ui::danger_button(ui, "Delete").min_size(BUTTON))
}

/// A work view's footer: a band across the whole main area at its foot, the same height in every
/// view, with a line along its top and the buttons in a row in its middle (laid out right to left).
pub(crate) fn footer(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    // The main area's own edges (the panel's clip), not the margin its content keeps.
    let (area, inner) = (ui.clip_rect(), ui.max_rect());
    let top = inner.bottom() - FOOTER;
    let band = egui::Rect::from_min_max(egui::pos2(area.left(), top), area.max);
    ui.painter().hline(band.x_range(), top, egui::Stroke::new(1.0, crate::theme::of(ui).separator));
    let row = egui::Rect::from_center_size(egui::pos2(inner.center().x, band.center().y), egui::vec2(inner.width(), BUTTON.y));
    ui.scope_builder(egui::UiBuilder::new().max_rect(row).layout(Layout::right_to_left(Align::Center)), add);
}

/// The wizard's strip of steps: those done filled, the current one half, the rest empty.
/// `at` is None before the run starts.
fn progress(ui: &mut egui::Ui, at: Option<usize>, total: usize) {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 6.0), egui::Sense::hover());
    let label = match at {
        None => "Progress: not started".to_string(),
        Some(at) if at >= total => "Progress: every step done".to_string(),
        Some(at) => format!("Progress: step {} of {total}", at + 1),
    };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, true, &label));
    if total == 0 {
        return;
    }
    let gap = 4.0;
    let width = (rect.width() - gap * (total - 1) as f32) / total as f32;
    let accent = ui.visuals().selection.bg_fill;
    let empty = ui.visuals().widgets.inactive.weak_bg_fill;
    for i in 0..total {
        let segment = egui::Rect::from_min_size(rect.min + egui::vec2(i as f32 * (width + gap), 0.0), egui::vec2(width, rect.height()));
        let fill = match at {
            Some(at) if i < at => accent,
            Some(at) if i == at => accent.gamma_multiply(0.45),
            _ => empty,
        };
        ui.painter().rect_filled(segment, 3.0, fill);
    }
}

/// The list of tools; returns the dialog to show next.
pub fn menu(ui: &mut egui::Ui, state: &mut AppState) -> Dialog {
    let mut picked = None;
    let mut view = None;
    let mut close = false;
    let closed = pane(ui, "toolbox", |ui| {
        ui.label(RichText::new("Toolbox").size(17.0).variation("wght", 600.0).strong());
        ui.label(RichText::new("Each cleaning tool shows what it would change before anything happens.").weak());
        ui.add_space(4.0);
        // The tools fill the main area above the footer; the list scrolls when the window is short.
        list(ui, (ui.available_height() - FOOTER).max(160.0), |ui| {
            // Rows touch, as in a list, so every tool fits in an ordinary window.
            ui.spacing_mut().item_spacing.y = 0.0;
            for (at, (title, kinds)) in GROUPS.into_iter().enumerate() {
                // What only looks and records stands above what deletes.
                if at + 1 == GROUPS.len() {
                    ui.add_space(6.0);
                    group_header(ui, "OVERVIEW");
                    ui.add_space(2.0);
                    if tool_row(ui, "Number Types", "See which numbers are mobile, fixed or business lines", false).clicked() {
                        view = Some(false);
                    }
                    if tool_row(ui, "Check Numbers", "Open each number in WhatsApp or Telegram and record the answer", true).clicked() {
                        view = Some(true);
                    }
                }
                ui.add_space(6.0);
                group_header(ui, title);
                ui.add_space(2.0);
                for (n, &kind) in kinds.iter().enumerate() {
                    if tool_row(ui, kind.title(), kind.short(), n % 2 == 1).clicked() {
                        picked = Some(kind);
                    }
                }
            }
        });
        footer(ui, |ui| {
            close = button(ui, "Close").on_hover_text("Close the Toolbox (Esc)").clicked();
        });
    });
    match view {
        Some(true) => return crate::numbers::CheckView::open(state, crate::numbers::From::Toolbox),
        Some(false) => return crate::numbers::TypesView::open(state),
        None => {}
    }
    match picked {
        Some(Kind::Duplicates) => state.duplicates_dialog(),
        Some(kind) => match state.books.get(state.current) {
            Some(book) => Dialog::Step(Step::new(kind, &book.contacts)),
            None => Dialog::None,
        },
        None if close || closed => Dialog::None,
        None => Dialog::Toolbox,
    }
}

/// The height of the merged contact's preview.
const PREVIEW_HEIGHT: f32 = 170.0;

/// The Preview toggle of a merge; true when it was pressed.
fn preview_button(ui: &mut egui::Ui, on: &mut bool) -> bool {
    let pressed = ui.add(Button::new("Preview").min_size(BUTTON).selected(*on)).on_hover_text("Show the contact this merge would make").clicked();
    if pressed {
        *on = !*on;
    }
    pressed
}

/// What merging `set` would make: the first contact with the others' data added. Each value the
/// others bring is marked with a "+" in the accent colour.
fn merged_preview(ui: &mut egui::Ui, contacts: &[Contact], set: &[usize], height: f32, pictures: &crate::ui::Pictures) {
    let primary = &contacts[set[0]];
    let mut merged = primary.clone();
    for &other in &set[1..] {
        optimize::merge(&mut merged, &contacts[other]);
    }
    let accent = ui.visuals().hyperlink_color;
    let value = |text: &str, added: bool| if added { RichText::new(format!("+ {text}")).color(accent) } else { RichText::new(text) };
    let row = |ui: &mut egui::Ui, kind: &str, text: RichText| {
        ui.horizontal_top(|ui| {
            let height = ui.text_style_height(&egui::TextStyle::Body);
            crate::ui::kind_label(ui, if kind.is_empty() { "other" } else { kind }, height);
            ui.add(Label::new(text).wrap());
        });
    };
    let heading = |ui: &mut egui::Ui, title: &str| {
        ui.add_space(6.0);
        ui.label(crate::ui::heading(title));
    };
    let typed = |ui: &mut egui::Ui, title: &str, values: &[hco_core::Typed], before: &[hco_core::Typed]| {
        if values.is_empty() {
            return;
        }
        heading(ui, title);
        for v in values {
            row(ui, &v.kind, value(&v.value, !before.iter().any(|b| b.value == v.value)));
        }
    };
    ui.separator();
    ui.horizontal(|ui| {
        group_header(ui, &format!("MERGED CONTACT, FROM {}", set.len()));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(RichText::new("+ what the others add").small().color(accent)));
    });
    ui.push_id("merged preview", |ui| list(ui, height, |ui| {
        let name = shown_name(&merged);
        ui.horizontal(|ui| {
            crate::editor::circle(ui, pictures, &merged, 40.0, &format!("Picture of {name}"));
            ui.label(value(&name, name != shown_name(primary)).size(16.0).strong());
        });
        let work = |c: &Contact| [c.title.as_str(), c.department.as_str(), c.company.as_str()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
        if !work(&merged).is_empty() {
            ui.label(value(&work(&merged), work(&merged) != work(primary)).weak());
        }
        typed(ui, "PHONE NUMBERS", &merged.phones, &primary.phones);
        typed(ui, "EMAILS", &merged.emails, &primary.emails);
        if !merged.addresses.is_empty() {
            heading(ui, "ADDRESSES");
            for a in &merged.addresses {
                row(ui, &a.kind, value(&a.one_line(), !primary.addresses.iter().any(|b| b.one_line() == a.one_line())));
            }
        }
        typed(ui, "WEBSITES", &merged.websites, &primary.websites);
        let other = [("nickname", &merged.nickname, &primary.nickname), ("birthday", &merged.birthday, &primary.birthday), ("anniversary", &merged.anniversary, &primary.anniversary)];
        let kept: Vec<&String> = merged.groups.iter().filter(|g| primary.groups.contains(g)).collect();
        let added: Vec<&String> = merged.groups.iter().filter(|g| !primary.groups.contains(g)).collect();
        if other.iter().any(|(_, v, _)| !v.is_empty()) || !merged.groups.is_empty() || merged.photo.is_some() {
            heading(ui, "OTHER DETAILS");
            for (kind, now, before) in other {
                if !now.is_empty() {
                    row(ui, kind, value(now, before.is_empty()));
                }
            }
            if !kept.is_empty() {
                row(ui, "groups", value(&kept.iter().map(|g| g.as_str()).collect::<Vec<_>>().join(", "), false));
            }
            if !added.is_empty() {
                row(ui, "groups", value(&added.iter().map(|g| g.as_str()).collect::<Vec<_>>().join(", "), true));
            }
            if merged.photo.is_some() {
                row(ui, "picture", value(if primary.photo.is_some() { "its own" } else { "from another contact" }, primary.photo.is_none()));
            }
        }
        if !merged.note.is_empty() {
            heading(ui, "NOTE");
            match merged.note.strip_prefix(primary.note.as_str()) {
                Some(rest) if !primary.note.is_empty() => {
                    ui.label(primary.note.as_str());
                    if !rest.trim().is_empty() {
                        ui.label(value(rest.trim(), true));
                    }
                }
                _ => {
                    ui.label(value(&merged.note, merged.note != primary.note));
                }
            }
        }
    }));
}

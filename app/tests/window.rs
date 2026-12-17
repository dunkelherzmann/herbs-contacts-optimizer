//! Drives the window without opening one: draws it off screen, clicks through it by its
//! accessibility labels, and saves pictures to `target/pictures/` for a look.

use egui_kittest::{kittest::{NodeT, Queryable}, Harness};
use hco_core::{Address, Contact, Format, Typed};
use herbs_contacts_optimizer::ui::{AppState, Book};
use herbs_contacts_optimizer::AUTHOR;

fn person(name: &str, phone: &str, email: &str) -> Contact {
    let mut c = Contact { display_name: name.into(), ..Contact::default() };
    c.phones.push(Typed::new("mobile", phone));
    c.emails.push(Typed::new("home", email));
    c
}

fn sample() -> Book {
    let mut ana = person("Ana García", "+34 600 111 222", "ana@example.org");
    ana.company = "Acme".into();
    ana.title = "Manager".into();
    ana.phones.push(Typed::new("work", "+34 910 000 000"));
    ana.addresses.push(Address { kind: "home".into(), street: "Calle Mayor 1".into(), city: "Madrid".into(), zip: "28001".into(), country: "Spain".into(), ..Address::default() });
    ana.birthday = "1980-02-03".into();
    ana.groups = vec!["Friends".into(), "Work".into()];
    ana.note = "Met at the conference in Lisbon.".into();
    let contacts = vec![
        ana,
        person("Bob Stone", "555 0100", "bob@example.org"),
        person("Chen Wei", "+86 10 5550 0100", "chen@example.org"),
        person("chen  WEI", "+86 10 55500100", "Chen@example.org"),
        person("Dana Müller", "0170 1234567", "dana@example.org"),
        person("Bob Stone", "555-0100", "bob@example.org"),
    ];
    Book { id: Default::default(), name: "Family.vcf".into(), path: None, format: Format::VCard3, contacts, changed: false }
}

/// What the off-screen pictures are drawn with. egui_kittest takes a software renderer first. Windows' own
/// (d3d10warp.dll) lost its device or crashed with the tests drawing many windows at once on a 24-thread PC, so
/// on Windows a graphics chip goes first, through Direct3D 12 if it can. A PC without one still draws in software.
fn graphics() -> eframe::egui_wgpu::WgpuSetup {
    use eframe::{egui_wgpu::WgpuSetup, wgpu};
    let mut setup = egui_kittest::wgpu::default_wgpu_setup();
    herbs_contacts_optimizer::graphics(&mut setup);
    if let (true, WgpuSetup::CreateNew(new)) = (cfg!(windows), &mut setup) {
        let software = new.native_adapter_selector.take().expect("egui_kittest chooses the adapter");
        new.native_adapter_selector = Some(std::sync::Arc::new(move |adapters, surface| {
            let chips = adapters.iter().filter(|a| a.get_info().device_type != wgpu::DeviceType::Cpu);
            match chips.min_by_key(|a| a.get_info().backend != wgpu::Backend::Dx12) {
                Some(chip) => Ok(chip.clone()),
                None => software(adapters, surface),
            }
        }));
    }
    setup
}

/// A window of the given state, 1000 × 780 points at double sharpness.
fn window<'a>(theme: egui::Theme, prepare: impl Fn(&mut AppState) + 'a) -> Harness<'a, Option<AppState>> {
    Harness::builder().with_size([1000.0, 780.0]).with_pixels_per_point(2.0).with_theme(theme).wgpu_setup(graphics()).build_ui_state(
        move |ui, state: &mut Option<AppState>| {
            state
                .get_or_insert_with(|| {
                    let mut state = AppState::new(ui.ctx());
                    prepare(&mut state);
                    state
                })
                .draw(ui);
        },
        None,
    )
}

fn picture(harness: &mut Harness<'_, Option<AppState>>, name: &str) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/pictures");
    std::fs::create_dir_all(&dir).unwrap();
    harness.render().expect("drawing off screen").save(dir.join(name)).unwrap();
    let list = std::path::Path::new(name).with_extension("controls.json");
    std::fs::write(dir.join(list), controls(harness)).unwrap();
}

/// Every control of the window as JSON, in reading order: role, label, place and size in points, from the
/// accessibility tree. The Designer judges spacing from this, never from the picture.
fn controls<S>(harness: &Harness<'_, S>) -> String {
    let quoted = |t: &str| serde_json::to_string(t).unwrap();
    let mut rows: Vec<(i32, i32, String)> = Vec::new();
    let mut waiting: Vec<_> = harness.root().children().collect();
    while let Some(node) = waiting.pop() {
        waiting.extend(node.children());
        let access = node.accesskit_node();
        // not every node has a place (a group without one): those have nothing to measure
        let Some(rect) = access.bounding_box() else { continue };
        let label = access.label().or_else(|| access.value()).unwrap_or_default();
        let scale = f64::from(harness.ctx.pixels_per_point());
        let (x, y, w, h) = (rect.x0 / scale, rect.y0 / scale, rect.width() / scale, rect.height() / scale);
        if label.is_empty() || ![x, y, w, h].iter().all(|n| n.is_finite()) || w <= 0.0 {
            continue;
        }
        let row = format!(
            "{{\"role\": {}, \"label\": {}, \"x\": {:.1}, \"y\": {:.1}, \"w\": {:.1}, \"h\": {:.1}}}",
            quoted(&format!("{:?}", access.role())), quoted(&label), x, y, w, h
        );
        rows.push((y.round() as i32, x.round() as i32, row));
    }
    rows.sort();
    format!("[\n{}\n]\n", rows.into_iter().map(|r| r.2).collect::<Vec<_>>().join(",\n"))
}

#[test]
fn the_control_list_shows_a_gap_of_four_points_that_is_wrong() {
    let two = |gap: f32| {
        let harness = Harness::new_ui(move |ui| {
            ui.spacing_mut().item_spacing.y = gap;
            let _ = (ui.button("First"), ui.button("Second"));
        });
        let list: serde_json::Value = serde_json::from_str(&controls(&harness)).expect("the list is valid JSON");
        let at = |label: &str, key: &str| list.as_array().unwrap().iter().find(|c| c["label"] == label).expect(label)[key].as_f64().unwrap();
        at("Second", "y") - at("First", "y") - at("First", "h")
    };
    assert!((two(8.0) - 8.0).abs() <= 0.5, "{}", two(8.0));
    assert!((two(4.0) - 4.0).abs() <= 0.5, "{}", two(4.0));
}

#[test]
fn every_picture_has_its_control_list() {
    let mut harness = window(egui::Theme::Light, |state| {
        state.add_book(sample());
        state.picked_books = [0].into();
    });
    harness.run();
    let list: serde_json::Value = serde_json::from_str(&controls(&harness)).expect("the list is valid JSON");
    assert!(list.as_array().unwrap().len() > 20, "{list}");
    assert!(list.as_array().unwrap().iter().any(|c| c["label"].as_str().is_some_and(|l| l.contains("Ana García"))), "{list}");
}

#[test]
fn an_empty_window_invites_to_open_a_file() {
    let mut harness = window(egui::Theme::Light, |_| {});
    harness.run();
    harness.get_by_label("Open a contacts file to begin");
    harness.get_by_label("No address book open");
    picture(&mut harness, "welcome.png");
}

#[test]
fn contacts_are_listed_searched_and_shown() {
    for (theme, file) in [(egui::Theme::Light, "contacts.png"), (egui::Theme::Dark, "contacts-dark.png")] {
        let mut harness = window(theme, |state| {
            state.add_book(sample());
            state.add_book(small("Work.csv", &["Eve"]));
            state.current = 0;
            state.picked_books = [0].into();
            state.selected = Some(0);
        });
        harness.run();
        harness.get_by_label("6 contacts");
        harness.get_by_label("Met at the conference in Lisbon.");
        picture(&mut harness, file);
    }

    let mut harness = window(egui::Theme::Light, |state| {
        state.add_book(sample());
        state.search = "MULLER".into();
    });
    harness.run();
    harness.get_by_label("1 of 6 contacts");
    harness.get_by_label("Dana Müller");
    assert!(harness.query_by_label("Chen Wei").is_none());
}

/// The version the repository gives, worked out here again (`scripts/version.sh`), so About is compared with that and
/// not with itself.
fn repository_version() -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let base = std::fs::read_to_string(root.join("VERSION")).unwrap();
    let git = |a: &[&str]| {
        let out = std::process::Command::new("git").args(a).current_dir(&root).output().ok().filter(|o| o.status.success())?;
        Some(String::from_utf8_lossy(&out.stdout).trim().to_string()).filter(|s| !s.is_empty())
    };
    let count = git(&["log", "-1", "--format=%H", "--", "VERSION"]).and_then(|since| git(&["rev-list", "--count", &format!("{since}..HEAD")]));
    format!("{}.{}", base.trim(), count.unwrap_or_else(|| "0".into()))
}

#[test]
fn about_shows_name_version_and_author() {
    let mut harness = window(egui::Theme::Light, |state| {
        state.add_book(sample());
        state.show_about();
    });
    harness.run();
    harness.get_by_label("Herb's Contacts Optimizer");
    let version = repository_version();
    assert!(harness.query_by_label(&format!("Version {version}")).is_some(), "About doesn't show version {version}");
    harness.get_by_label("Clean up your contacts.");
    harness.get_by_label(format!("By {AUTHOR}").as_str());
    picture(&mut harness, "about.png");

    harness.get_by_label("Close").click();
    harness.run();
    assert!(harness.query_by_label("Clean up your contacts.").is_none());
}

#[test]
fn duplicates_are_found_and_deleted_only_after_a_yes() {
    let mut harness = window(egui::Theme::Light, |state| {
        state.add_book(sample());
        state.find_duplicates();
    });
    harness.run();
    harness.get_by_label("2 duplicates found");
    picture(&mut harness, "duplicates.png");

    harness.get_by_label("Cancel").click();
    harness.run();
    assert_eq!(harness.state().as_ref().unwrap().books[0].contacts.len(), 6);

    harness.state_mut().as_mut().unwrap().find_duplicates();
    harness.run();
    harness.get_by_label("Delete Duplicates").click();
    harness.run();
    let state = harness.state().as_ref().unwrap();
    assert_eq!(state.books[0].contacts.len(), 4);
    assert!(state.books[0].changed);
    harness.get_by_label("4 contacts, unsaved changes");
    harness.get_by_label("Deleted 2 duplicates.");
}

fn messy() -> Book {
    let mut ana = person("ANA GARCÍA", "+34 (600) 111-222", "ana@example.org");
    ana.phones.push(Typed::new("work", "+34600111222"));
    let mut nameless = Contact::default();
    nameless.emails.push(Typed::new("", "info@acme.example"));
    let mut broken = person("Broken", "n/a", "not-an-address");
    broken.note = "Works at Acme".into();
    let contacts = vec![ana, person("bob stone", "555 0100", "bob@example.org"), person("Stone Bob", "555 0199", "bob@example.org"), nameless, broken];
    Book { id: Default::default(), name: "Messy.vcf".into(), path: None, format: Format::VCard3, contacts, changed: false }
}

fn contacts<'a>(harness: &'a Harness<'_, Option<AppState>>) -> &'a [Contact] {
    &harness.state().as_ref().unwrap().books[0].contacts
}

fn step(kind: herbs_contacts_optimizer::toolbox::Kind) -> Harness<'static, Option<AppState>> {
    let mut harness = window(egui::Theme::Light, move |state| {
        state.add_book(messy());
        state.open_step(kind);
    });
    harness.run();
    harness
}

#[test]
fn the_toolbox_lists_every_tool_and_opens_one() {
    use herbs_contacts_optimizer::toolbox::Kind;
    let mut harness = window(egui::Theme::Light, |state| {
        state.add_book(messy());
        state.open_toolbox();
    });
    harness.run();
    for kind in [Kind::Duplicates, Kind::InnerDuplicates, Kind::Similar, Kind::Merging, Kind::ManualMerging, Kind::Invalid, Kind::Missing, Kind::FillNames, Kind::TidyNames, Kind::TidyBusiness, Kind::Capitalization, Kind::CountryCodes, Kind::SimplifyNumbers, Kind::SearchReplace, Kind::MassDelete, Kind::MassDeleteData] {
        harness.get_by_label(kind.title());
    }
    picture(&mut harness, "toolbox.png");
    harness.get_by_label("Capitalization").click();
    harness.run();
    picture(&mut harness, "step-capitalization.png");
    harness.get_by_label("2 of 2 selected");
}

#[test]
fn repair_steps_change_only_what_is_ticked() {
    use herbs_contacts_optimizer::toolbox::Kind;

    let mut harness = step(Kind::Capitalization);
    harness.get_by_role_and_label(egui::Role::CheckBox, "bob stone").click();
    harness.run();
    harness.get_by_label("Fix 1 Contact").click();
    harness.run();
    assert_eq!(contacts(&harness)[0].display_name, "Ana García");
    assert_eq!(contacts(&harness)[1].display_name, "bob stone");
    harness.get_by_label("Changed 1 contact.");

    let mut harness = step(Kind::InnerDuplicates);
    harness.get_by_label("Fix 1 Contact").click();
    harness.run();
    assert_eq!(contacts(&harness)[0].phones.len(), 1);

    let mut harness = step(Kind::SimplifyNumbers);
    harness.get_by_label("Deselect All").click();
    harness.run();
    harness.get_by_role_and_label(egui::Role::CheckBox, "ANA GARCÍA").click();
    harness.run();
    harness.get_by_label("Fix 1 Contact").click();
    harness.run();
    assert_eq!(contacts(&harness)[0].phones[0].value, "+34600111222");
    assert_eq!(contacts(&harness)[1].phones[0].value, "555 0100");

    let mut harness = step(Kind::FillNames);
    harness.get_by_label("Fix 1 Contact").click();
    harness.run();
    assert_eq!(contacts(&harness)[3].display_name, "info");
}

#[test]
fn deleting_and_merging_steps_wait_for_ticks() {
    use herbs_contacts_optimizer::toolbox::Kind;

    let mut harness = step(Kind::Invalid);
    harness.get_by_label("0 of 1 selected");
    picture(&mut harness, "step-invalid.png");
    harness.get_by_role_and_label(egui::Role::CheckBox, "Broken").click();
    harness.run();
    harness.get_by_label("Delete 1 Contact").click();
    harness.run();
    assert_eq!(contacts(&harness).len(), 4);
    assert!(contacts(&harness).iter().all(|c| c.display_name != "Broken"));

    let mut harness = step(Kind::Merging);
    harness.get_by_role_and_label(egui::Role::CheckBox, "bob stone").click();
    harness.run();
    harness.get_by_label("Merge").click();
    harness.run();
    assert_eq!(contacts(&harness).len(), 4);
    assert_eq!(contacts(&harness)[1].phones.len(), 2);
    assert_eq!(contacts(&harness)[1].emails.len(), 1);

    let mut harness = step(Kind::Missing);
    harness.get_by_label("1 contact");
    harness.get_by_label("no name");
    harness.get_by_label("Edit").click();
    harness.run();
    harness.get_by_label("Edit Contact");
}

#[test]
fn search_and_replace_changes_the_ticked_contacts() {
    use herbs_contacts_optimizer::toolbox::Kind;
    let mut harness = step(Kind::SearchReplace);
    harness.get_by_label("0 of 0 selected");
    type_into(&mut harness, "Find", "Acme");
    type_into(&mut harness, "Replace with", "Apex");
    harness.get_by_label("1 of 1 selected");
    picture(&mut harness, "step-replace.png");
    harness.get_by_label("Replace").click();
    harness.run();
    assert_eq!(contacts(&harness)[4].note, "Works at Apex");
    assert_eq!(contacts(&harness)[3].emails[0].value, "info@acme.example");
}

#[test]
fn a_contact_is_edited_added_and_deleted() {
    let mut harness = window(egui::Theme::Light, |state| {
        state.add_book(sample());
        state.selected = Some(1);
        state.edit_contact(false);
    });
    harness.run();
    picture(&mut harness, "editor.png");
    type_into(&mut harness, "Nickname", "Bobby");
    harness.get_by_label("Save Contact").click();
    harness.run();
    assert_eq!(contacts(&harness)[1].nickname, "Bobby");
    assert!(harness.state().as_ref().unwrap().books[0].changed);

    harness.state_mut().as_mut().unwrap().edit_contact(true);
    harness.run();
    harness.get_by_role_and_label(egui::Role::Label, "New Contact");
    type_into(&mut harness, "First name", "Eve");
    harness.get_by_label("Cancel").click();
    harness.run();
    assert_eq!(contacts(&harness).len(), 6);

    harness.state_mut().as_mut().unwrap().edit_contact(true);
    harness.run();
    type_into(&mut harness, "First name", "Eve");
    harness.get_by_label("Save Contact").click();
    harness.run();
    assert_eq!(contacts(&harness).len(), 7);
    assert_eq!(contacts(&harness)[6].first, "Eve");

    harness.state_mut().as_mut().unwrap().ask_to_delete();
    harness.run();
    harness.get_by_label("Delete this contact?");
    picture(&mut harness, "delete.png");
    harness.get_by_label("Cancel").click();
    harness.run();
    assert_eq!(contacts(&harness).len(), 7);
    harness.state_mut().as_mut().unwrap().ask_to_delete();
    harness.run();
    harness.get_by_label("Delete Contact").click();
    harness.run();
    assert_eq!(contacts(&harness).len(), 6);
    assert!(contacts(&harness).iter().all(|c| c.first != "Eve"));
}

/// A book with one editable contact whose name parts are set.
fn one_name(first: &str, middle: &str, last: &str) -> Book {
    let c = Contact { first: first.into(), middle: middle.into(), last: last.into(), ..Contact::default() };
    Book { id: Default::default(), name: "Names.vcf".into(), path: None, format: Format::VCard3, contacts: vec![c], changed: false }
}

#[test]
fn the_editor_flattens_and_splits_the_name() {
    // Flatten joins the three parts into the Name field and empties the middle and last.
    let mut harness = window(egui::Theme::Light, |state| {
        state.add_book(one_name("Hubert", "Henry", "Harrison"));
        state.selected = Some(0);
        state.edit_contact(false);
    });
    harness.run();
    picture(&mut harness, "editor-name-tools.png");
    harness.get_by_label("Flatten").click();
    harness.run();
    harness.get_by_label("Save Contact").click();
    harness.run();
    let c = &contacts(&harness)[0];
    assert_eq!((c.first.as_str(), c.middle.as_str(), c.last.as_str()), ("Hubert Henry Harrison", "", ""));

    // Split pulls the Name field back into first, middle and last.
    harness.state_mut().as_mut().unwrap().edit_contact(false);
    harness.run();
    harness.get_by_label("Split").click();
    harness.run();
    harness.get_by_label("Save Contact").click();
    harness.run();
    let c = &contacts(&harness)[0];
    assert_eq!((c.first.as_str(), c.middle.as_str(), c.last.as_str()), ("Hubert", "Henry", "Harrison"));
}

/// A book with a merge artefact (the Name field repeats the parts) and a healthy contact.
fn merged_book() -> Book {
    let artefact = Contact { first: "Allan Michael Turing".into(), middle: "Michael".into(), last: "Turing".into(), display_name: "Allan Michael Turing".into(), ..Contact::default() };
    let healthy = Contact { first: "Grace".into(), last: "Hopper".into(), display_name: "Grace Hopper".into(), ..Contact::default() };
    Book { id: Default::default(), name: "Merged.vcf".into(), path: None, format: Format::VCard3, contacts: vec![artefact, healthy], changed: false }
}

#[test]
fn tidy_names_works_on_every_contact() {
    use herbs_contacts_optimizer::toolbox::Kind;

    // Joining lists both contacts; only the merge artefact comes ticked.
    let mut harness = window(egui::Theme::Light, |state| {
        state.add_book(merged_book());
        state.open_step(Kind::TidyNames);
    });
    harness.run();
    picture(&mut harness, "step-tidy-names.png");
    harness.get_by_label("1 of 2 selected");
    harness.get_by_label("→ “Grace Hopper”");
    harness.get_by_label("Select All").click();
    harness.run();
    harness.get_by_label("Fix 2 Contacts").click();
    harness.run();
    let c = &contacts(&harness)[0];
    assert_eq!((c.first.as_str(), c.middle.as_str(), c.last.as_str()), ("Allan Michael Turing", "", ""));
    let c = &contacts(&harness)[1];
    assert_eq!((c.first.as_str(), c.middle.as_str(), c.last.as_str()), ("Grace Hopper", "", ""));

    // Splitting: Grace Hopper's name is already in parts, so only the artefact is left.
    let mut harness = window(egui::Theme::Light, |state| {
        state.add_book(merged_book());
        state.open_step(Kind::TidyNames);
    });
    harness.run();
    harness.get_by_label("Fix by: Joining the whole name into the Name field").click();
    harness.run();
    harness.get_by_label("Splitting the Name into parts").click();
    harness.run();
    harness.get_by_label("1 of 1 selected");
    harness.get_by_label("Fix 1 Contact").click();
    harness.run();
    let c = &contacts(&harness)[0];
    assert_eq!((c.first.as_str(), c.middle.as_str(), c.last.as_str()), ("Allan", "Michael", "Turing"));
}

fn type_into(harness: &mut Harness<'_, Option<AppState>>, label: &str, text: &str) {
    harness.get_by_role_and_label(egui::Role::TextInput, label).focus();
    harness.run();
    harness.get_by_role_and_label(egui::Role::TextInput, label).type_text(text);
    harness.run();
}

/// An empty folder under `target/` for one test's files.
fn scratch(name: &str) -> Scratch {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/test-data").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    Scratch(dir)
}

/// A folder of one test, removed when the test ends, passed or failed.
struct Scratch(std::path::PathBuf);

impl std::ops::Deref for Scratch {
    type Target = std::path::Path;
    fn deref(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_tests_folder_goes_when_the_test_ends_even_if_it_fails() {
    let place = scratch("gone").to_path_buf();
    assert!(!place.exists());
    let failed = std::panic::catch_unwind(|| {
        let dir = scratch("gone");
        std::fs::write(dir.join("a"), "a").unwrap();
        std::panic::resume_unwind(Box::new(()));
    });
    assert!(failed.is_err() && !place.exists());
}

#[test]
fn saving_writes_an_optimized_copy_and_restore_brings_it_back() {
    let dir = scratch("save");
    let file = dir.join("People.vcf");
    let original = "BEGIN:VCARD\r\nVERSION:4.0\r\nFN:Bob Stone\r\nTEL:555 0100\r\nEND:VCARD\r\nBEGIN:VCARD\r\nVERSION:4.0\r\nFN:bob stone\r\nTEL:555-0100\r\nEND:VCARD\r\n";
    std::fs::write(&file, original).unwrap();
    let (data, path) = (dir.join("data"), file.clone());
    let mut harness = window(egui::Theme::Light, move |state| {
        state.data_dir = data.clone();
        state.open_path(path.clone());
        state.find_duplicates();
    });
    harness.run();
    harness.get_by_label("Delete Duplicates").click();
    harness.run();
    assert!(harness.state().as_ref().unwrap().books[0].changed);

    // A file of the user's that happens to share the copy's stem with ".saving" is never written over.
    let theirs = dir.join("People - optimized.saving");
    std::fs::write(&theirs, "mine").unwrap();
    // Save writes a copy beside the file and leaves the file itself alone.
    harness.state_mut().as_mut().unwrap().save();
    harness.run();
    let copy = dir.join("People - optimized.vcf");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), original);
    let saved = std::fs::read_to_string(&copy).unwrap();
    assert!(saved.contains("VERSION:4.0"), "a vCard 4.0 file stays 4.0");
    assert_eq!(hco_core::vcard::parse(&saved).len(), 1);
    let book = &harness.state().as_ref().unwrap().books[0];
    assert!(!book.changed);
    assert_eq!((book.name.as_str(), book.path.as_deref()), ("People - optimized.vcf", Some(copy.as_path())));
    harness.get_by_label("Saved as People - optimized.vcf. People.vcf is left as it was.");
    assert!(!dir.join("data/backups").exists(), "a new copy has nothing to back up");

    // Saving again goes to the copy, which is backed up first.
    harness.state_mut().as_mut().unwrap().books[0].contacts.push(Contact { first: "Ana".into(), ..Contact::default() });
    harness.state_mut().as_mut().unwrap().save();
    harness.run();
    let twice = std::fs::read_to_string(&copy).unwrap();
    assert_eq!(hco_core::vcard::parse(&twice).len(), 2);
    let backups: Vec<_> = std::fs::read_dir(dir.join("data/backups")).unwrap().flatten().collect();
    assert_eq!(backups.len(), 1);
    assert_eq!(std::fs::read_to_string(backups[0].path()).unwrap(), saved);
    assert_eq!(std::fs::read_to_string(&theirs).unwrap(), "mine");
    assert!(!dir.join(".People - optimized.vcf.saving").exists());
    assert_eq!(std::fs::read_dir(&*dir).unwrap().flatten().filter(|e| e.path().is_file()).count(), 3, "the file, its copy and theirs");

    harness.state_mut().as_mut().unwrap().restore_backup();
    harness.run();
    harness.get_by_label("Bring back the backup?");
    harness.get_by_label("Cancel").click();
    harness.run();
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), twice);

    harness.state_mut().as_mut().unwrap().restore_backup();
    harness.run();
    harness.get_by_label("Restore").click();
    harness.run();
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), saved);
    assert_eq!(contacts(&harness).len(), 1);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), original);

    harness.state_mut().as_mut().unwrap().restore_backup();
    harness.run();
    harness.get_by_label("No backup");
}

#[test]
fn a_csv_layout_that_cannot_be_written_is_not_overwritten() {
    let dir = scratch("csv");
    let file = dir.join("Thunderbird.csv");
    let original = "First Name,Last Name,Mobile Number\nAna,García,555 0100\n";
    std::fs::write(&file, original).unwrap();
    let (data, path) = (dir.join("data"), file.clone());
    let mut harness = window(egui::Theme::Light, move |state| {
        state.data_dir = data.clone();
        state.open_path(path.clone());
        state.save();
    });
    harness.run();
    harness.get_by_label("This file can't be saved in its own layout");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), original);
}

#[test]
fn the_wizard_walks_the_steps_and_can_undo_everything() {
    let mut harness = window(egui::Theme::Light, |state| {
        state.add_book(messy());
        state.open_wizard();
    });
    harness.run();
    harness.get_by_label("Optimization Wizard");
    picture(&mut harness, "wizard.png");
    harness.get_by_label("Start").click();
    harness.run();

    // No exact duplicates in this book, so the wizard goes straight to the second step.
    harness.get_by_label("STEP 2 OF 11");
    harness.get_by_label("Inner Duplicates");
    harness.get_by_label("Fix 1 Contact").click();
    harness.run();
    harness.get_by_label("Similar Contacts");
    picture(&mut harness, "wizard-step.png");
    harness.get_by_label("Skip").click();
    harness.run();
    harness.get_by_role_and_label(egui::Role::Label, "Merge Contacts");
    harness.get_by_role_and_label(egui::Role::CheckBox, "bob stone").click();
    harness.run();
    harness.get_by_label("Merge").click();
    harness.run();
    harness.get_by_role_and_label(egui::Role::Label, "Invalid Contacts");
    harness.get_by_label("Skip").click();
    harness.run();
    harness.get_by_role_and_label(egui::Role::Label, "Missing Information");
    harness.get_by_label("Next").click();
    harness.run();
    harness.get_by_label("Fix 1 Contact").click();
    harness.run();
    harness.get_by_role_and_label(egui::Role::Label, "Capitalization");
    harness.get_by_label("Fix 3 Contacts").click();
    harness.run();
    harness.get_by_role_and_label(egui::Role::Label, "Country Codes");
    harness.get_by_label("Skip").click();
    harness.run();
    harness.get_by_role_and_label(egui::Role::Label, "Simplify Numbers");
    harness.get_by_label("Skip").click();
    harness.run();

    harness.get_by_label("Summary");
    harness.get_by_label("5 contacts before, 4 now. The file changes only when you save.");
    // Both the Duplicates and the Tidy Names steps found nothing in this book.
    assert_eq!(harness.get_all_by_label("Nothing found.").count(), 2);
    picture(&mut harness, "wizard-summary.png");
    assert_eq!(contacts(&harness).len(), 4);
    assert_eq!(contacts(&harness)[0].display_name, "Ana García");

    harness.get_by_label("Undo All").click();
    harness.run();
    assert_eq!(contacts(&harness).len(), 5);
    assert_eq!(contacts(&harness)[0].display_name, "ANA GARCÍA");
    harness.get_by_label("The wizard's changes were undone.");
}

fn state<'a>(harness: &'a Harness<'_, Option<AppState>>) -> &'a AppState {
    harness.state().as_ref().unwrap()
}

/// The names in the list, top to bottom, as the window shows them.
fn listed(harness: &Harness<'_, Option<AppState>>) -> Vec<String> {
    let mut rows: Vec<(f32, String)> = harness
        .query_all_by_role(egui::Role::CheckBox)
        .filter_map(|node| {
            let label = node.accesskit_node().label()?;
            Some((node.rect().top(), label.strip_prefix("Tick ")?.to_string()))
        })
        .filter(|(_, name)| name != "all")
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.into_iter().map(|(_, name)| name).collect()
}

#[test]
fn contacts_are_ticked_one_by_one_and_all_at_once() {
    let mut harness = window(egui::Theme::Light, |state| state.add_book(sample()));
    harness.run();
    harness.get_by_label("Tick Dana Müller").click();
    harness.run();
    assert_eq!(state(&harness).checked.iter().copied().collect::<Vec<_>>(), vec![4]);
    harness.get_by_label("6 contacts, 1 ticked");

    harness.get_by_label("Tick all").click();
    harness.run();
    assert_eq!(state(&harness).checked.len(), 6);
    picture(&mut harness, "ticked.png");
    harness.get_by_label("Tick all").click();
    harness.run();
    assert!(state(&harness).checked.is_empty());

    // ⌘A ticks what the search shows; Esc unticks.
    harness.state_mut().as_mut().unwrap().search = "bob".into();
    harness.run();
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness.run();
    let mut ticked: Vec<usize> = state(&harness).checked.iter().copied().collect();
    ticked.sort();
    assert_eq!(ticked, vec![1, 5]);
    harness.key_press(egui::Key::Escape);
    harness.run();
    assert!(state(&harness).checked.is_empty());
}

#[test]
fn the_list_sorts_by_name_last_name_phone_and_e_mail() {
    use herbs_contacts_optimizer::ui::Sort;
    let mut harness = window(egui::Theme::Light, |state| {
        let mut book = sample();
        book.contacts.truncate(3);
        book.contacts.push(Contact { display_name: "Zed Abel".into(), ..Contact::default() });
        state.add_book(book);
    });
    harness.run();
    assert_eq!(listed(&harness), vec!["Ana García", "Bob Stone", "Chen Wei", "Zed Abel"]);

    harness.get_by_label("Name").click();
    harness.run();
    assert_eq!(listed(&harness), vec!["Ana García", "Bob Stone", "Chen Wei", "Zed Abel"]);
    harness.get_by_label("Name ▲").click();
    harness.run();
    assert_eq!(listed(&harness), vec!["Zed Abel", "Chen Wei", "Bob Stone", "Ana García"]);

    harness.state_mut().as_mut().unwrap().sort_by(Sort::LastName);
    harness.run();
    assert_eq!(listed(&harness), vec!["Zed Abel", "Ana García", "Bob Stone", "Chen Wei"]);

    // Contacts without a phone number or an email address go last, whichever way the order runs.
    harness.get_by_label("Phone").click();
    harness.run();
    assert_eq!(listed(&harness), vec!["Ana García", "Chen Wei", "Bob Stone", "Zed Abel"]);
    harness.state_mut().as_mut().unwrap().sort_by(Sort::Email);
    harness.run();
    harness.state_mut().as_mut().unwrap().sort_by(Sort::Email);
    harness.run();
    assert_eq!(listed(&harness), vec!["Chen Wei", "Bob Stone", "Ana García", "Zed Abel"]);
    picture(&mut harness, "sorted.png");
}

#[test]
fn the_keyboard_moves_through_the_list_and_acts_on_the_contact() {
    let mut harness = window(egui::Theme::Light, |state| state.add_book(sample()));
    harness.run();
    for _ in 0..2 {
        harness.key_press(egui::Key::ArrowDown);
        harness.run();
    }
    assert_eq!(state(&harness).selected, Some(1));
    harness.key_press(egui::Key::ArrowUp);
    harness.run();
    harness.key_press(egui::Key::ArrowUp);
    harness.run();
    assert_eq!(state(&harness).selected, Some(0));
    harness.key_press(egui::Key::End);
    harness.run();
    assert_eq!(state(&harness).selected, Some(5));

    harness.key_press(egui::Key::Space);
    harness.run();
    assert!(state(&harness).checked.contains(&5));

    harness.key_press(egui::Key::Enter);
    harness.run();
    harness.get_by_label("Edit Contact");
    // While the editor is open the list keys rest.
    harness.key_press(egui::Key::ArrowUp);
    harness.run();
    assert_eq!(state(&harness).selected, Some(5));
    harness.get_by_label("Cancel").click();
    harness.run();

    // With a contact ticked, Delete is about the ticked ones; without, about the selected one.
    harness.key_press(egui::Key::Backspace);
    harness.run();
    harness.get_by_label("Delete the 1 ticked contact?");
    harness.get_by_label("Cancel").click();
    harness.run();
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.key_press(egui::Key::Backspace);
    harness.run();
    harness.get_by_label("Delete this contact?");
}

fn small(name: &str, people: &[&str]) -> Book {
    let contacts = people.iter().map(|p| person(p, "555 0100", "x@example.org")).collect();
    Book { id: Default::default(), name: name.into(), path: None, format: Format::VCard3, contacts, changed: false }
}

#[test]
fn only_the_ticked_contacts_are_exported() {
    let dir = scratch("export");
    let mut harness = window(egui::Theme::Light, |state| state.add_book(sample()));
    harness.run();
    harness.get_by_label("Tick Ana García").click();
    harness.run();
    harness.get_by_label("Tick Dana Müller").click();
    harness.run();
    let file = dir.join("selection.vcf");
    harness.state_mut().as_mut().unwrap().export_to(&file, Format::VCard3);
    harness.run();
    let names: Vec<String> = hco_core::vcard::parse(&std::fs::read_to_string(&file).unwrap()).iter().map(Contact::name).collect();
    assert_eq!(names, vec!["Ana García", "Dana Müller"]);
    harness.get_by_label_contains("Exported the 2 ticked contacts");

    // With nothing ticked, everything goes.
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.state_mut().as_mut().unwrap().export_to(&file, Format::CsvGoogle);
    assert_eq!(hco_core::csv::parse(&std::fs::read_to_string(&file).unwrap()).unwrap().len(), 6);
}

#[test]
fn several_address_books_are_selected_and_merged_into_one() {
    let mut harness = window(egui::Theme::Light, |state| {
        state.add_book(small("One.vcf", &["Ana"]));
        state.add_book(small("Two.vcf", &["Bob", "Chen"]));
        state.add_book(small("Three.vcf", &["Dana"]));
    });
    harness.run();
    let picked = |harness: &Harness<'_, Option<AppState>>| state(harness).picked_books.iter().copied().collect::<Vec<_>>();
    assert_eq!(picked(&harness), vec![2]);

    // Command-click adds one, Shift-click takes the range, a plain click goes back to one.
    harness.get_by_label("One.vcf").click_modifiers(egui::Modifiers::COMMAND);
    harness.run();
    assert_eq!(picked(&harness), vec![0, 2]);
    harness.get_by_label("Two.vcf").click();
    harness.run();
    assert_eq!(picked(&harness), vec![1]);
    harness.get_by_label("Three.vcf").click_modifiers(egui::Modifiers::SHIFT);
    harness.run();
    assert_eq!(picked(&harness), vec![1, 2]);
    assert!(!harness.get_by_label("Merge Address Books").accesskit_node().is_disabled());

    // ⌘A belongs to the sidebar after a click there, and to the list after a click in the list.
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness.run();
    assert_eq!(picked(&harness), vec![0, 1, 2]);
    assert!(state(&harness).checked.is_empty());
    picture(&mut harness, "books-selected.png");

    harness.get_by_label("Merge Address Books").click();
    harness.run();
    assert_eq!(state(&harness).books.len(), 4);
    let merged = &state(&harness).books[3];
    assert_eq!(merged.contacts.iter().map(Contact::name).collect::<Vec<_>>(), vec!["Ana", "Bob", "Chen", "Dana"]);
    assert!(merged.changed && merged.path.is_none());
    assert_eq!(picked(&harness), vec![3]);
    harness.get_by_label("4 contacts, unsaved changes");

    harness.get_by_label("Tick Bob").click();
    harness.run();
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness.run();
    assert_eq!(state(&harness).checked.len(), 4);
    assert_eq!(picked(&harness), vec![3]);
}

#[test]
fn numbers_without_a_country_code_get_one_per_line() {
    use herbs_contacts_optimizer::toolbox::Kind;
    let mut harness = window(egui::Theme::Light, |state| {
        let mut book = small("Codes.vcf", &[]);
        book.contacts = vec![person("Ana", "600 111 222", "a@example.org"), person("Bob", "0170 1234567", "b@example.org"), person("Chen", "+86 10 5550 0100", "c@example.org"), person("Dana", "112", "d@example.org")];
        state.add_book(book);
        state.open_step(Kind::CountryCodes);
    });
    harness.run();
    // Only the two numbers that can take a code are listed; nothing can be done before a country is chosen.
    harness.get_by_label("2 of 2 selected");
    assert!(harness.query_by_label("Add 2 Codes").is_none());

    // Typing a code for all fills every line and finds the country.
    let all = harness.get_all_by_label("Country code").next().unwrap();
    all.focus();
    harness.run();
    harness.get_all_by_label("Country code").next().unwrap().type_text("+34");
    harness.run();
    assert_eq!(harness.get_all_by_label("Country: Spain").count(), 3);
    harness.get_by_label_contains("600 111 222 → +34 600111222");
    picture(&mut harness, "step-country-codes.png");

    // Bob's number is German: his line gets its own code, typed by hand.
    let lines: Vec<_> = harness.get_all_by_label("Country code").collect();
    let bob = lines.iter().max_by(|a, b| a.rect().top().total_cmp(&b.rect().top())).unwrap();
    bob.focus();
    harness.run();
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness.run();
    let lines: Vec<_> = harness.get_all_by_label("Country code").collect();
    lines.iter().max_by(|a, b| a.rect().top().total_cmp(&b.rect().top())).unwrap().type_text("+49");
    harness.run();
    harness.get_by_label_contains("0170 1234567 → +49 1701234567");

    harness.get_by_label("Add 2 Codes").click();
    harness.run();
    let numbers: Vec<String> = contacts(&harness).iter().map(|c| c.phones[0].value.clone()).collect();
    assert_eq!(numbers, vec!["+34 600111222", "+49 1701234567", "+86 10 5550 0100", "112"]);
    harness.get_by_label("Added a country code to 2 numbers.");
}

#[test]
fn a_contact_is_edited_or_deleted_from_inside_a_step() {
    use herbs_contacts_optimizer::toolbox::Kind;
    let mut harness = step(Kind::Capitalization);
    harness.get_by_label("2 of 2 selected");

    // Delete asks first, and Cancel comes back to the step.
    let delete = |harness: &Harness<'_, Option<AppState>>| harness.get_all_by_label("Delete").min_by(|a, b| a.rect().top().total_cmp(&b.rect().top())).unwrap().click();
    delete(&harness);
    harness.run();
    harness.get_by_label("Delete this contact?");
    harness.get_by_label("Cancel").click();
    harness.run();
    harness.get_by_label("2 of 2 selected");
    assert_eq!(contacts(&harness).len(), 5);

    delete(&harness);
    harness.run();
    harness.get_by_label("Delete Contact").click();
    harness.run();
    assert_eq!(contacts(&harness).len(), 4);
    assert!(contacts(&harness).iter().all(|c| c.display_name != "ANA GARCÍA"));
    harness.get_by_label("1 of 1 selected");

    // Edit opens the editor and comes back to the step, which then finds nothing left to fix.
    harness.get_all_by_label("Edit").next().unwrap().click();
    harness.run();
    harness.get_by_label("Edit Contact");
    harness.get_by_role_and_label(egui::Role::TextInput, "Display name").focus();
    harness.run();
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness.run();
    harness.get_by_role_and_label(egui::Role::TextInput, "Display name").type_text("Bob Stone");
    harness.run();
    harness.get_by_label("Save Contact").click();
    harness.run();
    harness.get_by_role_and_label(egui::Role::Label, "Capitalization");
    harness.get_by_label("Nothing found for this step.");
    assert_eq!(contacts(&harness)[0].display_name, "Bob Stone");
}

#[test]
fn the_contact_to_merge_into_can_be_chosen() {
    use herbs_contacts_optimizer::toolbox::Kind;
    // The suggested set keeps the first contact unless another is chosen.
    let mut harness = step(Kind::Merging);
    harness.get_by_label("Merge into: bob stone").click();
    harness.run();
    harness.get_by_label_contains("Stone Bob — 555 0199").click();
    harness.run();
    harness.get_by_label("Merge into: Stone Bob");
    harness.get_by_role_and_label(egui::Role::CheckBox, "Stone Bob").click();
    harness.run();
    picture(&mut harness, "step-merge-into.png");
    harness.get_by_label("Merge").click();
    harness.run();
    assert_eq!(contacts(&harness).len(), 4);
    assert!(contacts(&harness).iter().any(|c| c.display_name == "Stone Bob" && c.phones.len() == 2));
    assert!(contacts(&harness).iter().all(|c| c.display_name != "bob stone"));

    // Merging by hand: the first ticked contact is the target until another is picked.
    let mut harness = step(Kind::ManualMerging);
    harness.get_by_role_and_label(egui::Role::CheckBox, "ANA GARCÍA").click();
    harness.run();
    harness.get_by_role_and_label(egui::Role::CheckBox, "Broken").click();
    harness.run();
    harness.get_by_label("Merge into: ANA GARCÍA").click();
    harness.run();
    harness.get_by_label_contains("Broken — n/a").click();
    harness.run();
    harness.get_by_label("Merge").click();
    harness.run();
    assert_eq!(contacts(&harness).len(), 4);
    let broken = contacts(&harness).iter().find(|c| c.display_name == "Broken").unwrap();
    assert!(broken.emails.iter().any(|e| e.value == "ana@example.org"));
    assert!(contacts(&harness).iter().all(|c| c.display_name != "ANA GARCÍA"));
}

#[test]
fn a_step_can_go_through_every_contact_one_at_a_time() {
    use herbs_contacts_optimizer::toolbox::Kind;
    // Capitalization finds two of the five contacts; One at a Time shows all five.
    let mut harness = step(Kind::Capitalization);
    harness.get_by_label("One at a Time").click();
    harness.run();
    harness.get_by_label("CONTACT 1 OF 5");
    harness.get_by_label_contains("+34 (600) 111-222, +34600111222, ana@example.org");
    picture(&mut harness, "step-one-at-a-time.png");
    harness.get_by_label("Leave").click();
    harness.run();
    harness.get_by_label("CONTACT 2 OF 5");
    harness.get_by_label("Previous").click();
    harness.run();
    harness.get_by_label("CONTACT 1 OF 5");
    harness.get_by_label("not selected");
    harness.get_by_label("Leave").click();
    harness.run();
    harness.get_by_label("Select").click();
    harness.run();
    // A contact the step has nothing for is shown too, and Next goes on.
    harness.get_by_label("CONTACT 3 OF 5");
    harness.get_by_label("Nothing for this step in this contact.");
    picture(&mut harness, "step-one-at-a-time-nothing.png");
    assert!(harness.query_by_label("Select").is_none());
    for _ in 0..3 {
        harness.get_by_label("Next").click();
        harness.run();
    }
    // After the last contact the list is back, with the choices made.
    harness.get_by_label("1 of 2 selected");
    harness.get_by_label("Fix 1 Contact").click();
    harness.run();
    assert_eq!(contacts(&harness)[0].display_name, "ANA GARCÍA");
    assert_eq!(contacts(&harness)[1].display_name, "Bob Stone");

    // Next Found skips to the next contact the step found something in.
    let mut harness = step(Kind::Invalid);
    harness.get_by_label("One at a Time").click();
    harness.run();
    harness.get_by_label("Next Found").click();
    harness.run();
    harness.get_by_label("CONTACT 5 OF 5");
    harness.get_by_role_and_label(egui::Role::CheckBox, "Broken");
}

#[test]
fn edit_and_delete_keep_the_ticks() {
    use herbs_contacts_optimizer::toolbox::Kind;
    let mut harness = window(egui::Theme::Light, |state| {
        state.add_book(messy());
        state.checked.insert(4);
        state.open_step(Kind::ManualMerging);
    });
    harness.run();
    harness.get_by_role_and_label(egui::Role::CheckBox, "Stone Bob").click();
    harness.run();
    harness.get_by_role_and_label(egui::Role::CheckBox, "Broken").click();
    harness.run();
    harness.get_by_label("2 of 5 selected");

    // Deleting another contact: the ticks stay on their contacts, in the step and in the list.
    harness.query_all_by_label("Delete").next().unwrap().click();
    harness.run();
    harness.get_by_label("Delete Contact").click();
    harness.run();
    harness.get_by_label("2 of 4 selected");
    harness.get_by_label("Merge into: Stone Bob");
    let state = harness.state().as_ref().unwrap();
    assert_eq!(state.checked.iter().copied().collect::<Vec<_>>(), [3], "Broken moved up a place and stays ticked");

    // Editing a contact and saving it comes back with the same ticks.
    harness.query_all_by_label("Edit").nth(1).unwrap().click();
    harness.run();
    harness.get_by_label("Save Contact").click();
    harness.run();
    harness.get_by_label("2 of 4 selected");
    harness.get_by_label("Merge into: Stone Bob");
}

#[test]
fn the_wizard_steps_can_all_be_ticked_or_unticked() {
    let mut harness = window(egui::Theme::Light, |state| {
        state.add_book(messy());
        state.open_wizard();
    });
    harness.run();
    harness.get_by_label("11 of 11 selected");
    harness.get_by_label("Deselect All").click();
    harness.run();
    harness.get_by_label("0 of 11 selected");
    harness.get_by_label("Select All").click();
    harness.run();
    harness.get_by_label("11 of 11 selected");
}

#[test]
fn ticked_contacts_are_changed_and_deleted_together() {
    let mut harness = window(egui::Theme::Light, |state| state.add_book(sample()));
    harness.run();
    harness.get_by_label("Tick Ana García").click();
    harness.run();
    harness.get_by_label("Tick Dana Müller").click();
    harness.run();
    harness.state_mut().as_mut().unwrap().edit_ticked();
    harness.run();
    harness.get_by_label("Edit 2 Contacts");
    type_into(&mut harness, "Company", "Apex");
    type_into(&mut harness, "City", "Lisbon");
    type_into(&mut harness, "Add to group", "Clients");
    type_into(&mut harness, "Remove from group", "work");
    type_into(&mut harness, "Add to the note", "Checked in November.");
    picture(&mut harness, "bulk-edit.png");
    harness.get_by_label("Change 2 Contacts").click();
    harness.run();

    let (ana, bob, dana) = (&contacts(&harness)[0], &contacts(&harness)[1], &contacts(&harness)[4]);
    assert_eq!((ana.company.as_str(), ana.title.as_str()), ("Apex", "Manager"));
    assert_eq!((ana.addresses[0].city.as_str(), ana.addresses[0].street.as_str()), ("Lisbon", "Calle Mayor 1"));
    assert_eq!(ana.groups, vec!["Friends", "Clients"]);
    assert_eq!(ana.note, "Met at the conference in Lisbon.\nChecked in November.");
    assert_eq!((dana.company.as_str(), dana.addresses[0].city.as_str(), dana.note.as_str()), ("Apex", "Lisbon", "Checked in November."));
    assert_eq!(dana.groups, vec!["Clients"]);
    assert!(bob.company.is_empty() && bob.addresses.is_empty());

    // Delete acts on the ticked contacts, after asking.
    harness.key_press(egui::Key::Backspace);
    harness.run();
    harness.get_by_label("Delete the 2 ticked contacts?");
    harness.get_by_label("Cancel").click();
    harness.run();
    assert_eq!(contacts(&harness).len(), 6);
    harness.key_press(egui::Key::Backspace);
    harness.run();
    harness.get_by_label("Delete 2 Contacts").click();
    harness.run();
    assert_eq!(contacts(&harness).iter().map(Contact::name).collect::<Vec<_>>(), vec!["Bob Stone", "Chen Wei", "chen  WEI", "Bob Stone"]);
    assert!(state(&harness).checked.is_empty());
}

fn png(red: u8) -> Vec<u8> {
    let picture = image::RgbaImage::from_pixel(40, 40, image::Rgba([red, 120, 60, 255]));
    let mut bytes = std::io::Cursor::new(Vec::new());
    picture.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

#[test]
fn a_picture_is_shown_added_and_removed() {
    let mut harness = window(egui::Theme::Light, |state| {
        let mut book = sample();
        book.contacts[0].photo = hco_core::Photo::from_bytes(png(200));
        state.add_book(book);
        state.selected = Some(0);
    });
    harness.run();
    harness.get_by_label("Picture of Ana García");
    picture(&mut harness, "picture.png");

    // Bob gets a picture in the editor; a file that is no picture is refused in plain words.
    harness.state_mut().as_mut().unwrap().selected = Some(1);
    harness.state_mut().as_mut().unwrap().edit_contact(false);
    harness.run();
    harness.get_by_label("Add Picture…");
    harness.state_mut().as_mut().unwrap().editor_mut().unwrap().set_picture(b"not a picture".to_vec());
    harness.run();
    harness.get_by_label("This file is not a JPEG, PNG or GIF picture.");
    harness.state_mut().as_mut().unwrap().editor_mut().unwrap().set_picture(png(20));
    harness.run();
    harness.get_by_label("The contact's picture");
    harness.get_by_label("Change Picture…");
    harness.get_by_label("Save Contact").click();
    harness.run();
    assert_eq!(contacts(&harness)[1].photo.as_ref().unwrap().data, png(20));
    harness.get_by_label("Picture of Bob Stone");

    harness.state_mut().as_mut().unwrap().edit_contact(false);
    harness.run();
    harness.get_by_label("Remove Picture").click();
    harness.run();
    harness.get_by_label("Save Contact").click();
    harness.run();
    assert!(contacts(&harness)[1].photo.is_none());
}

#[test]
fn the_appearance_is_chosen_and_remembered() {
    use herbs_contacts_optimizer::ui::Appearance;
    let dir = scratch("appearance");
    let data = dir.to_path_buf();
    let mut harness = window(egui::Theme::Light, move |state| {
        state.data_dir = data.clone();
        state.add_book(sample());
    });
    harness.run();
    assert_eq!(harness.ctx.theme(), egui::Theme::Light);
    harness.state_mut().as_mut().unwrap().set_appearance(Appearance::Dark);
    harness.run();
    assert_eq!(harness.ctx.theme(), egui::Theme::Dark);
    assert_eq!(std::fs::read_to_string(dir.join("settings.txt")).unwrap(), "appearance=dark\nkeep_on_top=0\ncountry=\nsort=0\ndescending=0\nfilters=0\n");
    picture(&mut harness, "appearance-dark.png");

    // The next start reads the choice back.
    let data = dir.to_path_buf();
    let mut harness = window(egui::Theme::Light, move |state| {
        state.data_dir = data.clone();
        state.load_settings();
    });
    harness.run();
    assert_eq!(state(&harness).appearance, Appearance::Dark);
    assert_eq!(harness.ctx.theme(), egui::Theme::Dark);
    harness.state_mut().as_mut().unwrap().set_appearance(Appearance::Light);
    harness.run();
    assert_eq!(harness.ctx.theme(), egui::Theme::Light);
}

#[test]
fn every_format_is_exported_opened_again_and_saved_in_place() {
    let dir = scratch("formats");
    let mut harness = window(egui::Theme::Light, |state| state.add_book(sample()));
    harness.run();
    for format in Format::WRITABLE {
        let file = dir.join(format!("People.{}", format.extension()));
        harness.state_mut().as_mut().unwrap().export_to(&file, format);

        // Opened again, the file is known for what it is and holds the same people.
        let (data, path) = (dir.join("data"), file.clone());
        let mut again = window(egui::Theme::Light, move |state| {
            state.data_dir = data.clone();
            state.open_path(path.clone());
        });
        again.run();
        let book = &state(&again).books[0];
        assert_eq!(book.format, format, "{}", format.label());
        assert_eq!(book.contacts.len(), 6, "{}", format.label());
        // Some formats keep phone numbers in an order of their own, so the place is not checked.
        assert!(book.contacts[0].phones.iter().any(|p| p.value == "+34 600 111 222"), "{}", format.label());
        assert_eq!(book.contacts[4].name(), "Dana Müller", "{}", format.label());

        // Save writes it back in the same format, one contact fewer.
        again.state_mut().as_mut().unwrap().books[0].contacts.remove(5);
        again.state_mut().as_mut().unwrap().save();
        again.run();
        let (found, saved) = hco_core::read(&std::fs::read(hco_core::optimized_copy(&file)).unwrap()).unwrap();
        assert_eq!((found, saved.len()), (format, 5), "{}", format.label());
    }
}

/// Clicks the last control with this label (filter rows repeat their labels) and lets it settle.
fn click_last(harness: &mut Harness<'_, Option<AppState>>, label: &str) {
    harness.query_all_by_label(label).last().unwrap_or_else(|| panic!("no {label}")).click();
    harness.run();
}

#[test]
fn the_list_is_filtered_by_text_data_and_group() {
    let mut harness = window(egui::Theme::Light, |state| {
        let mut book = sample();
        book.contacts[1].groups = vec!["Work".into()];
        book.contacts[2].emails.clear();
        state.add_book(book);
    });
    harness.run();
    assert!(harness.query_by_label("Filter text").is_none());

    // The toolbar's Filter opens the bar with one text filter.
    harness.get_by_role_and_label(egui::Role::Button, "Filter").click();
    harness.run();
    type_into(&mut harness, "Filter text", "lisbon");
    assert_eq!(listed(&harness), vec!["Ana García"]);
    harness.get_by_label("1 of 6 contacts");
    harness.get_by_role_and_label(egui::Role::Button, "Filter (1)");

    // Turned around: everyone without the text.
    click_last(&mut harness, "Match: Contains");
    click_last(&mut harness, "Does not contain");
    assert_eq!(listed(&harness).len(), 5);
    assert!(!listed(&harness).contains(&"Ana García".to_string()));

    // A second filter, by data: lacking an email address.
    click_last(&mut harness, "Add Filter");
    click_last(&mut harness, "Filter by: Text");
    click_last(&mut harness, "Data");
    click_last(&mut harness, "Data: a phone number");
    click_last(&mut harness, "an email address");
    click_last(&mut harness, "Match: Has");
    click_last(&mut harness, "Lacks");
    assert_eq!(listed(&harness), vec!["Chen Wei"]);
    picture(&mut harness, "filters.png");

    // Replace both with a group filter: in Work, then outside it.
    click_last(&mut harness, "Clear Filters");
    assert_eq!(listed(&harness).len(), 6);
    click_last(&mut harness, "Add Filter");
    click_last(&mut harness, "Filter by: Text");
    click_last(&mut harness, "Group");
    click_last(&mut harness, "Group: Friends");
    click_last(&mut harness, "Work");
    assert_eq!(listed(&harness), vec!["Ana García", "Bob Stone"]);
    click_last(&mut harness, "Match: In group");
    click_last(&mut harness, "Not in group");
    assert_eq!(listed(&harness).len(), 4);

    // Hidden, the filters keep working; ⇧⌘F brings them back, Remove takes one away.
    click_last(&mut harness, "Done");
    assert!(harness.query_by_label("Remove filter 1").is_none());
    assert_eq!(listed(&harness).len(), 4);
    harness.key_press_modifiers(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::F);
    harness.run();
    click_last(&mut harness, "Remove filter 1");
    assert_eq!(listed(&harness).len(), 6);
    harness.get_by_label("6 contacts");

    // The bar in the dark, with one filter of each kind.
    let mut harness = window(egui::Theme::Dark, |state| {
        use hco_core::filter::{Field, Filter, Rule};
        state.add_book(sample());
        state.show_filters = true;
        state.filters = vec![
            Filter { rule: Rule::Text("example".into()), negate: false },
            Filter { rule: Rule::Has(Field::Address), negate: true },
            Filter { rule: Rule::Group("Work".into()), negate: true },
        ];
    });
    harness.run();
    assert_eq!(listed(&harness).len(), 5);
    picture(&mut harness, "filters-dark.png");
}

#[test]
fn both_merge_steps_preview_the_merged_contact() {
    use herbs_contacts_optimizer::toolbox::Kind;
    // Merge Contacts: Preview on a line shows that set merged, with what the others add marked.
    let mut harness = step(Kind::Merging);
    assert!(harness.query_by_label_contains("MERGED CONTACT").is_none());
    harness.get_by_label("Preview").click();
    harness.run();
    harness.get_by_label("MERGED CONTACT, FROM 2");
    harness.get_by_label("+ 555 0199");
    // What the contact merged into has already, and the email both have, are not marked.
    assert!(harness.query_by_label("+ 555 0100").is_none() && harness.query_by_label("+ bob@example.org").is_none());
    picture(&mut harness, "merge-preview.png");
    // Choosing another contact to merge into turns the preview around.
    harness.get_by_label("Merge into: bob stone").click();
    harness.run();
    harness.get_by_label_contains("Stone Bob — 555 0199").click();
    harness.run();
    harness.get_by_label("+ 555 0100");
    harness.get_by_label("Preview").click();
    harness.run();
    assert!(harness.query_by_label_contains("MERGED CONTACT").is_none());
    assert_eq!(contacts(&harness).len(), 5, "a preview changes nothing");

    // Merge Ticked Contacts: the ticked contacts, merged into the chosen one.
    let mut harness = window(egui::Theme::Dark, |state| {
        state.add_book(messy());
        state.open_step(Kind::ManualMerging);
    });
    harness.run();
    harness.get_by_role_and_label(egui::Role::CheckBox, "ANA GARCÍA").click();
    harness.run();
    assert!(harness.query_by_label("Preview").is_none(), "one ticked contact has nothing to merge");
    harness.get_by_role_and_label(egui::Role::CheckBox, "Broken").click();
    harness.run();
    harness.get_by_label("Preview").click();
    harness.run();
    harness.get_by_label("+ n/a");
    harness.get_by_label("+ Works at Acme");
    picture(&mut harness, "merge-preview-dark.png");
    harness.get_by_label("Merge into: ANA GARCÍA").click();
    harness.run();
    harness.get_by_label_contains("Broken — n/a").click();
    harness.run();
    harness.get_by_label("+ ana@example.org");
    assert!(harness.query_by_label("+ Works at Acme").is_none());
}

/// The Toolbox, its steps, the wizard and the editor open in the window itself, beside the address
/// books, not as dialogs over a dimmed window (approved 2026-11-28; `design/toolbox.png`,
/// `toolbox-step.png`, `wizard-start.png`, `wizard-step.png`, `editor.png`).
#[test]
fn work_views_open_in_the_window_beside_the_address_books() {
    use herbs_contacts_optimizer::toolbox::Kind;
    let disabled = |harness: &Harness<'_, Option<AppState>>, label: &str| harness.get_by_role_and_label(egui::Role::Button, label).accesskit_node().is_disabled();

    // The Toolbox takes the place of the list; the address books stay, the toolbar rests.
    let mut harness = window(egui::Theme::Light, |state| {
        state.add_book(messy());
        state.open_toolbox();
    });
    harness.run();
    assert!(harness.query_by_label("Tick all").is_none(), "the list should make way for the Toolbox");
    harness.get_by_label("Messy.vcf");
    assert!(disabled(&harness, "Open") && disabled(&harness, "Wizard"), "the toolbar should rest while a tool is open");
    assert!(!disabled(&harness, "Main Menu"), "the Main Menu stays");

    // A step opens in the same place, and "‹ Toolbox" goes back to the list of tools.
    harness.get_by_label(Kind::Capitalization.title()).click();
    harness.run();
    harness.get_by_label("2 of 2 selected");
    assert!(harness.query_by_label("Tick all").is_none(), "the step should be in the main area");
    harness.get_by_label("‹ Toolbox").click();
    harness.run();
    harness.get_by_label(Kind::SimplifyNumbers.title());

    // Esc leaves the Toolbox; the list is back and the toolbar works again.
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.get_by_label("Tick all");
    assert!(!disabled(&harness, "Open"));

    // The wizard: its list of steps, then each step with its progress, in the main area.
    harness.state_mut().as_mut().unwrap().open_wizard();
    harness.run();
    assert!(harness.query_by_label("Tick all").is_none(), "the wizard should be in the main area");
    harness.get_by_label("Start").click();
    harness.run();
    // No exact duplicates in this book, so the run begins at the second step.
    harness.get_by_label("Progress: step 2 of 11");
    assert!(harness.query_by_label("Tick all").is_none());
    harness.get_by_label("Cancel Wizard").click();
    harness.run();
    harness.get_by_label("Tick all");

    // The editor opens in the contact's panel at the right, beside the list.
    harness.state_mut().as_mut().unwrap().selected = Some(1);
    harness.state_mut().as_mut().unwrap().edit_contact(false);
    harness.run();
    harness.get_by_label("Tick all");
    let heading = harness.get_by_role_and_label(egui::Role::Label, "Edit Contact").rect();
    assert!(heading.left() > 450.0, "the editor should be in the panel at the right, not centred: {heading:?}");
    harness.get_by_label("Cancel").click();
    harness.run();
    assert!(harness.query_by_role_and_label(egui::Role::Label, "Edit Contact").is_none());
}

/// Pictures of the work views in the dark appearance, beside their light pictures.
#[test]
fn work_views_in_the_dark() {
    use herbs_contacts_optimizer::toolbox::Kind;
    let mut harness = window(egui::Theme::Dark, |state| {
        state.add_book(messy());
        state.open_toolbox();
    });
    harness.run();
    picture(&mut harness, "toolbox-dark.png");
    harness.get_by_label(Kind::Capitalization.title()).click();
    harness.run();
    picture(&mut harness, "step-capitalization-dark.png");
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.state_mut().as_mut().unwrap().open_wizard();
    harness.run();
    picture(&mut harness, "wizard-dark.png");
    harness.get_by_label("Start").click();
    harness.run();
    picture(&mut harness, "wizard-step-dark.png");
    harness.get_by_label("Cancel Wizard").click();
    harness.run();
    harness.state_mut().as_mut().unwrap().selected = Some(1);
    harness.state_mut().as_mut().unwrap().edit_contact(false);
    harness.run();
    picture(&mut harness, "editor-dark.png");
}

/// The editor as drawn in `design/editor.png`: "−" to remove a row, "+ Add Phone" links, a dropdown
/// for each row's type, the round picture beside the name fields, and every label above its field
/// on one left edge.
#[test]
fn the_editor_matches_its_mockup() {
    let mut harness = window(egui::Theme::Light, |state| {
        state.add_book(sample());
        state.selected = Some(0);
        state.edit_contact(false);
    });
    harness.run();
    picture(&mut harness, "editor-ana.png");

    // The type is a dropdown of the usual types, with room for one of your own.
    harness.get_by_role_and_label(egui::Role::ComboBox, "Phone type: mobile").click();
    harness.run();
    harness.get_by_role_and_label(egui::Role::TextInput, "Custom phone type");
    harness.get_by_role_and_label(egui::Role::Button, "main").click();
    harness.run();
    harness.get_by_role_and_label(egui::Role::ComboBox, "Phone type: main");

    // A row is removed with "−", which screen readers call by what it removes.
    let remove = harness.get_by_label("Remove phone 2");
    assert_eq!(remove.accesskit_node().role(), egui::Role::Button);
    assert!(harness.query_by_label("Remove").is_none(), "no more Remove buttons");
    remove.click();
    harness.run();
    assert!(harness.query_by_label("Remove phone 2").is_none());

    // Rows are added with links.
    for link in ["+ Add Phone", "+ Add Email", "+ Add Address", "+ Add Website"] {
        assert_eq!(harness.get_by_label(link).accesskit_node().role(), egui::Role::Link, "{link} should be a link");
    }
    harness.get_by_label("+ Add Phone").click();
    harness.run();
    harness.get_by_label("Remove phone 2");
    // The number fields keep one right edge, whatever code each row's dropdown shows (+34, or none yet).
    let ends = ["Phone 1", "Phone 2"].map(|name| harness.get_by_role_and_label(egui::Role::TextInput, name).rect().right());
    assert!((ends[0] - ends[1]).abs() < 0.5, "the number fields end at {ends:?}");

    harness.get_by_role_and_label(egui::Role::ComboBox, "Phone type: main");
    harness.get_by_role_and_label(egui::Role::ComboBox, "Email type: home");
    harness.get_by_role_and_label(egui::Role::ComboBox, "Address type: home");

    // The round picture sits beside the name fields, with its button under it.
    let avatar = harness.get_by_label("The contact's picture").rect();
    let change = harness.get_by_label("Add Picture…").rect();
    let first = harness.get_by_role_and_label(egui::Role::TextInput, "First name").rect();
    assert!((avatar.width() - avatar.height()).abs() < 1.0 && avatar.width() >= 60.0, "a round picture: {avatar:?}");
    assert!(change.top() > avatar.bottom() && first.left() > avatar.right(), "picture {avatar:?}, button {change:?}, field {first:?}");

    // Labels sit above their fields, on the field's left edge; the rows below share one left edge.
    for name in ["First name", "Display name", "Street", "Company", "Birthday", "Groups", "Note"] {
        let label = harness.get_by_role_and_label(egui::Role::Label, name).rect();
        let role = if name == "Note" { egui::Role::MultilineTextInput } else { egui::Role::TextInput };
        let field = harness.get_by_role_and_label(role, name).rect();
        assert!(label.bottom() <= field.top() + 1.0 && (label.left() - field.left()).abs() < 1.5, "{name}: label {label:?}, field {field:?}");
    }
    let edge = harness.get_by_role_and_label(egui::Role::Label, "PHONE NUMBERS").rect().left();
    for (role, name) in [(egui::Role::ComboBox, "Email type: home"), (egui::Role::Link, "+ Add Phone"), (egui::Role::TextInput, "Street"), (egui::Role::TextInput, "Company"), (egui::Role::MultilineTextInput, "Note")] {
        let left = harness.get_by_role_and_label(role, name).rect().left();
        assert!((left - edge).abs() < 1.5, "{name} starts at {left}, the sections at {edge}");
    }
    harness.get_by_label("Save Contact").click();
    harness.run();
    let phones = &contacts(&harness)[0].phones;
    assert_eq!((phones.len(), phones[0].kind.as_str()), (1, "main"), "the new empty row is dropped on save: {phones:?}");
}

/// Every work view in the main area ends in the same footer: a band across the whole area, of one
/// height, with standard buttons; the steps' Select All row has buttons of that height too.
#[test]
fn every_work_view_has_the_same_footer() {
    use herbs_contacts_optimizer::toolbox::Kind;
    let bottom = |harness: &Harness<'_, Option<AppState>>, label: &str| {
        let rect = harness.get_by_role_and_label(egui::Role::Button, label).rect();
        (rect.top(), rect.bottom())
    };
    let mut harness = window(egui::Theme::Light, |state| {
        state.add_book(messy());
        state.open_toolbox();
    });
    harness.run();
    let toolbox = bottom(&harness, "Close");
    harness.get_by_label(Kind::Merging.title()).click();
    harness.run();
    assert_eq!(bottom(&harness, "Close"), toolbox, "the step's footer should be where the Toolbox's is");
    let tall = harness.get_by_role_and_label(egui::Role::Button, "Close").rect().height();
    for label in ["Select All", "Deselect All", "One at a Time"] {
        let height = harness.get_by_role_and_label(egui::Role::Button, label).rect().height();
        assert!((height - tall).abs() < 0.5, "{label} is {height} tall, the footer's buttons {tall}");
    }

    // One line to merge: the preview follows the line, with no empty band between them.
    harness.get_by_label("Preview").click();
    harness.run();
    let line = harness.get_by_role_and_label(egui::Role::CheckBox, "bob stone").rect();
    let preview = harness.get_by_label("MERGED CONTACT, FROM 2").rect();
    picture(&mut harness, "merge-preview-one-line.png");
    assert!(preview.top() - line.bottom() < 40.0, "a band between the line {line:?} and the preview {preview:?}");

    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.state_mut().as_mut().unwrap().open_wizard();
    harness.run();
    assert_eq!(bottom(&harness, "Start"), toolbox, "the wizard's footer should be where the Toolbox's is");
    let height = harness.get_by_role_and_label(egui::Role::Button, "Select All").rect().height();
    assert!((height - tall).abs() < 0.5, "the wizard's Select All is {height} tall");
    harness.get_by_label("Start").click();
    harness.run();
    assert_eq!(bottom(&harness, "Skip"), toolbox, "a wizard step's footer should be where the Toolbox's is");
    harness.get_by_label("Cancel Wizard").click();
    harness.run();
    harness.state_mut().as_mut().unwrap().open_wizard();
    harness.run();
    harness.get_by_label("Deselect All").click();
    harness.run();
    harness.get_by_role_and_label(egui::Role::CheckBox, "Simplify Numbers").click();
    harness.run();
    harness.get_by_label("Start").click();
    harness.run();
    harness.get_by_label("Skip").click();
    harness.run();
    assert_eq!(bottom(&harness, "Done"), toolbox, "the summary's footer should be where the Toolbox's is");
}

/// Zoe, then four entries of the same café with a number each, and an unrelated contact between them.
fn cafes() -> Book {
    let mut full = person("A y A", "2663 6768", "cafe@example.org");
    full.company = "Café A y A".into();
    let mut contacts = vec![person("Zoe", "555 0101", "zoe@example.org"), person("A y A", "555 0111", ""), full, person("Yan", "555 0102", "yan@example.org"), person("A y A", "555 0333", ""), person("A y A", "555 0444", "")];
    contacts.iter_mut().for_each(|c| c.emails.retain(|e| !e.value.is_empty()));
    Book { id: Default::default(), name: "Cafes.vcf".into(), path: None, format: Format::VCard3, contacts, changed: false }
}

fn merging_cafes(theme: egui::Theme) -> Harness<'static, Option<AppState>> {
    let mut harness = window(theme, |state| {
        state.add_book(cafes());
        state.open_step(herbs_contacts_optimizer::toolbox::Kind::Merging);
    });
    harness.run();
    harness.get_by_label("One at a Time").click();
    harness.run();
    harness.get_by_label("Next Found").click();
    harness.run();
    harness
}

fn press(harness: &mut Harness<'_, Option<AppState>>, label: &str) {
    // Under a question the view rests, with buttons of the same names: press the one that works.
    harness.get_all_by_label(label).find(|node| !node.accesskit_node().is_disabled()).unwrap_or_else(|| panic!("no {label} to press")).click();
    harness.run();
}

fn phones_of(harness: &Harness<'_, Option<AppState>>) -> Vec<Vec<String>> {
    contacts(harness).iter().map(|c| c.phones.iter().map(|p| p.value.clone()).collect()).collect()
}

#[test]
fn a_set_viewed_on_its_own_is_a_list_and_only_its_ticked_entries_merge() {
    for (theme, name) in [(egui::Theme::Light, "merge-set.png"), (egui::Theme::Dark, "merge-set-dark.png")] {
        let mut harness = merging_cafes(theme);
        harness.get_by_label("4 SIMILAR CONTACTS");
        harness.get_by_label("0 of 4 ticked");
        // Only another set counts as the next one: this set's own entries are all here already.
        assert!(harness.get_by_label("Next Found").accesskit_node().is_disabled());
        // One tick merges nothing yet.
        press(&mut harness, "Merge A y A, 2663 6768");
        harness.get_by_label("0 of 1 selected");
        assert!(harness.get_by_label("Merge").accesskit_node().is_disabled());
        press(&mut harness, "Merge A y A, 555 0333");
        press(&mut harness, "Merge A y A, 555 0444");
        harness.get_by_label("3 of 4 ticked");
        harness.get_by_label("1 of 1 selected");
        // The first ticked one keeps its data until another is chosen; unticking it passes that on.
        press(&mut harness, "Merge into A y A, 555 0333");
        press(&mut harness, "Merge A y A, 555 0444");
        press(&mut harness, "Preview");
        harness.get_by_label("MERGED CONTACT, FROM 2");
        harness.get_by_label("+ 2663 6768");
        picture(&mut harness, name);
        press(&mut harness, "Merge");
        assert_eq!(phones_of(&harness), vec![vec!["555 0101"], vec!["555 0111"], vec!["555 0102"], vec!["555 0333", "2663 6768"], vec!["555 0444"]]);
    }
}

#[test]
fn unticking_the_kept_entry_passes_the_merge_to_the_next_ticked_one() {
    let mut harness = merging_cafes(egui::Theme::Light);
    press(&mut harness, "Select");
    press(&mut harness, "Previous");
    harness.get_by_label("4 of 4 ticked");
    press(&mut harness, "Merge A y A, 555 0111");
    press(&mut harness, "Merge A y A, 2663 6768");
    // Select and Select All leave a choice made by hand as it is.
    press(&mut harness, "Select");
    press(&mut harness, "Previous");
    press(&mut harness, "Select All");
    harness.get_by_label("2 of 4 ticked");
    press(&mut harness, "Show the List");
    harness.get_by_label("+ A y A (2 left out)");
    picture(&mut harness, "merge-set-partly.png");
    press(&mut harness, "Merge");
    assert_eq!(phones_of(&harness), vec![vec!["555 0101"], vec!["555 0111"], vec!["2663 6768"], vec!["555 0102"], vec!["555 0333", "555 0444"]]);
}

#[test]
fn deleting_an_entry_of_a_set_stays_on_the_set_and_keeps_the_ticks() {
    let mut harness = merging_cafes(egui::Theme::Light);
    press(&mut harness, "Select");
    press(&mut harness, "Previous");
    press(&mut harness, "Merge A y A, 555 0444");
    press(&mut harness, "Merge into A y A, 555 0333");
    // The entry the view stands on is deleted.
    press(&mut harness, "Delete A y A, 555 0111");
    press(&mut harness, "Delete Contact");
    harness.get_by_label("3 SIMILAR CONTACTS");
    harness.get_by_label("2 of 3 ticked");
    // Cancel changes nothing.
    press(&mut harness, "Delete A y A, 2663 6768");
    press(&mut harness, "Cancel");
    harness.get_by_label("2 of 3 ticked");
    // An entry changed in the editor keeps its tick too.
    press(&mut harness, "Edit A y A, 2663 6768");
    press(&mut harness, "Save Contact");
    harness.get_by_label("2 of 3 ticked");
    press(&mut harness, "Merge");
    assert_eq!(phones_of(&harness), vec![vec!["555 0101"], vec!["555 0102"], vec!["555 0333", "2663 6768"], vec!["555 0444"]]);
}

#[test]
fn deleting_down_to_one_entry_leaves_no_set_to_merge() {
    let mut harness = merging_cafes(egui::Theme::Light);
    for phone in ["555 0111", "2663 6768", "555 0333"] {
        press(&mut harness, &format!("Delete A y A, {phone}"));
        press(&mut harness, "Delete Contact");
    }
    assert_eq!(contacts(&harness).len(), 3);
    harness.get_by_label("Nothing for this step in this contact.");
    assert!(harness.get_by_label("Merge").accesskit_node().is_disabled());
}

#[test]
fn a_long_set_scrolls_and_keeps_its_buttons_in_view() {
    let mut harness = window(egui::Theme::Dark, |state| {
        let mut book = cafes();
        book.contacts = (0..40).map(|n| person("A y A", &format!("555 {n:04}"), "")).collect();
        book.contacts.iter_mut().for_each(|c| c.emails.clear());
        state.add_book(book);
        state.open_step(herbs_contacts_optimizer::toolbox::Kind::Merging);
    });
    harness.run();
    press(&mut harness, "One at a Time");
    press(&mut harness, "Select All");
    press(&mut harness, "Preview");
    let bottom = harness.get_by_label("Next Found").rect().bottom();
    assert!(bottom < harness.get_by_label("MERGED CONTACT, FROM 40").rect().top());
    assert!(harness.get_by_label("Merge").rect().bottom() < 780.0);
    picture(&mut harness, "merge-set-long.png");
}

#[test]
fn a_set_fits_the_smallest_window() {
    let mut harness = merging_cafes(egui::Theme::Dark);
    harness.set_size(egui::vec2(860.0, 440.0));
    harness.run();
    picture(&mut harness, "merge-set-small.png");
    let footer = harness.get_by_label("Merge").rect().top();
    assert!(harness.get_by_label("Next Found").rect().bottom() < footer);
    picture(&mut harness, "merge-set-small.png");
    let place = |harness: &Harness<'_, Option<AppState>>| (harness.get_by_label("Merge").rect(), harness.get_by_label("Close").rect());
    let before = place(&harness);
    press(&mut harness, "Select");
    press(&mut harness, "Previous");
    press(&mut harness, "Preview");
    picture(&mut harness, "merge-set-small-preview.png");
    assert_eq!(place(&harness), before);
    assert!(before.0.bottom() < 440.0);
}

#[test]
fn the_wizard_merges_only_a_sets_ticked_entries() {
    let mut harness = window(egui::Theme::Light, |state| state.add_book(cafes()));
    harness.run();
    press(&mut harness, "Wizard");
    press(&mut harness, "Deselect All");
    press(&mut harness, "Merge Contacts");
    press(&mut harness, "Start");
    harness.get_by_label("STEP 1 OF 1");
    press(&mut harness, "One at a Time");
    press(&mut harness, "Next Found");
    press(&mut harness, "Merge A y A, 555 0111");
    press(&mut harness, "Merge A y A, 555 0333");
    press(&mut harness, "Delete A y A, 2663 6768");
    press(&mut harness, "Delete Contact");
    harness.get_by_label("2 of 3 ticked");
    press(&mut harness, "Merge");
    harness.get_by_label("Summary");
    assert_eq!(phones_of(&harness), vec![vec!["555 0101"], vec!["555 0111", "555 0333"], vec!["555 0102"], vec!["555 0444"]]);
    // Undo All brings back the deleted entry too.
    press(&mut harness, "Undo All");
    assert_eq!(contacts(&harness).len(), 6);
}

#[test]
fn a_preview_stays_with_its_set_when_the_set_before_it_goes() {
    let mut harness = window(egui::Theme::Light, |state| {
        let mut book = cafes();
        book.contacts.splice(0..0, [person("Abel", "555 0901", ""), person("Abel", "555 0902", "")]);
        state.add_book(book);
        state.open_step(herbs_contacts_optimizer::toolbox::Kind::Merging);
    });
    harness.run();
    harness.get_all_by_label("Preview").last().unwrap().click();
    harness.run();
    harness.get_by_label("MERGED CONTACT, FROM 4");
    harness.get_all_by_label("Delete").next().unwrap().click();
    harness.run();
    press(&mut harness, "Delete Contact");
    harness.get_by_label("MERGED CONTACT, FROM 4");
}

#[test]
fn the_look_rules_quit_last_open_a_file_and_dialogs_near_the_top() {
    let mut harness = window(egui::Theme::Dark, |state| state.add_book(sample()));
    harness.run();
    harness.get_by_label("Open a file…");
    let empty = window(egui::Theme::Dark, |_| {});
    assert_eq!(empty.get_all_by_label("Open a file…").count(), 1);
    press(&mut harness, "Main Menu");
    assert!(harness.query_by_label("Accounts").is_none(), "no Accounts menu is left");
    let quit = harness.get_by_label_contains(if cfg!(windows) { "Exit" } else { "Quit" }).rect();
    assert!(quit.top() > harness.get_by_label_contains("Help").rect().bottom());
    picture(&mut harness, "menu.png");
    harness.get_by_label_contains(if cfg!(windows) { "Exit" } else { "Quit" }).click();
    harness.step();
    let commands = &harness.output().viewport_output[&egui::ViewportId::ROOT].commands;
    assert!(commands.contains(&egui::ViewportCommand::Close), "{commands:?}");

    let mut harness = merging_cafes(egui::Theme::Light);
    press(&mut harness, "Delete A y A, 555 0111");
    assert!(harness.get_by_label("Delete this contact?").rect().top() < 200.0);
    picture(&mut harness, "delete-from-set.png");
}

#[test]
fn a_message_dialog_is_drawn_in_both_appearances() {
    for (theme, name) in [(egui::Theme::Light, "message.png"), (egui::Theme::Dark, "message-dark.png")] {
        let mut harness = window(theme, |state| state.open_path("/nowhere/Missing.vcf".into()));
        harness.run();
        picture(&mut harness, name);
        press(&mut harness, "OK");
        assert!(harness.query_by_label("OK").is_none());
    }
}

/// Asks the window to close, as the window's own button does; returns whether the app refused.
fn close_window(harness: &mut Harness<'_, Option<AppState>>) -> bool {
    harness.input_mut().viewports.entry(egui::ViewportId::ROOT).or_default().events.push(egui::ViewportEvent::Close);
    harness.step();
    let refused = harness.output().viewport_output[&egui::ViewportId::ROOT].commands.contains(&egui::ViewportCommand::CancelClose);
    harness.input_mut().viewports.entry(egui::ViewportId::ROOT).or_default().events.clear();
    harness.run();
    refused
}

#[test]
fn quitting_asks_before_losing_what_was_typed_and_cancel_goes_back_to_it() {
    for esc in [false, true] {
        let mut harness = window(if esc { egui::Theme::Light } else { egui::Theme::Dark }, |state| state.add_book(sample()));
        harness.run();
        assert!(!close_window(&mut harness), "nothing to lose");
        press(&mut harness, "New Contact");
        assert!(!close_window(&mut harness), "an untouched form has nothing to lose");
        type_into(&mut harness, "First name", "Typed");
        assert!(close_window(&mut harness));
        harness.get_by_label("Quit without saving?");
        picture(&mut harness, if esc { "quit-typed-light.png" } else { "quit-typed.png" });
        // What was typed is still in sight behind the question.
        assert!(harness.get_by_label("First name").accesskit_node().value().is_some_and(|v| v == "Typed"));
        assert!(close_window(&mut harness), "asked again while asking");
        if esc {
            harness.key_press(egui::Key::Escape);
            harness.run();
        } else {
            press(&mut harness, "Cancel");
        }
        assert!(harness.query_by_label("Quit without saving?").is_none());
        press(&mut harness, "Save Contact");
        assert!(contacts(&harness).iter().any(|c| c.first == "Typed"));
    }
    // A step with ticks is there again after Cancel.
    let mut harness = merging_cafes(egui::Theme::Dark);
    harness.state_mut().as_mut().unwrap().books[0].changed = true;
    press(&mut harness, "Select");
    assert!(close_window(&mut harness));
    press(&mut harness, "Cancel");
    harness.get_by_label("1 of 1 selected");
}

#[test]
fn the_menu_is_at_the_right_end_with_keep_on_top_beside_it() {
    let dir = scratch("keep-on-top");
    for (width, name) in [(1000.0, "toolbar-pin.png"), (860.0, "toolbar-narrow.png")] {
        let data = dir.to_path_buf();
        let mut harness = window(egui::Theme::Light, move |state| {
            state.data_dir = data.clone();
            state.keep_on_top = false;
            state.add_book(sample());
        });
        harness.set_size(egui::vec2(width, 600.0));
        harness.run();
        // Left to right, nothing over anything.
        let row: Vec<egui::Rect> = ["Filter", "Open", "Save", "Export", if width > 900.0 { "Find Duplicates (2)" } else { "Find Duplicates" }, "Wizard", "Toolbox", "New Contact", "Keep on Top", "Main Menu"].iter().map(|label| harness.get_by_role_and_label(egui::Role::Button, label).rect()).collect();
        assert!(row.windows(2).all(|pair| pair[0].right() < pair[1].left()), "{row:?}");
        assert!(width - row[9].right() < 30.0);
        harness.get_by_role_and_label(egui::Role::Button, "Keep on Top").click();
        harness.run();
        assert!(state(&harness).keep_on_top);
        picture(&mut harness, name);
        // It is remembered, beside the appearance; the shortcut turns it off, also in a work view.
        assert!(std::fs::read_to_string(dir.join("settings.txt")).unwrap().contains("keep_on_top=1"));
        let mut next = AppState::new(&harness.ctx);
        next.data_dir = dir.to_path_buf();
        next.load_settings();
        assert!(next.keep_on_top);
        press(&mut harness, "Toolbox");
        let shortcut = if cfg!(target_os = "macos") { egui::Modifiers { ctrl: true, command: true, mac_cmd: true, ..Default::default() } } else if cfg!(target_os = "linux") { egui::Modifiers { ctrl: true, command: true, shift: true, ..Default::default() } } else { egui::Modifiers { ctrl: true, command: true, alt: true, ..Default::default() } };
        harness.key_press_modifiers(shortcut, egui::Key::T);
        harness.run();
        assert!(!state(&harness).keep_on_top);
    }
}

#[test]
fn quit_without_saving_closes_and_edit_ticked_contacts_counts_as_typed() {
    let mut harness = window(egui::Theme::Light, |state| state.add_book(sample()));
    harness.run();
    press(&mut harness, "Tick Ana García");
    harness.state_mut().as_mut().unwrap().edit_ticked();
    harness.run();
    assert!(!close_window(&mut harness));
    type_into(&mut harness, "Company", "Apex");
    assert!(close_window(&mut harness));
    press(&mut harness, "Cancel");
    harness.get_by_label("Edit 1 Contact");
    harness.state_mut().as_mut().unwrap().books[0].changed = true;
    assert!(close_window(&mut harness));
    picture(&mut harness, "quit-both.png");
    press(&mut harness, "Quit Without Saving");
    assert!(!state(&harness).unsaved());
    assert!(!close_window(&mut harness));
}

/// Types and presses Return where the keys would land, without clicking anything first.
fn stray_keys(harness: &mut Harness<'_, Option<AppState>>) {
    harness.event(egui::Event::Text("stray".into()));
    harness.key_press(egui::Key::Tab);
    harness.event(egui::Event::Text("stray".into()));
    harness.run();
}

#[test]
fn nothing_under_a_question_can_be_typed_into_or_pressed() {
    // The field has the keyboard when the question comes.
    let mut harness = window(egui::Theme::Light, |state| state.add_book(sample()));
    harness.run();
    press(&mut harness, "New Contact");
    type_into(&mut harness, "First name", "Typed");
    assert!(close_window(&mut harness));
    stray_keys(&mut harness);
    press(&mut harness, "Cancel");
    press(&mut harness, "Save Contact");
    let added = contacts(&harness).iter().find(|c| c.first.contains("Typed")).unwrap();
    assert_eq!((added.first.as_str(), added.middle.as_str(), added.last.as_str()), ("Typed", "", ""));

    let mut harness = window(egui::Theme::Light, |state| state.add_book(sample()));
    harness.run();
    press(&mut harness, "Tick Ana García");
    harness.state_mut().as_mut().unwrap().edit_ticked();
    harness.run();
    type_into(&mut harness, "Company", "Apex");
    assert!(close_window(&mut harness));
    stray_keys(&mut harness);
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.get_by_label("Edit 1 Contact");
    press(&mut harness, "Change 1 Contact");
    assert_eq!(contacts(&harness)[0].company, "Apex");
}

#[test]
fn the_delete_question_keeps_the_step_and_the_wizard_whatever_is_pressed() {
    for wizard in [false, true] {
        for key in [egui::Key::Escape, egui::Key::Enter] {
            let mut harness = if wizard {
                let mut harness = window(egui::Theme::Dark, |state| state.add_book(cafes()));
                harness.run();
                for label in ["Wizard", "Deselect All", "Merge Contacts", "Start", "One at a Time", "Next Found"] {
                    press(&mut harness, label);
                }
                harness
            } else {
                merging_cafes(egui::Theme::Dark)
            };
            press(&mut harness, "Select");
            press(&mut harness, "Previous");
            press(&mut harness, "Delete A y A, 2663 6768");
            // A click on what is behind the question does nothing.
            let behind = harness.get_by_label(if wizard { "Cancel Wizard" } else { "Close" }).rect().center();
            harness.hover_at(behind);
            for pressed in [true, false] {
                harness.event(egui::Event::PointerButton { pos: behind, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() });
            }
            harness.run();
            if harness.query_by_label("Delete this contact?").is_some() {
                harness.key_press(key);
                harness.run();
            }
            assert!(harness.query_by_label("Delete this contact?").is_none());
            assert_eq!(contacts(&harness).len(), 6, "nothing was deleted");
            harness.get_by_label("4 of 4 ticked");
            assert_eq!(harness.query_by_label("STEP 1 OF 1").is_some(), wizard);
            press(&mut harness, "Delete A y A, 2663 6768");
            press(&mut harness, "Delete Contact");
            assert!(phones_of(&harness).iter().all(|phones| phones != &["2663 6768"]));
        }
    }
}

#[test]
fn one_number_is_deleted_from_the_panel_and_put_back() {
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let mut harness = window(theme, |state| state.add_book(sample()));
        harness.run();
        press(&mut harness, "Ana García");
        press(&mut harness, "Delete +34 600 111 222");
        assert_eq!(phones_of(&harness)[0], vec!["+34 910 000 000"]);
        assert!(contacts(&harness)[0].emails.len() == 1 && contacts(&harness).len() == 6 && state(&harness).books[0].changed);
        harness.get_by_label("Deleted +34 600 111 222");
        harness.hover_at(egui::pos2(600.0, 500.0));
        harness.run();
        picture(&mut harness, if theme == egui::Theme::Light { "number-deleted.png" } else { "number-deleted-dark.png" });
        // Two in a row come back one after another, the last first, each where it was.
        press(&mut harness, "Delete +34 910 000 000");
        assert!(contacts(&harness)[0].phones.is_empty());
        // Another contact has nothing to put back; coming back, the way back is still there.
        press(&mut harness, "Chen Wei");
        assert!(harness.query_by_label("Put Back").is_none());
        press(&mut harness, "Ana García");
        press(&mut harness, "Put Back");
        press(&mut harness, "Put Back");
        assert_eq!(phones_of(&harness)[0], vec!["+34 600 111 222", "+34 910 000 000"]);
        assert!(harness.query_by_label("Put Back").is_none());
        // A work view takes the panel's room; once the contact changed otherwise there is no way back.
        press(&mut harness, "Delete +34 600 111 222");
        harness.state_mut().as_mut().unwrap().open_toolbox();
        harness.run();
        assert!(harness.query_by_label("Put Back").is_none());
        press(&mut harness, "Close");
        harness.get_by_label("Put Back");
        press(&mut harness, "Edit");
        type_into(&mut harness, "First name", "Anna");
        press(&mut harness, "Save Contact");
        assert!(harness.query_by_label("Put Back").is_none());
    }
}

#[test]
fn business_and_job_names_get_their_spaces() {
    use herbs_contacts_optimizer::toolbox::Kind;
    let start = || {
        let mut harness = window(egui::Theme::Dark, |state| {
            let mut book = cafes();
            book.contacts.truncate(2);
            book.contacts[0].company = "FerreteríaElÁngel".into();
            book.contacts[0].title = "JefeVentas".into();
            book.contacts[1].display_name = "SodaLaPista".into();
            book.contacts[1].company = "TALLER MECANICO".into();
            state.add_book(book);
            state.open_step(Kind::TidyBusiness);
        });
        harness.run();
        harness
    };
    let mut harness = start();
    harness.get_by_label("0 of 3 selected");
    harness.get_by_label("→ Ferretería El Ángel (business)");
    harness.get_by_label("→ Jefe Ventas (job title)");
    harness.get_by_label("→ Soda La Pista (name)");
    // Each text on its own: one contact's business without its job title.
    harness.get_by_role_and_label(egui::Role::CheckBox, "FerreteríaElÁngel").click();
    harness.run();
    picture(&mut harness, "step-tidy-business.png");
    press(&mut harness, "Fix 1 Text");
    let c = &contacts(&harness)[0];
    assert_eq!((c.company.as_str(), c.title.as_str()), ("Ferretería El Ángel", "JefeVentas"));
    // With capitals.
    let mut harness = start();
    press(&mut harness, "Fix: Spaces between words");
    press(&mut harness, "Spaces and capitals");
    harness.get_by_label("→ Taller Mecanico (business)");
    press(&mut harness, "Select All");
    press(&mut harness, "Fix 4 Texts");
    let (a, b) = (&contacts(&harness)[0], &contacts(&harness)[1]);
    assert_eq!((a.company.as_str(), a.title.as_str(), b.display_name.as_str(), b.company.as_str()), ("Ferretería El Ángel", "Jefe Ventas", "Soda La Pista", "Taller Mecanico"));
}

#[test]
fn a_tidied_text_changed_in_the_editor_loses_its_tick() {
    let mut harness = window(egui::Theme::Light, |state| {
        let mut book = cafes();
        book.contacts.truncate(2);
        book.contacts[0].title = "JefeVentas".into();
        book.contacts[1].title = "JefeCompras".into();
        state.add_book(book);
        state.open_step(herbs_contacts_optimizer::toolbox::Kind::TidyBusiness);
    });
    harness.run();
    press(&mut harness, "Select All");
    picture(&mut harness, "step-tidy-business-light.png");
    harness.get_all_by_label("Edit").next().unwrap().click();
    harness.run();
    let editor = harness.state_mut().as_mut().unwrap().editor_mut().unwrap();
    editor.draft_mut().title = "JefaVentas".into();
    press(&mut harness, "Save Contact");
    harness.get_by_label("→ Jefa Ventas (job title)");
    harness.get_by_label("1 of 2 selected");
}

/// Costa Rican numbers of every sort: a person with five, a shop, a number two people share.
fn tico() -> Book {
    let with = |name: &str, phones: &[(&str, &str)]| {
        let mut c = Contact { display_name: name.into(), ..Contact::default() };
        c.phones = phones.iter().map(|(kind, number)| Typed::new(kind, number)).collect();
        c
    };
    let mut mario = with("Mario Lizano", &[("mobile", "+506 8300 0130"), ("home", "+506 2200 0131"), ("work", "8300 0132"), ("work", "800 000 0133"), ("other", "8300")]);
    mario.title = "Ventas".into();
    mario.company = "Ferretería Ejemplo".into();
    let contacts = vec![mario, with("Ana Lizano", &[("mobile", "+506 8300 0132")]), with("Nadie", &[]), with("Zoe Smith", &[("mobile", "+1 212 555 0134")])];
    Book { id: Default::default(), name: "Phone.vcf".into(), path: None, format: Format::VCard3, contacts, changed: false }
}

fn tico_window(theme: egui::Theme, dir: &std::path::Path) -> Harness<'static, Option<AppState>> {
    let dir = dir.to_path_buf();
    let mut harness = window(theme, move |state| {
        state.data_dir = dir.to_path_buf();
        state.load_settings();
        state.add_book(tico());
    });
    harness.run();
    harness
}

fn check_view(theme: egui::Theme, dir: &std::path::Path) -> Harness<'static, Option<AppState>> {
    let mut harness = tico_window(theme, dir);
    press(&mut harness, "Toolbox");
    press(&mut harness, "Check Numbers");
    harness
}

fn key(harness: &mut Harness<'_, Option<AppState>>, key: egui::Key) {
    harness.key_press(key);
    harness.run();
}

/// Presses a key down and draws one frame, so what that frame asked for can be looked at.
fn key_down(harness: &mut Harness<'_, Option<AppState>>, key: egui::Key) {
    harness.event(egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE });
    harness.step();
}

/// The web addresses the app asked the system to open in the last frame.
fn opened(harness: &Harness<'_, Option<AppState>>) -> Vec<String> {
    harness.output().platform_output.commands.iter().filter_map(|c| if let egui::OutputCommand::OpenUrl(url) = c { Some(url.url.clone()) } else { None }).collect()
}

fn answers_in(dir: &std::path::Path) -> String {
    std::fs::read_to_string(dir.join("number-answers.json")).unwrap_or_default()
}

#[test]
fn number_types_lists_every_number_by_type_and_changes_nothing() {
    let dir = scratch("number-types");
    let mut harness = tico_window(egui::Theme::Light, &dir);
    press(&mut harness, "Toolbox");
    picture(&mut harness, "toolbox-overview.png");
    press(&mut harness, "Number Types");
    // Six distinct numbers: the one two people have counts once, and the country is guessed.
    harness.get_by_label("Country: Costa Rica (+506)");
    for (label, _) in [("Mobile: 2, 0 on WhatsApp, 0 not, 2 not checked", 0), ("Fixed Line: 1, 0 on WhatsApp, 0 not, 1 not checked", 0), ("Fixed or Mobile: 1, 0 on WhatsApp, 0 not, 1 not checked", 0), ("Business Line: 1, 0 on WhatsApp, 0 not, 1 not checked", 0), ("Unknown: 1, 0 on WhatsApp, 0 not, 1 not checked", 0)] {
        harness.get_by_label(label);
    }
    harness.get_by_label("Mario Lizano and 1 other, 8300 0132");
    picture(&mut harness, "number-types.png");
    assert!(!state(&harness).books[0].changed && contacts(&harness) == tico().contacts.as_slice());
    // A row goes to its contact; a shared number asks which.
    press(&mut harness, "Mario Lizano and 1 other, 8300 0132");
    press(&mut harness, "Ana Lizano");
    assert_eq!(state(&harness).selected, Some(1));
    // It comes back to the type it was at.
    press(&mut harness, "Toolbox");
    press(&mut harness, "Number Types");
    press(&mut harness, "Business Line: 1, 0 on WhatsApp, 0 not, 1 not checked");
    harness.get_by_label("Mario Lizano, 800 000 0133");
    press(&mut harness, "Close");
    press(&mut harness, "Toolbox");
    press(&mut harness, "Number Types");
    harness.get_by_label("Mario Lizano, 800 000 0133");
}

#[test]
fn the_country_is_chosen_and_remembered_and_numbers_stay_as_written() {
    let dir = scratch("number-country");
    let mut harness = tico_window(egui::Theme::Dark, &dir);
    press(&mut harness, "Toolbox");
    press(&mut harness, "Number Types");
    press(&mut harness, "Country: Costa Rica (+506)");
    harness.get_by_label_contains("Afghanistan (+93)").click();
    harness.run();
    harness.get_by_label("Country: Afghanistan (+93)");
    assert!(std::fs::read_to_string(dir.join("settings.txt")).unwrap().contains("country=AF"));
    assert_eq!(contacts(&harness), tico().contacts.as_slice());
    let harness = tico_window(egui::Theme::Dark, &dir);
    assert_eq!(state(&harness).numbers.country(), Some("AF"));
}

#[test]
fn every_number_is_opened_by_a_press_and_recorded_by_one() {
    let dir = scratch("check-keys");
    let mut harness = check_view(egui::Theme::Light, &dir);
    harness.get_by_label("WhatsApp 0 of 6");
    // The list is in file order, so Mario is first; every number of the contact is there.
    for number in ["+506 8300 0130", "+506 2200 0131", "8300 0132", "800 000 0133", "8300"] {
        harness.get_by_label(number);
    }
    harness.get_by_label("Too short for Costa Rica: it can't be opened");
    picture(&mut harness, "check.png");
    assert!(opened(&harness).is_empty() && answers_in(&dir).is_empty(), "nothing is opened or recorded by itself");
    // O opens it, in full and without text; opening records nothing.
    key_down(&mut harness, egui::Key::O);
    assert_eq!(opened(&harness), vec!["https://wa.me/50683000130"]);
    harness.run();
    assert!(answers_in(&dir).is_empty());
    // Y and N record and go on; Return opens the number it went on to.
    key(&mut harness, egui::Key::Y);
    harness.get_by_label("WhatsApp 1 of 6");
    key_down(&mut harness, egui::Key::Enter);
    assert_eq!(opened(&harness), vec!["https://wa.me/50622000131"]);
    harness.run();
    key(&mut harness, egui::Key::N);
    press(&mut harness, "Yes, 8300 0132");
    let kept = answers_in(&dir);
    assert!(kept.contains("+50683000130") && kept.contains("+50622000131") && kept.contains("+50683000132"), "{kept}");
    // The contact is as it was, and nothing became unsaved.
    // Only the notes have changed, by the answers' own lines.
    assert_eq!(without_answers(&harness), tico().contacts);
    assert!(state(&harness).books[0].changed);
    key(&mut harness, egui::Key::N);
    // That was Mario's last number that can be opened: on to the next contact with one. Ana's is answered already.
    harness.get_by_label("+1 212 555 0134");
    key(&mut harness, egui::Key::Y);
    harness.get_by_label("Nothing left to check");
    harness.get_by_label("3 on WhatsApp, 2 not");
    assert_eq!(harness.get_all_by_label("1 can't be opened").count(), 2, "in the finished text and at the top");
    picture(&mut harness, "check-done.png");
    key(&mut harness, egui::Key::ArrowLeft);
    harness.get_by_label("Zoe Smith");
    key(&mut harness, egui::Key::ArrowLeft);
    harness.get_by_label("Ana Lizano");
    // The answers are there at the next start, and by number: Ana has Mario's.
    let harness = check_view(egui::Theme::Dark, &dir);
    harness.get_by_label("WhatsApp 5 of 6");
    harness.get_by_label("Nothing left to check");
}

#[test]
fn an_answer_is_changed_taken_back_and_undone() {
    let dir = scratch("check-undo");
    let mut harness = check_view(egui::Theme::Dark, &dir);
    let of = |harness: &Harness<'_, Option<AppState>>, n: &str| state(harness).numbers.on_whatsapp(n);
    press(&mut harness, "Yes, +506 8300 0130");
    press(&mut harness, "No, +506 8300 0130");
    assert_eq!(of(&harness, "+506 8300 0130"), Some(false));
    press(&mut harness, "No, +506 8300 0130");
    assert_eq!(of(&harness, "+506 8300 0130"), None);
    for expected in [Some(false), Some(true), None] {
        press(&mut harness, "Undo");
        assert_eq!(of(&harness, "+506 8300 0130"), expected);
    }
    assert!(harness.get_by_label("Undo").accesskit_node().is_disabled());
    // Deleting, then an answer, then a second deletion: one way back, the last first.
    press(&mut harness, "Delete +506 2200 0131");
    press(&mut harness, "Yes, +506 8300 0130");
    press(&mut harness, "Delete 800 000 0133");
    harness.get_by_label("Deleted 800 000 0133");
    picture(&mut harness, "check-deleted-dark.png");
    assert!(state(&harness).books[0].changed);
    // Put Back takes the latest deletion off Undo's list too, and shows the one before.
    press(&mut harness, "Put Back");
    harness.get_by_label("Deleted +506 2200 0131");
    press(&mut harness, "Undo");
    assert_eq!(of(&harness, "+506 8300 0130"), None);
    press(&mut harness, "Undo");
    assert_eq!(contacts(&harness), tico().contacts.as_slice());
    assert!(harness.query_by_label("Put Back").is_none() && harness.get_by_label("Undo").accesskit_node().is_disabled());
}

#[test]
fn a_contacts_last_number_can_be_deleted_and_comes_back() {
    let dir = scratch("check-last");
    let mut harness = check_view(egui::Theme::Light, &dir);
    press(&mut harness, "Next Unchecked ›");
    harness.get_by_label("Ana Lizano");
    press(&mut harness, "Delete +506 8300 0132");
    harness.get_by_label("Ana Lizano");
    press(&mut harness, "Put Back");
    assert_eq!(contacts(&harness), tico().contacts.as_slice());
    // Left and come back: the deleted number still has Put Back in the panel.
    press(&mut harness, "Delete +506 8300 0132");
    press(&mut harness, "Close");
    press(&mut harness, "Ana Lizano");
    press(&mut harness, "Put Back");
    assert_eq!(contacts(&harness), tico().contacts.as_slice());
}

#[test]
fn a_damaged_file_of_answers_is_set_aside_and_backups_bring_it_back() {
    let dir = scratch("check-damaged");
    let mut harness = check_view(egui::Theme::Light, &dir);
    press(&mut harness, "Yes, +506 8300 0130");
    press(&mut harness, "Close");
    // Opening the view again keeps a copy of what changed.
    press(&mut harness, "Toolbox");
    press(&mut harness, "Check Numbers");
    let copies = |dir: &std::path::Path| std::fs::read_dir(dir.join("backups")).map_or(0, |d| d.flatten().filter(|e| e.file_name().to_string_lossy().starts_with("number-answers-")).count());
    assert_eq!(copies(&dir), 1);
    std::fs::write(dir.join("number-answers.json"), "{ not json").unwrap();
    let mut harness = tico_window(egui::Theme::Light, &dir);
    harness.get_by_label("The recorded answers could not be read");
    press(&mut harness, "OK");
    let aside: Vec<_> = std::fs::read_dir(&*dir).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().contains("unreadable")).collect();
    assert_eq!(std::fs::read_to_string(aside[0].path()).unwrap(), "{ not json");
    // The copy is whole: it reads as the answers that were there.
    let copy = std::fs::read_dir(dir.join("backups")).unwrap().flatten().find(|e| e.file_name().to_string_lossy().starts_with("number-answers-")).unwrap();
    assert!(hco_core::answers::Answers::from_json(&std::fs::read_to_string(copy.path()).unwrap()).unwrap().get("+50683000130", "whatsapp").unwrap().yes);
}

#[test]
fn an_answer_that_cannot_be_kept_is_not_shown_as_kept() {
    let dir = scratch("check-unwritable");
    let mut harness = check_view(egui::Theme::Light, &dir);
    // A folder where the file should be: writing fails on every system.
    std::fs::create_dir_all(dir.join("number-answers.json/x")).unwrap();
    press(&mut harness, "Yes, +506 8300 0130");
    harness.get_by_label("WhatsApp 0 of 6");
    harness.get_by_label_contains("The answer was not kept");
}

#[test]
fn the_panel_and_the_filter_show_types_and_answers() {
    let dir = scratch("number-panel");
    let mut harness = check_view(egui::Theme::Light, &dir);
    press(&mut harness, "Yes, +506 8300 0130");
    press(&mut harness, "No, +506 2200 0131");
    press(&mut harness, "Close");
    press(&mut harness, "Mario Lizano");
    // The label says mobile already; the rest have their type.
    harness.get_by_label("on WhatsApp");
    harness.get_by_label("fixed line");
    harness.get_by_label("not on WhatsApp");
    harness.get_by_label("business line");
    picture(&mut harness, "number-panel.png");
    let shown = |harness: &Harness<'_, Option<AppState>>| ["Mario Lizano", "Ana Lizano", "Nadie", "Zoe Smith"].into_iter().filter(|n| harness.query_by_label(&format!("Tick {n}")).is_some()).collect::<Vec<_>>();
    use hco_core::filter::{Filter, Rule};
    for (rule, negate, expected) in [(Rule::Type(hco_core::numbers::NumberType::FixedOrMobile), false, vec!["Zoe Smith"]), (Rule::Type(hco_core::numbers::NumberType::Mobile), true, vec!["Nadie", "Zoe Smith"]), (Rule::WhatsApp(Some(false)), false, vec!["Mario Lizano"]), (Rule::WhatsApp(None), false, vec!["Mario Lizano", "Ana Lizano", "Zoe Smith"])] {
        harness.state_mut().as_mut().unwrap().filters = vec![Filter { rule, negate }];
        harness.state_mut().as_mut().unwrap().show_filters = true;
        harness.run();
        assert_eq!(shown(&harness), expected);
    }
    picture(&mut harness, "number-filter.png");
    // The bar stands above the list and the panel, its row in one line.
    let (value, minus) = (harness.get_by_label("WhatsApp: a number not checked").rect(), harness.get_by_label("Remove filter 1").rect());
    assert!(value.right() < minus.left() && minus.bottom() < harness.get_by_label("Edit").rect().top() && (value.center().y - minus.center().y).abs() < 2.0);
}

#[test]
fn both_views_fit_the_smallest_window() {
    let dir = scratch("check-small");
    let mut harness = check_view(egui::Theme::Dark, &dir);
    press(&mut harness, "Yes, +506 8300 0130");
    harness.set_size(egui::vec2(860.0, 440.0));
    harness.run();
    picture(&mut harness, "check-small-dark.png");
    let close = harness.get_by_label("Close").rect();
    for label in ["Yes, +506 8300 0130", "No, +506 8300 0130", "Open +506 8300 0130 in WhatsApp", "Delete +506 8300 0130", "Yes, +506 2200 0131", "Undo", "Next Unchecked ›"] {
        let rect = harness.get_by_label(label).rect();
        assert!(rect.left() > 0.0 && rect.right() < 860.0 && rect.bottom() <= close.bottom() + 1.0, "{label}: {rect:?}");
    }
    assert!(close.bottom() < 440.0);
    press(&mut harness, "Delete +506 2200 0131");
    picture(&mut harness, "check-small-deleted-dark.png");
    assert!(harness.get_by_label("Put Back").rect().bottom() < close.top());
    harness.set_size(egui::vec2(1000.0, 780.0));
    harness.run();
    press(&mut harness, "‹ Toolbox");
    // Every tool is in sight in a window of the usual size.
    for label in ["Delete Data", "Number Types"] {
        assert!(harness.get_by_role_and_label(egui::Role::Button, label).rect().bottom() < harness.get_by_label("Close").rect().top(), "{label}");
    }
    press(&mut harness, "Number Types");
    harness.set_size(egui::vec2(860.0, 440.0));
    harness.run();
    picture(&mut harness, "number-types-small-dark.png");
    harness.get_by_label("Answer: Any answer");
    let row = harness.get_by_label("Mario Lizano, +506 8300 0130").rect();
    assert!(row.bottom() <= harness.get_by_label("Close").rect().top(), "{row:?}");
    assert!(harness.get_by_label("Close").rect().bottom() < 440.0);
}

#[test]
fn put_back_belongs_to_its_own_contact_and_book() {
    let twins = || Book { id: Default::default(), name: "Twins.vcf".into(), path: None, format: Format::VCard3, contacts: vec![person("Ana", "555 0101", "a@example.org"), person("Ana", "555 0101", "a@example.org")], changed: false };
    let mut harness = window(egui::Theme::Light, move |state| state.add_book(twins()));
    harness.run();
    let select = |harness: &mut Harness<'_, Option<AppState>>, index: usize| {
        harness.state_mut().as_mut().unwrap().selected = Some(index);
        harness.run();
    };
    select(&mut harness, 0);
    press(&mut harness, "Delete 555 0101");
    select(&mut harness, 1);
    press(&mut harness, "Delete 555 0101");
    // Alike now, but each has its own number to put back.
    press(&mut harness, "Put Back");
    assert_eq!(phones_of(&harness), vec![vec![], vec!["555 0101"]]);
    select(&mut harness, 0);
    press(&mut harness, "Put Back");
    assert_eq!(phones_of(&harness), vec![vec!["555 0101"], vec!["555 0101"]]);
}

#[test]
fn the_lists_order_and_the_filter_bar_are_remembered() {
    use herbs_contacts_optimizer::ui::Sort;
    let dir = scratch("remember-list");
    let mut harness = tico_window(egui::Theme::Light, &dir);
    let s = harness.state_mut().as_mut().unwrap();
    s.remember_list();
    assert!(!dir.join("settings.txt").exists(), "nothing changed, nothing written");
    s.sort_by(Sort::Phone);
    s.sort_by(Sort::Phone);
    s.show_filters = true;
    s.remember_list();
    let harness = tico_window(egui::Theme::Light, &dir);
    let s = state(&harness);
    assert!(s.sort == Sort::Phone && s.descending && s.show_filters);
}

#[test]
fn a_file_that_is_gone_is_explained_in_words() {
    let mut harness = window(egui::Theme::Light, |state| state.open_path("/nowhere/Missing.vcf".into()));
    harness.run();
    harness.get_by_label_contains("The file isn't there any more.");
    assert!(harness.query_by_label_contains("os error").is_none());
}

#[test]
fn return_after_a_mouse_click_opens_and_never_takes_an_answer_back() {
    let dir = scratch("check-return");
    let mut harness = check_view(egui::Theme::Light, &dir);
    press(&mut harness, "Yes, +506 2200 0131");
    key_down(&mut harness, egui::Key::ArrowUp);
    harness.run();
    key_down(&mut harness, egui::Key::Enter);
    assert_eq!(opened(&harness).len(), 1, "it opens");
    harness.run();
    assert_eq!(state(&harness).numbers.on_whatsapp("+506 2200 0131"), Some(true));
}

#[test]
fn the_guessed_country_stays_while_contacts_go_and_come() {
    let dir = scratch("check-guess");
    let mut harness = check_view(egui::Theme::Light, &dir);
    press(&mut harness, "Yes, 8300 0132");
    // Most of what is left is American: the number keeps the country it was recorded under.
    let state_now = harness.state_mut().as_mut().unwrap();
    state_now.books[0].contacts.truncate(1);
    state_now.books[0].contacts[0].phones.retain(|p| p.value == "8300 0132");
    for n in 0..3 {
        state_now.books[0].contacts.push(person("Zed", &format!("+1 212 555 014{n}"), "z@example.org"));
    }
    harness.run();
    assert_eq!((state(&harness).numbers.country(), state(&harness).numbers.on_whatsapp("8300 0132")), (Some("CR"), Some(true)));
}

#[test]
fn the_answer_keys_do_nothing_under_a_question_or_in_an_emptied_book() {
    let dir = scratch("check-question");
    let mut harness = check_view(egui::Theme::Light, &dir);
    press(&mut harness, "Delete 8300");
    assert!(close_window(&mut harness));
    for key in [egui::Key::Y, egui::Key::N, egui::Key::O, egui::Key::ArrowRight] {
        key_down(&mut harness, key);
        assert!(opened(&harness).is_empty());
        harness.run();
    }
    assert!(answers_in(&dir).is_empty());
    press(&mut harness, "Cancel");
    harness.get_by_label("Mario Lizano");
    harness.state_mut().as_mut().unwrap().books[0].contacts.clear();
    harness.run();
    press(&mut harness, "Close");
    press(&mut harness, "Toolbox");
}

#[test]
fn the_new_dialogs_and_views_are_drawn_in_both_appearances() {
    for (theme, end) in [(egui::Theme::Light, ""), (egui::Theme::Dark, "-dark")] {
        let dir = scratch(&format!("pictures{end}"));
        let mut harness = check_view(theme, &dir);
        picture(&mut harness, &format!("check{end}.png"));
        press(&mut harness, "Yes, +506 8300 0130");
        press(&mut harness, "‹ Toolbox");
        press(&mut harness, "Number Types");
        picture(&mut harness, &format!("number-types{end}.png"));
        harness.set_size(egui::vec2(860.0, 440.0));
        harness.run();
        picture(&mut harness, &format!("number-types-small{end}.png"));
        let close = harness.get_by_label("Close").rect();
        for label in ["Mario Lizano, +506 8300 0130", "Mario Lizano and 1 other, 8300 0132"] {
            assert!(harness.get_by_label(label).rect().bottom() <= close.top(), "{label}");
        }
        let mut harness = window(theme, |state| state.add_book(sample()));
        harness.run();
        press(&mut harness, "Ana García");
        press(&mut harness, "Delete");
        picture(&mut harness, &format!("delete-contact{end}.png"));
        let mut harness = window(theme, |state| {
            state.add_book(sample());
            state.say("The app closed by mistake last time".into(), "What happened is in /data/crash-1-shown.txt. It stays on this computer and is sent nowhere.".into());
        });
        harness.run();
        picture(&mut harness, &format!("crash-report{end}.png"));
        let file = dir.join("Family.vcf");
        std::fs::write(&file, "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Ana\r\nEND:VCARD\r\n").unwrap();
        let data = dir.to_path_buf();
        let mut harness = window(theme, move |state| {
            state.data_dir = data.clone();
            state.open_path(file.clone());
        });
        harness.run();
        for _ in 0..2 {
            let state = harness.state_mut().as_mut().unwrap();
            state.books[0].changed = true;
            state.save();
        }
        harness.state_mut().as_mut().unwrap().restore_backup();
        harness.run();
        harness.get_by_label("Also the recorded answers");
        picture(&mut harness, &format!("restore{end}.png"));
        let mut harness = window(theme, |state| state.add_book(sample()));
        harness.set_size(egui::vec2(1100.0, 780.0));
        harness.run();
        press(&mut harness, "Ana García");
        picture(&mut harness, &format!("contacts-1100{end}.png"));
    }
}

fn chord(harness: &mut Harness<'_, Option<AppState>>, shift: bool, key: egui::Key) {
    harness.key_press_modifiers(egui::Modifiers { shift, ..egui::Modifiers::COMMAND }, key);
    harness.run();
}

#[test]
fn every_change_to_the_contacts_can_be_undone_and_done_again() {
    let mut harness = window(egui::Theme::Light, |state| state.add_book(sample()));
    harness.run();
    let start = sample().contacts;
    // A deletion, a number, an edit and a tool, each one step.
    press(&mut harness, "Chen Wei");
    press(&mut harness, "Delete");
    press(&mut harness, "Delete Contact");
    press(&mut harness, "Ana García");
    press(&mut harness, "Delete +34 600 111 222");
    press(&mut harness, "Edit");
    type_into(&mut harness, "First name", "Anna");
    press(&mut harness, "Save Contact");
    harness.state_mut().as_mut().unwrap().open_step(herbs_contacts_optimizer::toolbox::Kind::SimplifyNumbers);
    harness.run();
    harness.get_by_label_contains("Fix ").click();
    harness.run();
    let end = contacts(&harness).to_vec();
    let mut seen = vec![end.clone()];
    for _ in 0..4 {
        assert!(state(&harness).books[0].changed);
        chord(&mut harness, false, egui::Key::Z);
        seen.push(contacts(&harness).to_vec());
    }
    assert!(contacts(&harness) == start.as_slice() && !state(&harness).books[0].changed, "back to the start, nothing is unsaved");
    assert!(seen.windows(2).all(|pair| pair[0] != pair[1]), "every step was one change");
    chord(&mut harness, false, egui::Key::Z);
    assert_eq!(contacts(&harness), start.as_slice());
    for expected in seen.iter().rev().skip(1) {
        chord(&mut harness, true, egui::Key::Z);
        assert_eq!(contacts(&harness), expected.as_slice());
    }
    assert!(contacts(&harness) == end.as_slice() && state(&harness).books[0].changed);
    // A new change ends Redo.
    chord(&mut harness, false, egui::Key::Z);
    press(&mut harness, "Dana Müller");
    press(&mut harness, "Delete 0170 1234567");
    assert!(state(&harness).can_go(false).is_none() && state(&harness).can_go(true).is_some());
    for (theme, name) in [(egui::Theme::Light, "menu-undo.png"), (egui::Theme::Dark, "menu-undo-dark.png")] {
        let mut harness = main_window(theme);
        press(&mut harness, "Delete +34 600 111 222");
        press(&mut harness, "Main Menu");
        let edit = harness.query_all_by_label_contains("Edit").map(|node| node.rect()).find(|rect| rect.left() > 720.0 && rect.center().y > 85.0 && rect.center().y < 110.0).unwrap();
        harness.hover_at(edit.center());
        harness.run();
        harness.drag_at(edit.center());
        harness.drop_at(edit.center());
        harness.run();
        picture(&mut harness, name);
        for label in ["Undo", "Redo", "Copy To…", "Move To…"] {
            assert!(harness.query_all_by_label_contains(label).next().is_some(), "{label}");
        }
    }
}

#[test]
fn undo_belongs_to_its_own_address_book_and_not_to_text_fields_or_open_views() {
    let mut harness = window(egui::Theme::Dark, |state| {
        state.add_book(sample());
        state.add_book(sample());
    });
    harness.run();
    press(&mut harness, "Ana García");
    press(&mut harness, "Delete +34 600 111 222");
    // The other book of the same name has nothing to undo.
    harness.state_mut().as_mut().unwrap().current = 0;
    harness.run();
    assert!(state(&harness).can_go(true).is_none());
    chord(&mut harness, false, egui::Key::Z);
    assert_eq!(state(&harness).books[1].contacts[0].phones.len(), 1);
    harness.state_mut().as_mut().unwrap().current = 1;
    harness.state_mut().as_mut().unwrap().selected = Some(0);
    harness.run();
    // Typing in Search keeps the keys; so does an open view.
    harness.get_by_role(egui::Role::TextInput).focus();
    harness.run();
    chord(&mut harness, false, egui::Key::Z);
    assert_eq!(state(&harness).books[1].contacts[0].phones.len(), 1);
    press(&mut harness, "Toolbox");
    chord(&mut harness, false, egui::Key::Z);
    assert_eq!(state(&harness).books[1].contacts[0].phones.len(), 1);
    press(&mut harness, "Close");
    chord(&mut harness, false, egui::Key::Z);
    assert_eq!(state(&harness).books[1].contacts, sample().contacts);
}

#[test]
fn a_wizard_run_is_one_thing_to_undo_and_saving_moves_the_clean_point() {
    let dir = scratch("undo-save");
    let file = dir.join("Messy.vcf");
    std::fs::write(&file, hco_core::Format::VCard3.write(&messy().contacts).unwrap()).unwrap();
    let data = dir.to_path_buf();
    let mut harness = window(egui::Theme::Light, move |state| {
        state.data_dir = data.clone();
        state.open_path(file.clone());
    });
    harness.run();
    let start = contacts(&harness).to_vec();
    for label in ["Wizard", "Deselect All", "Capitalization", "Simplify Numbers", "Start"] {
        press(&mut harness, label);
    }
    for _ in 0..2 {
        harness.get_by_label_contains("Fix ").click();
        harness.run();
    }
    press(&mut harness, "Done");
    let wizard = contacts(&harness).to_vec();
    assert_ne!(wizard, start);
    harness.state_mut().as_mut().unwrap().save();
    harness.run();
    chord(&mut harness, false, egui::Key::Z);
    assert!(contacts(&harness) == start.as_slice() && state(&harness).books[0].changed, "the file has the wizard's changes: going back is unsaved");
    chord(&mut harness, true, egui::Key::Z);
    assert!(contacts(&harness) == wizard.as_slice() && !state(&harness).books[0].changed);
}

#[test]
fn deleting_the_last_unchecked_number_says_nothing_is_left() {
    let dir = scratch("check-gone");
    let mut harness = check_view(egui::Theme::Light, &dir);
    for number in ["+506 8300 0130", "+506 2200 0131", "8300 0132", "800 000 0133"] {
        press(&mut harness, &format!("Yes, {number}"));
    }
    press(&mut harness, "Next Unchecked ›");
    press(&mut harness, "Delete +1 212 555 0134");
    harness.get_by_label("Nothing left to check");
    harness.get_by_label("Put Back");
    // With all checked, changing an old answer stays on its contact.
    press(&mut harness, "‹ Previous");
    press(&mut harness, "‹ Previous");
    harness.get_by_label("Mario Lizano");
    press(&mut harness, "No, 800 000 0133");
    harness.get_by_label("Mario Lizano");
}

#[test]
fn telegram_is_checked_beside_whatsapp_with_its_own_keys_answers_and_filter() {
    for (theme, end) in [(egui::Theme::Light, ""), (egui::Theme::Dark, "-dark")] {
        let dir = scratch(&format!("telegram{end}"));
        let mut harness = check_view(theme, &dir);
        let of = |harness: &Harness<'_, Option<AppState>>, service, n: &str| state(harness).numbers.on(service, n);
        use hco_core::answers::Service::{Telegram, WhatsApp};
        harness.get_by_label("A Telegram No may only mean that the person hides from being found by number.");
        // Shift is Telegram's, and only Telegram's.
        let shift = |harness: &mut Harness<'_, Option<AppState>>, key| {
            // The pressed modifiers and the key in one frame, so what it opened can be read.
            let input = harness.input_mut();
            input.events.push(egui::Event::ModifiersChanged(egui::Modifiers::SHIFT));
            input.events.push(egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::SHIFT });
            harness.step();
            let urls = opened(harness);
            harness.input_mut().events.clear();
            harness.input_mut().events.push(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
            harness.step();
            harness.input_mut().events.clear();
            harness.run();
            urls
        };
        assert_eq!(shift(&mut harness, egui::Key::O), vec!["https://t.me/+50683000130"]);
        shift(&mut harness, egui::Key::N);
        assert_eq!((of(&harness, Telegram, "+506 8300 0130"), of(&harness, WhatsApp, "+506 8300 0130")), (Some(false), None));
        // WhatsApp is what Next looks for and this number has no answer in it: it stays.
        key(&mut harness, egui::Key::Y);
        assert_eq!(of(&harness, WhatsApp, "+506 8300 0130"), Some(true));
        picture(&mut harness, &format!("check-telegram{end}.png"));
        // Taking one back leaves the other, and Undo brings it back.
        press(&mut harness, "No, +506 8300 0130 on Telegram");
        assert_eq!((of(&harness, Telegram, "+506 8300 0130"), of(&harness, WhatsApp, "+506 8300 0130")), (None, Some(true)));
        press(&mut harness, "Undo");
        assert_eq!(of(&harness, Telegram, "+506 8300 0130"), Some(false));
        let kept = answers_in(&dir);
        assert!(kept.contains("telegram") && kept.contains("whatsapp"));
            // Only the notes have changed, by the answers' own lines.
        assert_eq!(without_answers(&harness), tico().contacts);
        assert!(state(&harness).books[0].changed);
        // Looking for both, a number is done when both have an answer.
        press(&mut harness, "Next: WhatsApp");
        press(&mut harness, "Both");
        press(&mut harness, "Yes, +506 2200 0131");
        shift(&mut harness, egui::Key::Y);
        assert_eq!(of(&harness, Telegram, "+506 2200 0131"), Some(true));
        // The views and the filter say what a No means.
        press(&mut harness, "‹ Toolbox");
        press(&mut harness, "Number Types");
        press(&mut harness, "Answers of: WhatsApp");
        press(&mut harness, "Telegram");
        harness.get_by_label("Mobile: 2, 0 on Telegram, 1 not, 1 not checked");
        harness.get_by_label("A Telegram No may only mean that the person hides from being found by number.");
        harness.get_by_label("not found on Telegram");
        picture(&mut harness, &format!("number-types-telegram{end}.png"));
        press(&mut harness, "Close");
        let s = harness.state_mut().as_mut().unwrap();
        s.filters = vec![hco_core::filter::Filter { rule: hco_core::filter::Rule::Telegram(Some(false)), negate: false }];
        s.show_filters = true;
        harness.run();
        harness.get_by_label("Telegram: a number not found on Telegram");
        assert!(harness.query_by_label("Tick Mario Lizano").is_some() && harness.query_by_label("Tick Zoe Smith").is_none());
        press(&mut harness, "Mario Lizano");
        assert!(harness.query_all_by_label("on WhatsApp").next().is_some() && harness.query_by_label("not found on Telegram").is_some(), "both answers in the panel");
        picture(&mut harness, &format!("panel-telegram{end}.png"));
    }
}

fn read_only(name: &str) -> Book {
    Book { format: Format::CsvOther, ..small(name, &["Olga"]) }
}

/// Three address books, the first one shown, with two contacts ticked and one selected.
fn main_window(theme: egui::Theme) -> Harness<'static, Option<AppState>> {
    let mut harness = window(theme, |state| {
        let mut book = sample();
        book.changed = true;
        book.contacts[2].emails[0].value = "chen.wei.oficina.principal@example.org".into();
        state.add_book(book);
        state.add_book(read_only("Old phone.csv"));
        state.add_book(small("Work.csv", &["Eve"]));
        state.current = 0;
        state.picked_books = [0].into();
        state.selected = Some(0);
        state.checked = [1, 5].into();
    });
    harness.run();
    harness
}

fn right_of(harness: &Harness<'_, Option<AppState>>, label: &str) -> egui::Rect {
    harness.get_by_role_and_label(egui::Role::Button, label).rect()
}

#[test]
fn the_main_window_is_as_approved() {
    for (theme, file) in [(egui::Theme::Light, "main-light.png"), (egui::Theme::Dark, "main-dark.png")] {
        let mut harness = main_window(theme);
        harness.get_by_label("6 contacts, 2 ticked, unsaved changes");
        harness.get_by_label("(read-only)");
        right_of(&harness, "Find Duplicates (1)");
        // Edit and Delete end at the panel's right edge, above the picture or initials.
        let (edit, delete) = (right_of(&harness, "Edit"), right_of(&harness, "Delete"));
        assert!(edit.right() < delete.left() && delete.right() > 960.0, "{edit:?} {delete:?}");
        assert_eq!(harness.get_all_by_label_contains(", picture or initials").count(), 6);
        harness.get_by_label("Picture of Ana García");
        // Merge stands at the sidebar's foot, grey with one address book chosen.
        let merge = harness.get_by_label("Merge Address Books");
        assert!(merge.accesskit_node().is_disabled() && merge.rect().top() > 650.0);
        picture(&mut harness, file);
        // With nothing selected the panel says so; with nothing ticked the bar is gone.
        harness.state_mut().as_mut().unwrap().selected = None;
        press(&mut harness, "Deselect All");
        harness.get_by_label("No contact selected");
        harness.get_by_label("6 contacts, unsaved changes");
        assert!(harness.query_by_label("Copy To…").is_none());
        picture(&mut harness, &file.replace("main", "main-none"));
    }
}

#[test]
fn the_main_window_fits_the_smallest_size() {
    for (theme, file) in [(egui::Theme::Light, "main-small.png"), (egui::Theme::Dark, "main-small-dark.png")] {
        let mut harness = main_window(theme);
        // 860 by 440 inside the test's own frame.
        harness.set_size(egui::vec2(876.0, 456.0));
        harness.run();
        harness.run();
        // Email goes first, whole; the count goes from Find Duplicates.
        assert!(harness.query_by_label("Email").is_none());
        right_of(&harness, "Find Duplicates");
        let bar: Vec<egui::Rect> = ["Copy To…", "Move To…", "Edit Ticked…", "Delete the ticked contacts", "Deselect All"].iter().map(|label| right_of(&harness, label)).collect();
        assert!(bar.windows(2).all(|pair| pair[0].right() < pair[1].left()) && bar[4].right() < 860.0, "{bar:?}");
        picture(&mut harness, file);
        {
            use hco_core::filter::{Field, Filter, Rule};
            let state = harness.state_mut().as_mut().unwrap();
            (state.show_filters, state.selected) = (true, None);
            state.checked.clear();
            state.filters = vec![Filter { rule: Rule::Text("lisbon".into()), negate: true }, Filter { rule: Rule::Has(Field::Email), negate: false }];
            harness.run();
            picture(&mut harness, &file.replace("main", "filters-two"));
            right_of(&harness, "Filter (2)");
            harness.state_mut().as_mut().unwrap().checked = [1, 5].into();
        }
        // The filter bar too, however many filters there are: the list keeps some room.
        harness.state_mut().as_mut().unwrap().show_filters = true;
        for _ in 0..12 {
            use hco_core::filter::{Filter, Rule};
            harness.state_mut().as_mut().unwrap().filters.push(Filter { rule: Rule::Text(String::new()), negate: false });
        }
        harness.run();
        picture(&mut harness, &file.replace("main", "filters"));
        assert!(right_of(&harness, "Done").right() > 800.0 && right_of(&harness, "Done").bottom() < right_of(&harness, "Copy To…").top() - 40.0);
    }
}

#[test]
fn delete_in_the_panel_is_about_its_contact_even_with_others_ticked() {
    let mut harness = main_window(egui::Theme::Light);
    press(&mut harness, "Delete");
    harness.get_by_label("Delete this contact?");
    press(&mut harness, "Cancel");
    press(&mut harness, "Delete the ticked contacts");
    harness.get_by_label("Delete the 2 ticked contacts?");
    press(&mut harness, "Cancel");
    press(&mut harness, "Edit Ticked…");
    harness.get_by_label("Edit 2 Contacts");
    press(&mut harness, "Cancel");
    press(&mut harness, "Delete");
    press(&mut harness, "Delete Contact");
    assert_eq!(names(&harness, 0), ["Bob Stone", "Chen Wei", "chen  WEI", "Dana Müller", "Bob Stone"]);
    assert_eq!(state(&harness).checked, [0, 4].into(), "the ticks stay on their contacts");
}

fn names(harness: &Harness<'_, Option<AppState>>, book: usize) -> Vec<String> {
    state(harness).books[book].contacts.iter().map(Contact::name).collect()
}

#[test]
fn ticked_contacts_are_copied_and_undo_takes_them_back_in_both() {
    for (theme, file) in [(egui::Theme::Light, "copy-to.png"), (egui::Theme::Dark, "copy-to-dark.png")] {
        let mut harness = main_window(theme);
        press(&mut harness, "Copy To…");
        harness.get_by_label("Copy 2 Contacts To");
        assert!(harness.get_by_label("Old phone.csv (read-only)").accesskit_node().is_disabled());
        picture(&mut harness, file);
        press(&mut harness, "Cancel");
        assert_eq!(names(&harness, 2), ["Eve"]);
        press(&mut harness, "Copy To…");
        press(&mut harness, "Copy");
        assert_eq!(names(&harness, 2), ["Eve", "Bob Stone", "Bob Stone"]);
        assert!(names(&harness, 0).len() == 6 && state(&harness).books[2].changed && state(&harness).current == 0);
        harness.get_by_label("Copied 2 contacts to Work.csv.");
        // Undone from either side.
        for at in [0, 2] {
            harness.state_mut().as_mut().unwrap().current = at;
            harness.run();
            chord(&mut harness, false, egui::Key::Z);
            assert!(names(&harness, 2) == ["Eve"] && !state(&harness).books[2].changed);
            chord(&mut harness, true, egui::Key::Z);
            assert_eq!(names(&harness, 2).len(), 3);
        }
    }
}

#[test]
fn moving_is_one_step_in_both_address_books() {
    let mut harness = main_window(egui::Theme::Dark);
    press(&mut harness, "Move To…");
    picture(&mut harness, "move-to-dark.png");
    let mut harness = main_window(egui::Theme::Light);
    let before = state(&harness).books[0].contacts.clone();
    press(&mut harness, "Move To…");
    picture(&mut harness, "move-to.png");
    press(&mut harness, "Move");
    let moved = (names(&harness, 0), names(&harness, 2));
    assert_eq!(moved, (vec!["Ana García".into(), "Chen Wei".into(), "chen  WEI".into(), "Dana Müller".into()], vec!["Eve".into(), "Bob Stone".into(), "Bob Stone".into()]));
    assert!(state(&harness).checked.is_empty());
    // Undone from either side, both go back; redone, both go forward.
    for at in [0, 2] {
        harness.state_mut().as_mut().unwrap().current = at;
        harness.run();
        chord(&mut harness, false, egui::Key::Z);
        assert!(state(&harness).books[0].contacts == before && names(&harness, 2) == ["Eve"]);
        chord(&mut harness, true, egui::Key::Z);
        assert_eq!((names(&harness, 0), names(&harness, 2)), moved);
    }
    // Changed there since: nothing is taken back on one side only, so no contact is lost or doubled.
    harness.state_mut().as_mut().unwrap().selected = Some(0);
    harness.run();
    press(&mut harness, "Delete 555 0100");
    harness.state_mut().as_mut().unwrap().current = 0;
    harness.run();
    chord(&mut harness, false, egui::Key::Z);
    assert_eq!((names(&harness, 0), names(&harness, 2)), moved);
    harness.get_by_label("Take back what was done since in Work.csv first.");
    harness.state_mut().as_mut().unwrap().current = 2;
    harness.run();
    chord(&mut harness, false, egui::Key::Z);
    chord(&mut harness, false, egui::Key::Z);
    assert!(state(&harness).books[0].contacts == before && names(&harness, 2) == ["Eve"]);
}

#[test]
fn with_the_other_address_book_closed_undo_never_loses_moved_contacts() {
    for (closed, kept) in [(2, "source"), (0, "target")] {
        let mut harness = main_window(egui::Theme::Light);
        press(&mut harness, "Move To…");
        press(&mut harness, "Move");
        let shown = 2 - closed;
        harness.state_mut().as_mut().unwrap().current = shown;
        harness.run();
        harness.state_mut().as_mut().unwrap().books.remove(closed);
        let at = if closed == 0 { 1 } else { 0 };
        harness.state_mut().as_mut().unwrap().current = at;
        harness.state_mut().as_mut().unwrap().picked_books = [at].into();
        harness.run();
        chord(&mut harness, false, egui::Key::Z);
        // Where they came from they return; where they went they stay, as the other file is gone from here.
        assert_eq!(names(&harness, at).iter().filter(|n| *n == "Bob Stone").count(), 2, "{kept}");
    }
}

#[test]
fn many_later_changes_on_one_side_never_lose_moved_contacts() {
    for busy in [0, 2] {
        let mut harness = main_window(egui::Theme::Light);
        press(&mut harness, "Move To…");
        press(&mut harness, "Move");
        for n in 0..51 {
            harness.state_mut().as_mut().unwrap().books[busy].contacts[0].note = format!("{n}");
            harness.run();
        }
        // Undone from the other side: what was moved is still somewhere.
        harness.state_mut().as_mut().unwrap().current = 2 - busy;
        harness.run();
        chord(&mut harness, false, egui::Key::Z);
        let bobs = |at: usize| names(&harness, at).iter().filter(|n| *n == "Bob Stone").count();
        assert!(bobs(0) + bobs(2) >= 2, "{busy}");
    }
}

#[test]
fn contacts_go_to_a_new_address_book() {
    let mut harness = main_window(egui::Theme::Light);
    press(&mut harness, "Move To…");
    press(&mut harness, "New Address Book");
    press(&mut harness, "Move");
    assert_eq!(names(&harness, 3), ["Bob Stone", "Bob Stone"]);
    assert_eq!(state(&harness).books[3].name, "New Address Book");
    assert!(state(&harness).books[3].changed && names(&harness, 0).len() == 4);
    chord(&mut harness, false, egui::Key::Z);
    assert!(names(&harness, 3).is_empty() && names(&harness, 0).len() == 6 && !state(&harness).books[3].changed);
}

#[test]
fn contacts_move_out_of_a_read_only_address_book_too() {
    let mut harness = main_window(egui::Theme::Light);
    press(&mut harness, "Old phone.csv");
    press(&mut harness, "Tick Olga");
    press(&mut harness, "Copy To…");
    press(&mut harness, "Copy");
    assert_eq!(names(&harness, 0).len(), 7);
}

#[test]
fn put_back_is_the_same_step_as_undoing_the_deletion() {
    let mut harness = window(egui::Theme::Light, |state| {
        state.add_book(sample());
        state.selected = Some(0);
    });
    harness.run();
    let start = sample().contacts;
    press(&mut harness, "Delete +34 600 111 222");
    press(&mut harness, "Put Back");
    assert!(contacts(&harness) == start.as_slice() && state(&harness).can_go(true).is_none() && !state(&harness).books[0].changed);
    // Done again, it can be put back again.
    chord(&mut harness, true, egui::Key::Z);
    press(&mut harness, "Put Back");
    assert!(contacts(&harness) == start.as_slice() && state(&harness).can_go(true).is_none());
    // With another change made since, that change stays the one to undo.
    press(&mut harness, "Delete +34 600 111 222");
    harness.state_mut().as_mut().unwrap().selected = Some(4);
    harness.run();
    press(&mut harness, "Delete 0170 1234567");
    harness.state_mut().as_mut().unwrap().selected = Some(0);
    harness.run();
    press(&mut harness, "Put Back");
    assert!(phones_of(&harness)[0].len() == 2 && phones_of(&harness)[4].is_empty());
    chord(&mut harness, false, egui::Key::Z);
    assert!(contacts(&harness) == start.as_slice() && state(&harness).can_go(true).is_none() && !state(&harness).books[0].changed);
    // Deleted in the panel, put back in the check: the same step too.
    press(&mut harness, "Delete +34 600 111 222");
    press(&mut harness, "Toolbox");
    harness.get_by_role_and_label(egui::Role::Button, "Number Types").click();
    harness.run();
    press(&mut harness, "Check Numbers");
    press(&mut harness, "Put Back");
    press(&mut harness, "Close");
    while harness.query_by_label("Close").is_some() {
        press(&mut harness, "Close");
    }
    assert!(contacts(&harness) == start.as_slice() && state(&harness).can_go(true).is_none());
}

#[test]
fn the_check_shows_three_rows_in_the_smallest_window() {
    let dir = scratch("check-three");
    let mut harness = check_view(egui::Theme::Light, &dir);
    // The test's frame takes 8 points on each side of the real window's 860 by 440.
    harness.set_size(egui::vec2(876.0, 456.0));
    harness.run();
    let third = harness.get_by_label("Yes, 8300 0132 on Telegram").rect();
    let line = harness.get_by_label("Close").rect().top();
    assert!(third.bottom() < line - 8.0, "{third:?} {line}");
    picture(&mut harness, "check-small.png");
}

fn drop_file(harness: &mut Harness<'_, Option<AppState>>, file: &std::path::Path) {
    harness.state_mut().as_mut().unwrap().take_files(vec![file.to_path_buf()]);
    harness.run();
}

#[test]
fn a_file_waits_while_a_question_or_view_is_open() {
    let dir = scratch("drop");
    let file = dir.join("Other.vcf");
    std::fs::write(&file, Format::VCard3.write(&[person("Olga", "555 0900", ""), person("Otto", "555 0901", "")]).unwrap()).unwrap();
    let open: [&[&str]; 5] = [&["Delete"], &["Delete the ticked contacts"], &["Edit Ticked…"], &["Edit"], &["Toolbox", "Capitalization"]];
    for labels in open {
        let mut harness = main_window(egui::Theme::Light);
        for label in labels {
            press(&mut harness, label);
        }
        drop_file(&mut harness, &file);
        assert!(state(&harness).current == 0 && state(&harness).books.len() == 3, "{labels:?}");
        harness.get_by_label_contains("Other.vcf opens once");
        // Shortcuts rest too: none may bring another address book or question under this one.
        for k in [egui::Key::N, egui::Key::D, egui::Key::F] {
            chord(&mut harness, false, k);
        }
        assert!(!state(&harness).no_dialog() && state(&harness).current == 0);
        for _ in 0..3 {
            if !state(&harness).no_dialog() {
                harness.key_press(egui::Key::Escape);
                harness.run();
            }
        }
        harness.run();
        assert_eq!(state(&harness).books.last().unwrap().name, "Other.vcf", "{labels:?}");
        assert_eq!(names(&harness, 0).len(), 6);
    }
    // The question's own contact is deleted, and only then the file opens.
    let mut harness = main_window(egui::Theme::Light);
    press(&mut harness, "Delete");
    drop_file(&mut harness, &file);
    press(&mut harness, "Delete Contact");
    harness.run();
    assert!(names(&harness, 0).len() == 5 && !names(&harness, 0).contains(&"Ana García".to_string()));
    assert!(names(&harness, 3) == ["Olga", "Otto"] && state(&harness).current == 3);
}

#[test]
fn edit_ticked_contacts_fits_the_smallest_window_and_stays_readable_under_the_quit_question() {
    let mut harness = main_window(egui::Theme::Dark);
    harness.set_size(egui::vec2(876.0, 456.0));
    harness.run();
    press(&mut harness, "Edit Ticked…");
    harness.run();
    picture(&mut harness, "bulk-edit-small-dark.png");
    for label in ["Edit 2 Contacts", "Change 2 Contacts", "Cancel"] {
        let rect = harness.get_by_label(label).rect();
        assert!(rect.top() > 0.0 && rect.bottom() < 448.0, "{label}: {rect:?}");
    }
    type_into(&mut harness, "Company", "Apex");
    assert!(close_window(&mut harness));
    harness.run();
    picture(&mut harness, "quit-over-edit-small-dark.png");
    press(&mut harness, "Cancel");
    harness.set_size(egui::vec2(1000.0, 780.0));
    harness.run();
    assert!(close_window(&mut harness));
    harness.run();
    picture(&mut harness, "quit-over-edit-dark.png");
    let question = harness.get_by_label("Quit without saving?").rect();
    assert!(question.top() > harness.get_by_label("Company").rect().bottom() + 10.0, "{question:?}");
}

#[test]
fn number_types_smallest_window_has_nothing_over_anything() {
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let dir = scratch(&format!("types-small-{theme:?}"));
        let mut harness = tico_window(theme, &dir);
        press(&mut harness, "Toolbox");
        press(&mut harness, "Number Types");
        harness.set_size(egui::vec2(876.0, 456.0));
        harness.run();
        picture(&mut harness, &format!("number-types-smallest-{}.png", if theme == egui::Theme::Light { "light" } else { "dark" }));
        let (country, service) = (harness.get_by_label_contains("Country: ").rect(), harness.get_by_label_contains("Answers of: ").rect());
        assert!(country.right() < service.left() && service.right() < harness.get_by_role_and_label(egui::Role::Button, "Check Numbers").rect().left(), "{country:?} {service:?}");
    }
}

#[test]
fn the_smallest_window_shows_a_sets_preview_at_once() {
    let mut harness = merging_cafes(egui::Theme::Light);
    harness.set_size(egui::vec2(876.0, 456.0));
    harness.run();
    picture(&mut harness, "merge-set-smallest.png");
    press(&mut harness, "Select");
    press(&mut harness, "Previous");
    press(&mut harness, "Preview");
    harness.run();
    picture(&mut harness, "merge-set-small-preview-light.png");
    let footer = harness.get_by_label("Close").rect().top();
    assert!(harness.get_by_label("MERGED CONTACT, FROM 4").rect().bottom() < footer - 40.0);
    press(&mut harness, "Preview");
    harness.get_by_label("Merge A y A, 555 0111");
}

#[test]
fn a_row_of_a_merge_by_hand_has_one_value() {
    let harness = step(herbs_contacts_optimizer::toolbox::Kind::ManualMerging);
    harness.get_by_label("+34 (600) 111-222");
    assert!(harness.query_by_label_contains("+34 (600) 111-222, ").is_none());
}

/// Every step and view in both appearances, for a look.
#[test]
fn everything_is_drawn_in_light_and_dark() {
    use herbs_contacts_optimizer::toolbox::Kind;
    for (theme, end) in [(egui::Theme::Light, "light"), (egui::Theme::Dark, "dark")] {
        for kind in [Kind::InnerDuplicates, Kind::Similar, Kind::Merging, Kind::ManualMerging, Kind::Invalid, Kind::Missing, Kind::FillNames, Kind::TidyNames, Kind::TidyBusiness, Kind::Capitalization, Kind::CountryCodes, Kind::SimplifyNumbers, Kind::SearchReplace, Kind::MassDelete, Kind::MassDeleteData] {
            let mut harness = window(theme, move |state| {
                state.add_book(messy());
                state.open_step(kind);
            });
            harness.run();
            picture(&mut harness, &format!("all-{}-{end}.png", kind.title().replace(' ', "-").to_lowercase()));
        }
        let mut harness = window(theme, |_| {});
        harness.run();
        picture(&mut harness, &format!("all-welcome-{end}.png"));
        let mut harness = main_window(theme);
        press(&mut harness, "Edit");
        harness.get_by_label("Display name").focus();
        harness.run();
        picture(&mut harness, &format!("all-editor-{end}.png"));
        press(&mut harness, "Cancel");
        harness.state_mut().as_mut().unwrap().picked_books = [0, 1, 2].into();
        harness.run();
        picture(&mut harness, &format!("all-books-selected-{end}.png"));
        // A hover text.
        harness.get_by_label("Copy To…").hover();
        harness.run_steps(60);
        picture(&mut harness, &format!("all-hover-{end}.png"));
    }
}

#[test]
fn the_menu_rests_under_a_form_and_a_waiting_file_is_asked_about() {
    let dir = scratch("waiting");
    let good = dir.join("Good.vcf");
    std::fs::write(&good, Format::VCard3.write(&[person("Olga", "555 0900", "")]).unwrap()).unwrap();
    let mut harness = main_window(egui::Theme::Light);
    harness.state_mut().as_mut().unwrap().books[0].changed = false;
    press(&mut harness, "Delete");
    let menu = harness.get_by_role_and_label(egui::Role::Button, "Main Menu").rect().center();
    harness.hover_at(menu);
    harness.drag_at(menu);
    harness.drop_at(menu);
    harness.run();
    assert!(harness.query_by_label("Restore Backup…").is_none());
    if state(&harness).no_dialog() {
        press(&mut harness, "Delete");
    }
    drop_file(&mut harness, &good);
    // Quitting now would lose the file without a word: it asks.
    assert!(close_window(&mut harness));
    harness.get_by_label("1 file is still waiting to be opened.");
    press(&mut harness, "Cancel");
    harness.get_by_label("Delete this contact?");
    press(&mut harness, "Cancel");
    harness.run();
    assert_eq!(state(&harness).books.last().unwrap().name, "Good.vcf");
    // Several at once: each that can't be opened says so, and the others open.
    harness.state_mut().as_mut().unwrap().take_files(vec![dir.join("One.vcf"), dir.join("Two.vcf"), good]);
    harness.run();
    let before = state(&harness).books.len();
    for name in ["One.vcf", "Two.vcf"] {
        harness.get_by_label_contains(&format!("“{name}” could not be opened"));
        press(&mut harness, "OK");
        harness.run();
    }
    assert_eq!(state(&harness).books.len(), before + 1);
}

#[test]
fn hover_texts_and_the_small_form_are_drawn() {
    use herbs_contacts_optimizer::toolbox::Kind;
    for (kind, name) in [(Kind::ManualMerging, "hover-merge-by-hand.png"), (Kind::Similar, "hover-similar.png")] {
        let mut harness = step(kind);
        harness.get_all_by_label("555 0100").next().unwrap().hover();
        harness.run_steps(60);
        harness.get_by_label("555 0100, bob@example.org");
        picture(&mut harness, name);
    }
    let mut harness = main_window(egui::Theme::Light);
    harness.set_size(egui::vec2(876.0, 456.0));
    harness.run();
    press(&mut harness, "Edit Ticked…");
    harness.run();
    picture(&mut harness, "bulk-edit-small-light.png");
}

#[test]
fn a_contact_is_deleted_from_the_check_after_asking_and_undo_brings_it_back() {
    for (theme, end) in [(egui::Theme::Light, "light"), (egui::Theme::Dark, "dark")] {
        let dir = scratch(&format!("check-delete-{end}"));
        let mut harness = check_view(theme, &dir);
        let start = contacts(&harness).to_vec();
        let people = |harness: &Harness<'_, Option<AppState>>| contacts(harness).iter().map(Contact::name).collect::<Vec<_>>();
        // Cancel, and Return, keep it, with everything as it was.
        press(&mut harness, "Yes, +506 8300 0130");
        press(&mut harness, "Delete +506 2200 0131");
        let with_number_gone = contacts(&harness).to_vec();
        press(&mut harness, "Delete Contact");
        harness.get_by_label("Delete this contact?");
        picture(&mut harness, &format!("check-delete-contact-{end}.png"));
        press(&mut harness, "Cancel");
        press(&mut harness, "Delete Contact");
        key(&mut harness, egui::Key::Enter);
        assert_eq!(contacts(&harness), with_number_gone.as_slice());
        harness.get_by_label("Mario Lizano");
        // Deleted: only that one, and the check goes on to the next with something to check.
        press(&mut harness, "Delete Contact");
        harness.query_all_by_label("Delete Contact").last().unwrap().click();
        harness.run();
        assert!(!people(&harness).contains(&"Mario Lizano".to_string()) && contacts(&harness).len() == start.len() - 1);
        harness.get_by_label("Ana Lizano");
        assert!(state(&harness).books[0].changed);
        // Something done after it, then all of it taken back, the last first.
        press(&mut harness, "Delete +506 8300 0132");
        for _ in 0..2 {
            press(&mut harness, "Undo");
        }
        assert_eq!(contacts(&harness), with_number_gone.as_slice());
        harness.get_by_label("Mario Lizano");
        for _ in 0..2 {
            press(&mut harness, "Undo");
        }
        assert_eq!(contacts(&harness), start.as_slice());
        assert!(state(&harness).numbers.on_whatsapp("+506 8300 0130").is_none());
        // Closed with nothing changed, nothing is unsaved; deleted and closed, the main Undo has it as one step.
        press(&mut harness, "Close");
        assert!(!state(&harness).books[0].changed);
        press(&mut harness, "Toolbox");
        press(&mut harness, "Check Numbers");
        press(&mut harness, "Delete Contact");
        harness.query_all_by_label("Delete Contact").last().unwrap().click();
        harness.run();
        press(&mut harness, "Close");
        assert_eq!(contacts(&harness).len(), start.len() - 1);
        chord(&mut harness, false, egui::Key::Z);
        assert_eq!(contacts(&harness), start.as_slice());
    }
}

#[test]
fn every_contact_deleted_from_the_check_can_still_be_undone_there_and_ticks_stay() {
    let dir = scratch("check-delete-all");
    let mut harness = tico_window(egui::Theme::Light, &dir);
    let start = contacts(&harness).to_vec();
    let all: std::collections::HashSet<usize> = (0..start.len()).collect();
    harness.state_mut().as_mut().unwrap().checked = all.clone();
    harness.run();
    press(&mut harness, "Toolbox");
    press(&mut harness, "Check Numbers");
    let mut deleted = 0;
    while let Some(button) = harness.query_by_label("Delete Contact") {
        button.click();
        harness.run();
        harness.query_all_by_label("Delete Contact").last().unwrap().click();
        harness.run();
        deleted += 1;
        if harness.query_by_label("‹ Previous").is_some_and(|b| !b.accesskit_node().is_disabled()) && harness.query_by_label("Nothing left to check").is_some() {
            press(&mut harness, "‹ Previous");
        }
        assert!(deleted <= start.len());
    }
    assert!(deleted > 1 && contacts(&harness).len() == start.len() - deleted);
    for _ in 0..deleted {
        press(&mut harness, "Undo");
    }
    assert_eq!(contacts(&harness), start.as_slice());
    assert_eq!(state(&harness).checked, all);
}

#[test]
fn delete_contact_fits_the_checks_smallest_window() {
    let dir = scratch("check-delete-small");
    let mut harness = check_view(egui::Theme::Dark, &dir);
    harness.set_size(egui::vec2(876.0, 456.0));
    harness.run();
    let (delete, country) = (harness.get_by_label("Delete Contact").rect(), harness.get_by_label_contains("Country: ").rect());
    assert!(delete.right() < 868.0 && (delete.right() < country.left() || country.right() < delete.left()), "{delete:?} {country:?}");
    picture(&mut harness, "check-smallest-dark.png");
}

#[test]
fn a_contact_is_edited_from_the_check_and_comes_back_to_it() {
    for (theme, end) in [(egui::Theme::Light, "light"), (egui::Theme::Dark, "dark")] {
        let dir = scratch(&format!("check-edit-{end}"));
        let mut harness = check_view(theme, &dir);
        let start = contacts(&harness).to_vec();
        // A number's label changes right in its row.
        press(&mut harness, "Label of +506 2200 0131: home");
        picture(&mut harness, &format!("check-label-{end}.png"));
        press(&mut harness, "work");
        assert_eq!(contacts(&harness)[0].phones[1].kind, "work");
        assert!(contacts(&harness)[0].phones[0] == start[0].phones[0] && state(&harness).books[0].changed);
        harness.get_by_label("Label of +506 2200 0131: work");
        // The keys stay the check's own afterwards, on the number whose label it was.
        key(&mut harness, egui::Key::Y);
        assert_eq!(state(&harness).numbers.on_whatsapp("+506 2200 0131"), Some(true));
        // The editor, left without saving: nothing changed.
        press(&mut harness, "Edit Contact");
        type_into(&mut harness, "First name", "Nobody");
        press(&mut harness, "Cancel");
        harness.get_by_label("Check Numbers");
        assert_eq!(contacts(&harness)[0].first, start[0].first);
        // Saved: the check shows the contact as it is now.
        press(&mut harness, "Edit Contact");
        type_into(&mut harness, "Display name", "Marito");
        picture(&mut harness, &format!("check-editor-{end}.png"));
        press(&mut harness, "Save Contact");
        harness.get_by_label("Check Numbers");
        assert_eq!(contacts(&harness)[0].display_name, "Mario LizanoMarito");
        // Taken back one at a time: the edit, the answer, the label.
        press(&mut harness, "Undo");
        assert_eq!(contacts(&harness)[0].phones[1].kind, "work");
        assert_eq!(contacts(&harness)[0].display_name, start[0].display_name);
        press(&mut harness, "Undo");
        press(&mut harness, "Undo");
        assert_eq!(contacts(&harness), start.as_slice());
        press(&mut harness, "Close");
        assert!(!state(&harness).books[0].changed);
    }
}

#[test]
fn edits_deletions_and_put_back_in_the_check_never_lose_a_number() {
    let dir = scratch("check-mixed");
    let mut harness = check_view(egui::Theme::Light, &dir);
    let start = contacts(&harness).to_vec();
    press(&mut harness, "Delete +506 2200 0131");
    press(&mut harness, "Label of +506 8300 0130: mobile");
    press(&mut harness, "work");
    press(&mut harness, "Label of +506 8300 0130: work");
    harness.query_all_by_label("mobile").rfind(|node| node.accesskit_node().role() == egui::Role::Button).unwrap().click();
    harness.run();
    assert_eq!(contacts(&harness)[0].phones[0], start[0].phones[0]);
    press(&mut harness, "Put Back");
    assert_eq!(contacts(&harness), start.as_slice());
    press(&mut harness, "Edit Contact");
    type_into(&mut harness, "Display name", "Marito");
    press(&mut harness, "Save Contact");
    press(&mut harness, "Delete Contact");
    harness.query_all_by_label("Delete Contact").last().unwrap().click();
    harness.run();
    while !harness.get_by_label("Undo").accesskit_node().is_disabled() {
        press(&mut harness, "Undo");
    }
    assert_eq!(contacts(&harness), start.as_slice());
}

#[test]
fn the_smallest_check_still_shows_whole_numbers_beside_their_labels() {
    let dir = scratch("check-label-small");
    let mut harness = check_view(egui::Theme::Light, &dir);
    harness.set_size(egui::vec2(876.0, 456.0));
    harness.run();
    let (edit, delete) = (harness.get_by_label("Edit Contact").rect(), harness.get_by_label("Delete Contact").rect());
    assert!(edit.right() < delete.left() && delete.right() < 868.0);
    let third = harness.get_by_label("Yes, 8300 0132 on Telegram").rect();
    assert!(third.bottom() < harness.get_by_label("Close").rect().top() - 8.0);
    picture(&mut harness, "check-smallest-light.png");
}

fn note(harness: &Harness<'_, Option<AppState>>, index: usize) -> String {
    contacts(harness)[index].note.clone()
}

#[test]
fn answers_go_into_the_notes_and_follow_every_change() {
    let dir = scratch("notes");
    let mut harness = tico_window(egui::Theme::Light, &dir);
    harness.state_mut().as_mut().unwrap().books[0].contacts[0].note = "Mine\nWhatsApp: +506 8300 0130: call after six".into();
    harness.run();
    press(&mut harness, "Toolbox");
    press(&mut harness, "Check Numbers");
    let start = contacts(&harness).to_vec();
    let mine = note(&harness, 0);
    let body = |harness: &Harness<'_, Option<AppState>>, index: usize| note(harness, index).lines().filter(|line| !line.starts_with("Checked on ")).collect::<Vec<_>>().join("\n");
    press(&mut harness, "Yes, +506 8300 0130");
    assert!(note(&harness, 0).starts_with(&format!("{mine}\n\n\nChecked on ")));
    assert_eq!(body(&harness, 0), format!("{mine}\n\n\nWhatsApp: +506 8300 0130 yes"));
    press(&mut harness, "No, +506 8300 0130 on Telegram");
    assert_eq!(body(&harness, 0), format!("{mine}\n\n\nWhatsApp: +506 8300 0130 yes\nTelegram: +506 8300 0130 no"));
    assert!(state(&harness).books[0].changed);
    // A number in two contacts: both notes have it.
    press(&mut harness, "Yes, 8300 0132");
    assert!(body(&harness, 0).contains("WhatsApp: +506 8300 0130 yes, +506 8300 0132 yes"));
    assert_eq!(body(&harness, 1), "WhatsApp: +506 8300 0132 yes");
    // Changed, then taken back; the user's own text and the look-alike line stay.
    press(&mut harness, "No, 8300 0132");
    assert_eq!(body(&harness, 1), "WhatsApp: +506 8300 0132 no");
    press(&mut harness, "No, 8300 0132");
    assert!(note(&harness, 1).is_empty() && note(&harness, 0).starts_with(&mine));
    // A number deleted takes its answers with it; put back, they come back.
    let before = note(&harness, 0);
    press(&mut harness, "Delete +506 8300 0130");
    assert_eq!(note(&harness, 0), mine);
    press(&mut harness, "Yes, +506 2200 0131");
    press(&mut harness, "Put Back");
    assert!(body(&harness, 0).contains("+506 2200 0131 yes") && body(&harness, 0).contains("+506 8300 0130 yes") && body(&harness, 0).contains("Telegram: +506 8300 0130 no"));
    press(&mut harness, "Undo");
    assert_eq!(note(&harness, 0), before);
    while !harness.get_by_label("Undo").accesskit_node().is_disabled() {
        press(&mut harness, "Undo");
    }
    assert_eq!(contacts(&harness), start.as_slice());
    // The card shows them.
    press(&mut harness, "Yes, +506 8300 0130");
    press(&mut harness, "No, +506 8300 0130 on Telegram");
    press(&mut harness, "Close");
    press(&mut harness, "Mario Lizano");
    picture(&mut harness, "card-notes.png");
    for (label, name) in [("Edit Contact", "hover-check-edit.png"), ("Delete Contact", "hover-check-delete.png"), ("Label of +506 2200 0131: home", "hover-check-label.png")] {
        let mut harness = check_view(egui::Theme::Dark, &dir);
        press(&mut harness, "Close");
        press(&mut harness, "Mario Lizano");
        picture(&mut harness, "card-notes-dark.png");
        press(&mut harness, "Toolbox");
        press(&mut harness, "Check Numbers");
        harness.get_by_label(label).hover();
        harness.run_steps(60);
        picture(&mut harness, name);
    }
}

#[test]
fn answers_recorded_before_go_into_the_notes_when_the_check_opens() {
    let dir = scratch("notes-before");
    let mut harness = check_view(egui::Theme::Dark, &dir);
    press(&mut harness, "Yes, +506 8300 0130");
    press(&mut harness, "Yes, 8300 0132");
    // Another start, with the same contacts as their file has them: nothing in the notes yet.
    let mut harness = tico_window(egui::Theme::Dark, &dir);
    let start = contacts(&harness).to_vec();
    assert!(start.iter().all(|c| !c.note.contains("WhatsApp")));
    press(&mut harness, "Toolbox");
    press(&mut harness, "Check Numbers");
    harness.get_by_label("The recorded answers are now in the notes of 2 contacts.");
    assert!(note(&harness, 0).contains("+506 8300 0130 yes, +506 8300 0132 yes") && note(&harness, 1).contains("+506 8300 0132 yes"));
    // Opening again adds nothing twice; one step of the main Undo takes it all out.
    let with = contacts(&harness).to_vec();
    press(&mut harness, "Close");
    press(&mut harness, "Toolbox");
    press(&mut harness, "Check Numbers");
    assert!(contacts(&harness) == with.as_slice() && harness.get_by_label("Undo").accesskit_node().is_disabled());
    press(&mut harness, "Close");
    chord(&mut harness, false, egui::Key::Z);
    assert_eq!(contacts(&harness), start.as_slice());
    // In the check itself, Undo does too.
    press(&mut harness, "Toolbox");
    press(&mut harness, "Check Numbers");
    press(&mut harness, "Undo");
    assert_eq!(contacts(&harness), start.as_slice());
    // An answer another computer wrote, about a number with none here, stays.
    press(&mut harness, "Close");
    harness.state_mut().as_mut().unwrap().books[0].contacts[0].note = "Checked on 02/01/2026\nWhatsApp: +506 2200 0131 no".into();
    harness.run();
    press(&mut harness, "Toolbox");
    press(&mut harness, "Check Numbers");
    assert!(note(&harness, 0).contains("WhatsApp: +506 2200 0131 no, +506 8300 0130 yes"));
    // They survive a file of each kind that holds notes.
    for format in Format::WRITABLE {
        let (_, back) = hco_core::read(&format.write(contacts(&harness)).unwrap()).unwrap();
        assert!(back.iter().any(|c| c.note == note(&harness, 0)), "{}", format.label());
    }
}

/// The contacts as they are but for the answers' lines in their notes.
fn without_answers(harness: &Harness<'_, Option<AppState>>) -> Vec<Contact> {
    contacts(harness).iter().cloned().map(|mut c| { c.note = hco_core::answers::without_answers(&c.note); c }).collect()
}

#[test]
fn esc_and_quit_over_the_check_keep_it_and_lose_nothing() {
    let dir = scratch("check-esc");
    let mut harness = check_view(egui::Theme::Dark, &dir);
    press(&mut harness, "Yes, +506 8300 0130");
    let with = contacts(&harness).to_vec();
    // The delete question, left with Esc; then with the window's close button over it.
    press(&mut harness, "Delete Contact");
    key(&mut harness, egui::Key::Escape);
    harness.get_by_label("Check Numbers");
    press(&mut harness, "Delete Contact");
    assert!(close_window(&mut harness));
    press(&mut harness, "Cancel");
    harness.get_by_label("Delete this contact?");
    press(&mut harness, "Cancel");
    // The editor: typed text is asked about, and Esc drops it and goes back.
    press(&mut harness, "Edit Contact");
    type_into(&mut harness, "First name", "Typed");
    assert!(close_window(&mut harness));
    harness.get_by_label("What you typed in the open form is not kept yet. It is lost if you quit now.");
    press(&mut harness, "Cancel");
    harness.get_by_label("Save Contact");
    key(&mut harness, egui::Key::Escape);
    harness.get_by_label("Check Numbers");
    assert_eq!(contacts(&harness), with.as_slice());
    press(&mut harness, "Undo");
    assert!(contacts(&harness)[0].note.is_empty());
}

#[test]
fn esc_in_an_open_menu_closes_only_the_menu() {
    let dir = scratch("esc-menu");
    let mut harness = check_view(egui::Theme::Light, &dir);
    press(&mut harness, "Delete 800 000 0133");
    for menu in ["Label of +506 2200 0131: home", "Next: WhatsApp"] {
        press(&mut harness, menu);
        assert!(egui::Popup::is_any_open(&harness.ctx), "{menu}");
        key(&mut harness, egui::Key::Escape);
        assert!(!egui::Popup::is_any_open(&harness.ctx), "{menu}");
        harness.get_by_label("Check Numbers");
        assert!(!harness.get_by_label("Undo").accesskit_node().is_disabled());
    }
    // In the editor too: what is typed stays.
    press(&mut harness, "Edit Contact");
    type_into(&mut harness, "First name", "Typed");
    harness.query_all_by_label_contains("Phone type: ").next().unwrap().click();
    harness.run();
    assert!(egui::Popup::is_any_open(&harness.ctx));
    key(&mut harness, egui::Key::Escape);
    harness.get_by_label("Save Contact");
    key(&mut harness, egui::Key::Escape);
    harness.get_by_label("Check Numbers");
    key(&mut harness, egui::Key::Escape);
    assert!(state(&harness).no_dialog());
}

#[test]
fn a_number_gets_a_label_of_its_own_in_the_check() {
    for (theme, end) in [(egui::Theme::Light, "light"), (egui::Theme::Dark, "dark")] {
        let dir = scratch(&format!("check-own-{end}"));
        let mut harness = check_view(theme, &dir);
        let start = contacts(&harness).to_vec();
        let field = |harness: &mut Harness<'_, Option<AppState>>, text: &str| {
            harness.get_by_label("Custom label").focus();
            harness.run();
            harness.event(egui::Event::Text(text.into()));
            harness.run();
        };
        // Typed, with letters that are the check's own keys; Return keeps it.
        press(&mut harness, "Label of +506 2200 0131: home");
        assert!(harness.get_by_label("Use Label").accesskit_node().is_disabled());
        field(&mut harness, "  Beach house, yes & no ");
        picture(&mut harness, &format!("check-own-label-{end}.png"));
        key(&mut harness, egui::Key::Enter);
        assert!(!egui::Popup::is_any_open(&harness.ctx));
        assert_eq!(contacts(&harness)[0].phones[1].kind, "Beach house, yes & no");
        assert!(state(&harness).books[0].changed && state(&harness).numbers.on_whatsapp("+506 2200 0131").is_none() && opened(&harness).is_empty());
        press(&mut harness, "Label of +506 2200 0131: Beach house, yes & no");
        picture(&mut harness, &format!("check-own-label-kept-{end}.png"));
        harness.get_by_label("Use Label").hover();
        harness.run_steps(60);
        picture(&mut harness, &format!("hover-own-label-use-{end}.png"));
        harness.get_by_label("Custom label").hover();
        harness.run_steps(60);
        picture(&mut harness, &format!("hover-own-label-field-{end}.png"));
        key(&mut harness, egui::Key::Escape);
        harness.get_by_label("Check Numbers");
        // Offered again for the next number; the button keeps a new one too.
        press(&mut harness, "Label of +506 8300 0130: mobile");
        harness.query_all_by_label("Beach house, yes & no").rfind(|node| node.accesskit_node().role() == egui::Role::Button).unwrap().click();
        harness.run();
        assert_eq!(contacts(&harness)[0].phones[0].kind, "Beach house, yes & no");
        press(&mut harness, "Label of 8300 0132: work");
        field(&mut harness, "Boat");
        press(&mut harness, "Use Label");
        assert_eq!(contacts(&harness)[0].phones[2].kind, "Boat");
        // Esc drops what is typed; spaces alone are no label.
        press(&mut harness, "Label of 8300 0132: Boat");
        field(&mut harness, "Never");
        key(&mut harness, egui::Key::Escape);
        harness.get_by_label("Check Numbers");
        key(&mut harness, egui::Key::Escape);
        if state(&harness).no_dialog() {
            press(&mut harness, "Toolbox");
            press(&mut harness, "Check Numbers");
        }
        press(&mut harness, "Label of 800 000 0133: work");
        field(&mut harness, "   ");
        key(&mut harness, egui::Key::Enter);
        assert!(contacts(&harness)[0].phones[2].kind == "Boat" && contacts(&harness)[0].phones[3].kind == "work");
        key(&mut harness, egui::Key::Escape);
        // It stays through a file of each vCard kind.
        for format in [Format::VCard3, Format::VCard4, Format::JCard, Format::XCard, Format::CsvGoogle, Format::Xlsx] {
            let (_, back) = hco_core::read(&format.write(contacts(&harness)).unwrap()).unwrap();
            assert!(back.iter().any(|c| c.phones.iter().any(|p| p.kind == "Beach house, yes & no")), "{}: {:?}", format.label(), back[0].phones);
        }
        press(&mut harness, "Close");
        for _ in 0..4 {
            chord(&mut harness, false, egui::Key::Z);
        }
        assert_eq!(contacts(&harness), start.as_slice());
    }
}

#[test]
fn the_label_menu_fits_the_smallest_window_however_many_labels_there_are() {
    for (theme, end) in [(egui::Theme::Light, "light"), (egui::Theme::Dark, "dark")] {
    let dir = scratch(&format!("check-own-small-{end}"));
    let mut harness = check_view(theme, &dir);
    for n in 0..30 {
        harness.state_mut().as_mut().unwrap().books[0].contacts[3].phones.push(Typed::new(&format!("Own label {n}"), &format!("+1 212 555 {n:04}")));
    }
    harness.set_size(egui::vec2(876.0, 456.0));
    harness.run();
    press(&mut harness, "Label of +506 8300 0130: mobile");
    harness.run();
    picture(&mut harness, &format!("check-own-label-small-{end}.png"));
    let (field, button) = (harness.get_by_label("Custom label").rect(), harness.get_by_label("Use Label").rect());
    assert!(field.top() > 8.0 && field.bottom() < 448.0 && button.bottom() < 448.0, "{field:?} {button:?}");
    }
}

# Working in Herb's Contacts Optimizer

Notes for coding agents working in this repository: what is particular to this project.
The spec is `SPECIFICATION.md`; `bugs.md` and `enhancements.md` are at the root.
Changes go through a branch and a pull request. The name is tentative.

## What it is

A desktop contacts cleaner (duplicates, merging, repairs, moving contacts between files) for
macOS first, then Linux and Windows, in Rust.

- Layout: Cargo workspace: `core/` (`hco-core`: contact model, formats, optimization rules; no window
  code) and `app/` (`herbs-contacts-optimizer`: the egui/eframe window; `src/ui.rs` draws everything).
- Reference app: Contacts Optimizer for Android (Compelson). This app does the same jobs but is written from
  scratch: never copy that app's code, texts, artwork or data. Study notes stay in `.investigation/`
  (untracked).

## Build, test, install

- `cargo test --workspace` and `cargo clippy --workspace --all-targets`.
- The window tests (`app/tests/window.rs`) draw the window off screen with `egui_kittest`, click by
  accessibility label, and save pictures to `target/pictures/` (with each control's place and size in `NAME.controls.json`): look at them after any change to the window.
  They open no window and touch nothing on the desktop.
- `scripts/check.sh [mac linux windows]` tests the last commit on all three machines (`-w` sends the working
  tree); logs in `.build/check/`. `linux/scripts/build.sh [--install]` (on Linux) makes the Flatpak;
  `windows\scripts\build.ps1` (on Windows) makes the one `.exe` and copies it to the Desktop. `check.sh`
  reaches the two machines through Master Control (`mc-exec`) as `linux` and `windows`; other names go in an
  untracked `.hosts` file (`LINUX_HOST=…`, `WINDOWS_HOST=…`). A machine marked down (`slot.py down`) is skipped as
  "skipped (down), owed" and its check added to the agent queue's `owed-checks.md` (`scripts/check-down-test.mjs`); with `-w` nothing is owed,
  and a run where every machine asked for is down says "nothing ran".
- `macos/scripts/build.sh [--install]` makes `dist/Herb's Contacts Optimizer.app` (and copies it to
  `/Applications` unless the app is running).
- `scripts/mutants.sh [--all | -f FILE]` runs cargo-mutants on `hco-core` (the branch's changes against `main` by
  default) and lists the mutants no test caught; a report, never a merge blocker. It takes the Mac's slot five mutants at a time (`MUTANTS_CHUNK`), one job, each process capped at 4 GB, so whoever waits for the slot goes next; keep it that way (`node --test scripts/mutants-test.mjs`).
- The version is `VERSION` plus the commits since it changed (`scripts/version.sh`), baked in by `app/build.rs`.

## Where things are

- `core/src`: `lib.rs` (`Format`: recognising, naming and writing every format; a new one goes in there and
  into `Format::WRITABLE`), `vcard.rs`, `csv.rs` (Google and Outlook layouts), `xlsx.rs`, `ldif.rs`,
  `cards.rs` (jCard and xCard, both by way of vCard lines), `optimize.rs` (the rules), `countries.rs`
  (+ `countries_data.rs`, made by `scripts/countries.py`; sources in `THIRD-PARTY.md`).
  The app works on contact files only: no accounts, servers or network code.
- `app/src`: `theme.rs` (Finder's colours for both appearances, and nothing else of Finder: the layout
  and the shapes are the app's own; take colours from `theme::of(ui)`, never hard-code them), `ui.rs` (window, list, sidebar, dialogs), `toolbox.rs` (steps and wizard), `editor.rs`,
  `bulk.rs`.
- The Toolbox, its steps, the wizard and the editor are work views, not dialogs: `work_view` draws them in the
  main area and `editor_view` in the contact's panel, each through `ui::pane` (Esc leaves); `working()` rests the
  toolbar, the address books and the list meanwhile. Confirmations and the rest stay `ui::modal` dialogs.
- `scripts/mark-done.py "text" "note"` adds a platform note to one line of `enhancements.md`.
- The toolbar is identical on all three systems: Search and Filter at the left; Open to New Contact at the right,
  then Keep on Top and ☰ at the right end (dunkelherzmann's picture, 2026-11-30). Every system keeps its own title bar; don't run
  the toolbar up into the Mac's title bar again. Shared design rules win over older notes here unless he says otherwise.

## Traps

- The off-screen tests fail a widget without a name for screen readers (a `ComboBox` without a label, a
  bare `Checkbox`): give it one with `response.widget_info(...)`.
- Anything that changes the contacts must clear `selected` and `checked`: both hold positions.
- A test or build on Windows that never ends, or a `window-*.exe` that will not link (LNK1104): look for a
  message box in the desktop session (`mctl windows windows`); a stuck test keeps its `.exe` open.
- Starting the Windows `.exe` through `mctl exec` fails on the spaces in its name: use the `master-control`
  MCP `exec` with `argv`. On Windows the window's controls can be pressed by name. In the Linux Flatpak, try `find`/`press`
  by name first (Master Control reads Flatpak apps since master-control#44, checked on Herb's Terminal's egui
  Flatpak); click by position only when `tree` comes back empty.
- egui 0.37 differs from older examples: `eframe::App::ui(&mut self, ui, frame)`, `egui::Panel::top/left/…`
  with `.show(ui, …)`, `egui::Id::unique`, `egui::Role`. Read the crate source in `~/.cargo/registry` before
  trusting memory.
- The off-screen tests panic on a character no installed font has (☰ did): draw icons with the painter.
- A dialog sizes itself to its content, so a scrolling list inside one must have a fixed height
  (`ui::list`): a self-sizing list made the dialog creep upward for dozens of frames, and a click landed on
  the row below.
- Window tests: a name in a dialog is usually also in the list behind it, so pick by role
  (`get_by_role_and_label(egui::Role::CheckBox, …)`); to type, `focus()`, `run()`, then `type_text`.
- `get_by_label` panics when a label appears twice (two "Nothing found." rows in the wizard summary): count
  repeats with `get_all_by_label(label).count()`. A new Toolbox `Kind` in `WIZARD_STEPS` also needs the
  `[Kind; N]` array length and the wizard test's "STEP x OF N" line bumped.
- On Windows an instant synthetic click (Master Control `click`) is lost on an item in an egui popup (a
  combo box's list, a menu): use `drag` from the point to one pixel beside it, which holds the button long
  enough. Ordinary buttons take the instant click. A button made with `.selected(…)` is a toggle for
  assistive tools: `toggle` it, since `press` does nothing there.
- The 8-point margin around the test pictures is the test harness's own frame, not the app's.
- On Windows the window tests draw with the graphics chip (`graphics()` in `app/tests/window.rs`): Windows' software
  renderer loses its device or crashes with many tests at once on the Pocket 4.
- `check.sh` unpacks the other machines' copy with `tar -m`: without it the files keep their commit's date, look
  old to cargo, and cargo runs test programs built from an earlier commit's folder.
- Linux and Windows draw with Inter, wider than the Mac's font. Before a three-machine round, run the window tests once on the
  Mac with the font line in `theme.rs` swapped for `Inter-Variable.ttf` (then put it back): it shows cut text in a minute.
- `Painter::with_clip_rect` can only shrink: to paint a whole list row from its first cell use `across_painter`.
- In egui `RichText::strong()` only changes the colour: a heavier weight needs `.variation("wght", 600.0)`, which works
  because both fonts are variable (SF on the Mac, `app/assets/Inter-Variable.ttf` elsewhere). An egui `ScrollArea` is
  never shorter than 64 points unless given `min_scrolled_height` (`ui::list` passes its height).
- A work view's body goes inside `ui::list(ui, available - FOOTER, …)`: content that overflows grows the panel, and the
  footer (placed from `ui.max_rect()`) leaves the window. Test new views at 860 × 440 (`harness.set_size`). A widget
  clipped out of view is not in the test's tree, so `get_by_label` panics on it. The harness isn't a Mac: shortcuts in
  its pictures read Ctrl.

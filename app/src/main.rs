#![cfg_attr(windows, windows_subsystem = "windows")]

use herbs_contacts_optimizer::{ui::AppState, APP_NAME, ICON_PNG};

struct Window {
    state: AppState,
    /// Keep on Top as the system was last told.
    on_top: Option<bool>,
    #[cfg(target_os = "linux")]
    answer: std::sync::Arc<std::sync::Mutex<Option<herbs_contacts_optimizer::keep_on_top::Outcome>>>,
}

#[cfg(target_os = "macos")]
unsafe extern "C" {
    /// `macos/window.m`: while something is unsaved, ⌘Q and the Dock's Quit ask as the window's button does.
    fn hco_set_unsaved(unsaved: bool);
    /// `macos/window.m`: Keep on Top over other apps' full-screen windows too.
    fn hco_float_over_full_screen(on: bool);
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.state.draw(ui);
        self.follow_keep_on_top(ui.ctx());
        self.state.remember_list();
        #[cfg(target_os = "macos")]
        unsafe {
            hco_set_unsaved(self.state.unsaved());
        }
    }
}

impl Window {
    /// Tells the system whenever Keep on Top changes, and once at the start. On GNOME the app's own helper does it.
    fn follow_keep_on_top(&mut self, ctx: &egui::Context) {
        let on = self.state.keep_on_top;
        if self.on_top != Some(on) {
            #[cfg(target_os = "linux")]
            let chosen_now = self.on_top.is_some();
            self.on_top = Some(on);
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(if on { egui::WindowLevel::AlwaysOnTop } else { egui::WindowLevel::Normal }));
            #[cfg(target_os = "macos")]
            unsafe {
                hco_float_over_full_screen(on);
            }
            #[cfg(target_os = "linux")]
            {
                let (answer, ctx) = (self.answer.clone(), ctx.clone());
                std::thread::spawn(move || {
                    let outcome = herbs_contacts_optimizer::keep_on_top::apply(on);
                    if chosen_now {
                        *answer.lock().unwrap() = Some(outcome);
                        ctx.request_repaint();
                    }
                });
            }
        }
        // What the user needs to know about a change they made, once nothing else is open.
        #[cfg(target_os = "linux")]
        if self.state.no_dialog() {
            let outcome = self.answer.lock().unwrap().take();
            if let Some((title, text)) = outcome.as_ref().and_then(herbs_contacts_optimizer::keep_on_top::message) {
                self.state.say(title, text);
                ctx.request_repaint();
            }
        }
    }
}

/// `--self-check`: proves the built program starts and its core works, without opening a window.
fn self_check() -> bool {
    let card = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Self Check\r\nTEL:600 111 222\r\nEND:VCARD\r\n";
    let read = hco_core::read(card.as_bytes());
    let ok = matches!(&read, Ok((hco_core::Format::VCard3, contacts)) if contacts.len() == 1 && contacts[0].name() == "Self Check")
        && hco_core::Format::WRITABLE.iter().all(|format| read.as_ref().is_ok_and(|(_, contacts)| format.write(contacts).is_some_and(|bytes| hco_core::read(&bytes).is_ok_and(|(found, back)| found == *format && back.len() == 1))))
        && hco_core::countries::COUNTRIES.len() > 200;
    println!("{APP_NAME} {} self-check: {}", herbs_contacts_optimizer::VERSION, if ok { "passed" } else { "FAILED" });
    ok
}

fn main() -> eframe::Result {
    if std::env::args().any(|arg| arg == "--self-check") {
        std::process::exit(if self_check() { 0 } else { 1 });
    }
    if std::env::args().any(|arg| arg == "--read-os-accounts") {
        std::process::exit(herbs_contacts_optimizer::osaccounts::diagnostic());
    }
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(APP_NAME)
        .with_app_id("org.herbscontactsoptimizer.app")
        .with_inner_size([1100.0, 780.0])
        .with_min_inner_size([860.0, 440.0]);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(ICON_PNG) {
        viewport = viewport.with_icon(icon);
    }
    // Every system draws its own title bar, so the toolbar below it is the same on all three.
    // The window's size, place and panel widths are kept in the app's own folder.
    let data_dir = herbs_contacts_optimizer::ui::default_data_dir();
    herbs_contacts_optimizer::crash::install(data_dir.clone());
    let mut options = eframe::NativeOptions { viewport, persistence_path: Some(data_dir.join("window.ron")), ..Default::default() };
    herbs_contacts_optimizer::graphics(&mut options.wgpu_options.wgpu_setup);
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|cc| {
            let mut state = AppState::new(&cc.egui_ctx);
            state.load_settings();
            if let Some(report) = herbs_contacts_optimizer::crash::last(&state.data_dir) {
                state.say("The app closed by mistake last time".into(), format!("What happened is in {}. It stays on this computer and is sent nowhere.", report.display()));
            }
            for path in std::env::args_os().skip(1).filter(|arg| !arg.to_string_lossy().starts_with("--")) {
                state.open_path(path.into());
            }
            Ok(Box::new(Window {
                state,
                on_top: None,
                #[cfg(target_os = "linux")]
                answer: Default::default(),
            }))
        }),
    )
}

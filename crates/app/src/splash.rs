//! rosm's start-up splash: what its cards hold (loading of the files given at start, then start actions and
//! recent files) and what its choices do. The cards themselves are in the `ui` crate.

use crate::app::App;
use crate::icons::icon;
use crate::keymap::Action;
use i18n::tr;
use ui::splash::{Card, Choice, StartItem, Welcome};
pub use ui::splash::{recent_files_from_string, recent_files_to_string, remember, unix_now, RecentFile};

pub const LOGO: egui::ImageSource<'static> = egui::include_image!("../assets/logo/rosm.svg");

pub struct Splash {
    /// Files given on the command line: the card shows their loading, then closes (the user chose what to open).
    files_at_start: usize,
    /// "Show at startup": the welcome card follows the loading. The loading itself is always shown.
    welcome: bool,
}

impl Splash {
    pub fn new(files_at_start: usize, welcome: bool) -> Splash {
        Splash { files_at_start, welcome }
    }
}

#[derive(Clone, Copy)]
enum Start {
    Run(Action),
    Recover,
}

pub fn splash_ui(app: &mut App, ctx: &egui::Context) {
    // the editor's window is on screen from its second frame: the card below replaces the native one
    if ctx.cumulative_frame_nr() >= 1 {
        crate::splash_native::close();
    }
    let Some(splash) = &app.splash else { return };
    let loading = splash.files_at_start > 0 && !app.loading_files.is_empty();
    if !loading && (splash.files_at_start > 0 || !splash.welcome) {
        app.splash = None;
        return;
    }
    let choice = if loading {
        let total = splash.files_at_start.max(app.loading_files.len());
        let status = tr!("Loading {file}…", file = app.loading_files.first().cloned().unwrap_or_default());
        ui::splash::show(ctx, &LOGO, Card::Loading { status: &status, progress: (total - app.loading_files.len(), total) })
    } else {
        // the name of a private server can be longer than the column
        let download_label = if app.net.server.is_openstreetmap() { tr!("Download from OSM…") } else { Action::Download.label() };
        let run = |icon, label, action| StartItem { icon, label, shortcut: app.keymap.text(ctx, action), choice: Start::Run(action), unavailable: None };
        let starts = vec![
            run(icon!("add"), tr!("New layer"), Action::NewLayer),
            run(icon!("open"), tr!("Open file…"), Action::Open),
            run(icon!("download"), download_label, Action::Download),
            StartItem {
                icon: icon!("history"),
                label: tr!("Recover last session"),
                shortcut: String::new(),
                choice: Start::Recover,
                unavailable: app.autosaves_to_recover.is_empty().then(|| tr!("Nothing to recover: the last session ended without unsaved changes")),
            },
        ];
        let welcome = Welcome {
            starts,
            backdrop: None,
            recent_heading: tr!("Recent files"),
            no_recent: tr!("No recent files"),
            recent_files: &app.recent_files,
            recent_icon: icon!("layers"),
            hide_extension: false,
            links: &[
                (tr!("Release notes"), "https://github.com/mariusvn/ROSM/releases"),
                (tr!("OSM wiki"), "https://wiki.openstreetmap.org/"),
                (tr!("Report a bug"), "https://github.com/mariusvn/ROSM/issues"),
            ],
            show_at_startup: &mut app.splash_at_start,
        };
        ui::splash::show(ctx, &LOGO, Card::Welcome(welcome))
    };
    let Some(choice) = choice else { return };
    app.splash = None;
    match choice {
        Choice::Start(Start::Run(action)) => app.pending.push(action),
        Choice::Start(Start::Recover) => app.restore_autosaves(ctx),
        Choice::OpenRecent(path) => {
            if path.exists() {
                app.open(ctx, path, None);
            } else {
                app.error(tr!("{path} no longer exists", path = path.display()));
                app.recent_files.retain(|recent| recent.path != path);
            }
        }
        Choice::Dismiss => {}
    }
}

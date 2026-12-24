// Release builds are a Windows GUI program: no console window opens with them (debug builds keep theirs).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod carto_style;
mod carto_symbols;
mod connection;
mod download;
mod edit3d;
mod polygons;
mod filters;
mod french;
mod gpx;
mod imagery_sources;
mod josm_style;
mod keymap;
mod labels;
mod lean;
#[cfg(target_os = "macos")]
mod mac;
mod map;
mod measurement;
mod navigation;
mod net;
mod notes;
mod panels;
mod preferences;
mod preview;
mod relations;
mod remote;
mod render;
mod script;
mod splash;
mod style;
mod tools_ui;
mod building3d;
mod render3d;
mod validation;
mod view3d;

use std::path::PathBuf;
use ui::{dialog, icons, imagery, splash_native, theme, view};

/// From the `VERSION` file at the root of the repository (bumped at each release).
pub const VERSION: &str = include_str!("../../../VERSION").trim_ascii();

#[derive(Default)]
pub struct Args {
    pub files: Vec<PathBuf>,
    /// Render, save a PNG of the window and quit (visual checks).
    pub screenshot: Option<PathBuf>,
    /// Objects to select at start ("w123,n45").
    pub select: Option<String>,
    /// Actions to run once the data is loaded (keymap ids, comma separated).
    pub exec: Vec<String>,
    pub size: Option<[f32; 2]>,
    /// Synthetic input (see script.rs).
    pub script: Option<String>,
    /// Start view: latitude, longitude, zoom level (whole web-map levels, as on openstreetmap.org).
    pub view: Option<(f64, f64, i32)>,
    /// Imagery source id to show, and whether the data layers are hidden (comparisons with tiles).
    pub imagery: Option<String>,
    pub no_data: bool,
    /// Show the start-up splash in an automated run (checks); it stays off there otherwise.
    pub splash: bool,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args::default();
    let mut words = std::env::args().skip(1);
    while let Some(word) = words.next() {
        match word.as_str() {
            "--screenshot" => args.screenshot = Some(words.next().ok_or("--screenshot <png>")?.into()),
            "--script" => args.script = Some(words.next().ok_or("--script \"click 10 10; key A\"")?),
            "--select" => args.select = Some(words.next().ok_or("--select w1,n2")?),
            "--exec" => args.exec = words.next().ok_or("--exec Action,Action")?.split(',').map(str::to_string).collect(),
            "--theme" => crate::style::set_theme(if words.next().as_deref() == Some("carto") { crate::style::Theme::Carto } else { crate::style::Theme::Josm }),
            // set before the window opens, so it wins over the language saved in the settings
            "--lang" => i18n::set_language(words.next().as_deref().and_then(i18n::Language::from_code).ok_or("--lang en|fr")?),
            "--view" => {
                let values: Vec<f64> = words.next().ok_or("--view lat,lon,zoom")?.split(',').filter_map(|value| value.parse().ok()).collect();
                let [lat, lon, zoom] = values[..] else { return Err("--view lat,lon,zoom".into()) };
                args.view = Some((lat, lon, zoom as i32));
            }
            "--imagery" => args.imagery = Some(words.next().ok_or("--imagery osm")?),
            "--no-data" => args.no_data = true,
            "--splash" => args.splash = true,
            "--size" => {
                let size = words.next().ok_or("--size 1600x1000")?;
                let (width, height) = size.split_once('x').ok_or("--size 1600x1000")?;
                args.size = Some([width.parse().map_err(|_| "bad width")?, height.parse().map_err(|_| "bad height")?]);
            }
            "--bench" => {
                let path = words.next().ok_or("--bench <file.osm>")?;
                let read_area = words.next().map(|bbox| bbox.split(',').filter_map(|value| value.parse().ok()).collect::<Vec<f64>>());
                bench(&path, read_area.and_then(|bbox| bbox.try_into().ok()));
                std::process::exit(0);
            }
            _ if word.starts_with("--") => return Err(format!("unknown option {word}")),
            _ => args.files.push(word.into()),
        }
    }
    Ok(args)
}

/// Load + index + tessellation timings without a window.
fn bench(path: &str, read_area: Option<[f64; 4]>) {
    let start = std::time::Instant::now();
    let mut dataset = osm::read_file(std::path::Path::new(path), read_area).unwrap_or_else(|e| panic!("{e:#}"));
    let (read_time, parse_time) = (std::time::Duration::ZERO, start.elapsed());
    let tessellation_start = std::time::Instant::now();
    let (tiles, segments) = render::bench_tessellate(&mut dataset);
    let tessellation_time = tessellation_start.elapsed();
    println!(
        "{path}: {} nodes, {} ways, {} relations, upload {}\n  read {:?}, parse+index {:?}, tessellate {:?} ({tiles} tiles, {segments} segments)",
        dataset.nodes.len(),
        dataset.ways.len(),
        dataset.relations.len(),
        if dataset.upload_allowed { "allowed" } else { "blocked" },
        read_time,
        parse_time,
        tessellation_time
    );
}

/// eframe restores a window from its outer position, which for a maximized window is a few pixels off its
/// screen ((-8, -8) on Windows); its check against each screen then accepts a neighbouring screen too and moves
/// the window there. The inner position lies inside the right screen: (x, y) in pixels, when saved maximized.
fn saved_maximized_inner_position(window_ron: &str) -> Option<[f32; 2]> {
    let field = |map: &ron::Map, name: &str| map.get(&ron::Value::String(name.to_string())).cloned();
    let ron::Value::Map(window) = ron::from_str::<ron::Value>(window_ron).ok()? else { return None };
    if field(&window, "maximized") != Some(ron::Value::Bool(true)) {
        return None;
    }
    let Some(ron::Value::Option(Some(position))) = field(&window, "inner_position_pixels") else { return None };
    let ron::Value::Map(position) = *position else { return None };
    let coordinate = |name: &str| match field(&position, name) {
        Some(ron::Value::Number(number)) => Some(number.into_f64() as f32),
        _ => None,
    };
    Some([coordinate("x")?, coordinate("y")?])
}

/// Pixels to the points a window position is given in, at the scale of the screen under them.
fn logical_position(pixels: [f32; 2]) -> egui::Pos2 {
    #[cfg(windows)]
    // SAFETY: plain Win32 queries with valid arguments
    let scale = unsafe {
        use windows_sys::Win32::Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTONEAREST};
        use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
        let monitor = MonitorFromPoint(windows_sys::Win32::Foundation::POINT { x: pixels[0] as i32, y: pixels[1] as i32 }, MONITOR_DEFAULTTONEAREST);
        let (mut dpi_x, mut dpi_y) = (96, 96);
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y);
        dpi_x as f32 / 96.0
    };
    #[cfg(not(windows))]
    let scale = 1.0;
    egui::pos2(pixels[0] / scale, pixels[1] / scale)
}

#[cfg(test)]
mod tests {
    #[test]
    fn maximized_window_position() {
        let saved = "(inner_position_pixels:Some((x:0.0,y:23.0)),outer_position_pixels:Some((x:-8.0,y:-8.0)),fullscreen:false,maximized:true,inner_size_points:Some((x:2560.0,y:1369.0)))";
        assert_eq!(super::saved_maximized_inner_position(saved), Some([0.0, 23.0]));
        assert_eq!(super::saved_maximized_inner_position(&saved.replace("maximized:true", "maximized:false")), None);
    }
}

/// The saved window state was maximized: `App` maximizes the window at its first frame (see `main`).
pub static START_MAXIMIZED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn main() -> eframe::Result {
    // started from a terminal: print there (--bench, errors); started from the Start menu: nothing to attach to
    #[cfg(all(windows, not(debug_assertions)))]
    unsafe {
        windows_sys::Win32::System::Console::AttachConsole(windows_sys::Win32::System::Console::ATTACH_PARENT_PROCESS);
    }
    env_logger::init();
    osm::set_program(osm::Program { name: "rosm", version: VERSION, description: "OpenStreetMap editor" });
    i18n::add_french(french::CATALOGS);
    let args = match parse_args() {
        Ok(args) => args,
        Err(e) => {
            eprintln!("rosm: {e}\nusage: rosm [files.osm] [--lang en|fr] [--screenshot out.png] [--select w1,n2] [--exec Action] [--size WxH] [--bench file.osm]");
            std::process::exit(2);
        }
    };
    let automated = args.screenshot.is_some() || args.script.is_some();
    let saved_settings: std::collections::HashMap<String, String> = if automated {
        Default::default()
    } else {
        eframe::storage_dir("rosm").and_then(|dir| std::fs::read_to_string(dir.join("app.ron")).ok()).and_then(|text| ron::from_str(&text).ok()).unwrap_or_default()
    };
    // the native start-up card speaks the saved language: read it before the settings are loaded by eframe
    if !std::env::args().any(|word| word == "--lang") {
        if let Some(language) = saved_settings.get("language").and_then(|code| i18n::Language::from_code(code)) {
            i18n::set_language(language);
        }
    }
    let maximized_inner_position = saved_settings.get("window").and_then(|window| saved_maximized_inner_position(window));
    let show_splash = !automated || args.splash;
    let size = args.size.unwrap_or([1500.0, 950.0]);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(size).with_min_inner_size([800.0, 500.0])
            .with_title("rosm")
            .with_icon(eframe::icon_data::from_png_bytes(include_bytes!("../assets/logo/rosm-256.png")).expect("embedded logo")),
        persist_window: args.screenshot.is_none(),
        // depth + stencil clip the partial-fill bands of areas (render.rs)
        depth_buffer: 24,
        stencil_buffer: 8,
        // automated runs (checks) must not read or overwrite the user's saved settings
        persistence_path: automated.then(|| std::env::temp_dir().join("rosm-check-state.ron")),
        // On Windows, winit shows a hidden window when it creates it maximized, then eframe hides it again until
        // the first frame: a blink at every start. Create it unmaximized and maximize it at the first frame.
        window_builder: Some(Box::new(move |mut builder| {
            let maximized = builder.maximized.take() == Some(true);
            if let (true, Some(inner_position)) = (maximized, maximized_inner_position) {
                builder.position = Some(logical_position(inner_position));
            }
            START_MAXIMIZED.store(maximized, std::sync::atomic::Ordering::Relaxed);
            // the first thing on screen: eframe builds the window here, then spends ~0.6 s setting up the GPU
            if show_splash {
                splash_native::show(splash_native::MainWindow { position: builder.position, inner_size: builder.inner_size, maximized }, splash::LOGO);
            }
            builder
        })),
        ..Default::default()
    };
    if let Some(path) = &options.persistence_path {
        let _ = std::fs::remove_file(path);
    }
    eframe::run_native("rosm", options, Box::new(move |cc| Ok(Box::new(app::App::new(cc, args)))))
}

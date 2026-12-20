mod app;
mod carto_style;
mod carto_symbols;
mod dialog;
mod download;
mod icons;
mod imagery;
mod josm_style;
mod keymap;
mod labels;
mod map;
mod net;
mod panels;
mod preview;
mod render;
mod script;
mod style;
mod theme;
mod tools_ui;
mod building3d;
mod render3d;
mod validation;
mod view3d;
mod view;

use std::path::PathBuf;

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

/// The saved window state was maximized: `App` maximizes the window at its first frame (see `main`).
pub static START_MAXIMIZED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn main() -> eframe::Result {
    env_logger::init();
    let args = match parse_args() {
        Ok(args) => args,
        Err(e) => {
            eprintln!("rosm: {e}\nusage: rosm [files.osm] [--lang en|fr] [--screenshot out.png] [--select w1,n2] [--exec Action] [--size WxH] [--bench file.osm]");
            std::process::exit(2);
        }
    };
    let size = args.size.unwrap_or([1500.0, 950.0]);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size(size).with_min_inner_size([800.0, 500.0]).with_title("rosm"),
        persist_window: args.screenshot.is_none(),
        // depth + stencil clip the partial-fill bands of areas (render.rs)
        depth_buffer: 24,
        stencil_buffer: 8,
        // automated runs (checks) must not read or overwrite the user's saved layout
        persistence_path: args.screenshot.as_ref().map(|_| std::env::temp_dir().join("rosm-check-state.ron")),
        // On Windows, winit shows a hidden window when it creates it maximized, then eframe hides it again until
        // the first frame: a blink at every start. Create it unmaximized and maximize it at the first frame.
        window_builder: Some(Box::new(|mut builder| {
            START_MAXIMIZED.store(builder.maximized.take() == Some(true), std::sync::atomic::Ordering::Relaxed);
            builder
        })),
        ..Default::default()
    };
    if let Some(path) = &options.persistence_path {
        let _ = std::fs::remove_file(path);
    }
    eframe::run_native("rosm", options, Box::new(move |cc| Ok(Box::new(app::App::new(cc, args)))))
}

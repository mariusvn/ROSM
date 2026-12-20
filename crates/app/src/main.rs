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
    let mut a = Args::default();
    let mut it = std::env::args().skip(1);
    while let Some(x) = it.next() {
        match x.as_str() {
            "--screenshot" => a.screenshot = Some(it.next().ok_or("--screenshot <png>")?.into()),
            "--script" => a.script = Some(it.next().ok_or("--script \"click 10 10; key A\"")?),
            "--select" => a.select = Some(it.next().ok_or("--select w1,n2")?),
            "--exec" => a.exec = it.next().ok_or("--exec Action,Action")?.split(',').map(str::to_string).collect(),
            "--theme" => crate::style::set_theme(if it.next().as_deref() == Some("carto") { crate::style::Theme::Carto } else { crate::style::Theme::Josm }),
            "--view" => {
                let v: Vec<f64> = it.next().ok_or("--view lat,lon,zoom")?.split(',').filter_map(|x| x.parse().ok()).collect();
                let [lat, lon, z] = v[..] else { return Err("--view lat,lon,zoom".into()) };
                a.view = Some((lat, lon, z as i32));
            }
            "--imagery" => a.imagery = Some(it.next().ok_or("--imagery osm")?),
            "--no-data" => a.no_data = true,
            "--size" => {
                let s = it.next().ok_or("--size 1600x1000")?;
                let (w, h) = s.split_once('x').ok_or("--size 1600x1000")?;
                a.size = Some([w.parse().map_err(|_| "bad width")?, h.parse().map_err(|_| "bad height")?]);
            }
            "--bench" => {
                let f = it.next().ok_or("--bench <file.osm>")?;
                let area = it.next().map(|a| a.split(',').filter_map(|x| x.parse().ok()).collect::<Vec<f64>>());
                bench(&f, area.and_then(|a| a.try_into().ok()));
                std::process::exit(0);
            }
            _ if x.starts_with("--") => return Err(format!("option inconnue {x}")),
            _ => a.files.push(x.into()),
        }
    }
    Ok(a)
}

/// Load + index + tessellation timings without a window.
fn bench(path: &str, area: Option<[f64; 4]>) {
    let t = std::time::Instant::now();
    let mut ds = osm::read_file(std::path::Path::new(path), area).unwrap_or_else(|e| panic!("{e:#}"));
    let (read, parse) = (std::time::Duration::ZERO, t.elapsed());
    let t2 = std::time::Instant::now();
    let (tiles, segs) = render::bench_tessellate(&mut ds);
    let tess = t2.elapsed();
    println!(
        "{path}: {} nodes, {} ways, {} relations, envoi {}\n  read {:?}, parse+index {:?}, tessellate {:?} ({tiles} tiles, {segs} segments)",
        ds.nodes.len(),
        ds.ways.len(),
        ds.rels.len(),
        if ds.upload_allowed { "possible" } else { "bloqué" },
        read,
        parse,
        tess
    );
}

fn main() -> eframe::Result {
    env_logger::init();
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("rosm: {e}\nusage: rosm [fichiers.osm] [--screenshot out.png] [--select w1,n2] [--exec Action] [--size WxH] [--bench f.osm]");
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
        ..Default::default()
    };
    if let Some(p) = &options.persistence_path {
        let _ = std::fs::remove_file(p);
    }
    eframe::run_native("rosm", options, Box::new(move |cc| Ok(Box::new(app::App::new(cc, args)))))
}

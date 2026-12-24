//! The whole app without a window, for tests: frames are run, their texts read and clicked. As an automated run, it
//! leaves the system keychain alone; it writes no autosave to the user's folder.

use super::{App, Args};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct Settings(pub HashMap<String, String>);

impl eframe::Storage for Settings {
    fn get_string(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
    }
    fn set_string(&mut self, key: &str, value: String) {
        self.0.insert(key.to_string(), value);
    }
    fn flush(&mut self) {}
}

impl Settings {
    pub fn with_server(setting: &str) -> Settings {
        Settings(HashMap::from([("osm_server".to_string(), setting.to_string())]))
    }
}

pub struct TestApp {
    pub app: App,
    pub ctx: egui::Context,
}

impl TestApp {
    pub fn start(settings: &Settings) -> TestApp {
        let ctx = egui::Context::default();
        let mut creation = eframe::CreationContext::_new_kittest(ctx.clone());
        creation.storage = Some(settings);
        let mut app = App::new(&creation, Args { script: Some(String::new()), ..Default::default() });
        app.autosave_dir = None;
        app.autosaves_to_recover.clear();
        TestApp { app, ctx }
    }

    /// Closes rosm and starts it again.
    pub fn restart(mut self) -> TestApp {
        let mut settings = Settings::default();
        eframe::App::save(&mut self.app, &mut settings);
        TestApp::start(&settings)
    }

    /// One frame; the texts drawn and their places.
    pub fn frame(&mut self, events: Vec<egui::Event>) -> Vec<(String, egui::Rect)> {
        fn read(shape: &egui::Shape, texts: &mut Vec<(String, egui::Rect)>) {
            match shape {
                egui::Shape::Text(text) => texts.push((text.galley.text().to_string(), text.galley.rect.translate(text.pos.to_vec2()))),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| read(shape, texts)),
                _ => {}
            }
        }
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1500.0, 950.0));
        let input = egui::RawInput { screen_rect: Some(screen), events, ..Default::default() };
        let app = &mut self.app;
        let output = self.ctx.run_ui(input, |ui| eframe::App::ui(app, ui, &mut eframe::Frame::_new_kittest()));
        let mut texts = Vec::new();
        output.shapes.iter().for_each(|clipped| read(&clipped.shape, &mut texts));
        texts
    }

    /// All the texts on screen, once the windows that just opened have found their size.
    pub fn screen(&mut self) -> String {
        self.frame(Vec::new());
        self.frame(Vec::new());
        self.frame(Vec::new()).into_iter().map(|(text, _)| text).collect::<Vec<_>>().join("\n")
    }

    /// Clicks the text `label`, the last drawn when there are several (the window in front).
    pub fn click(&mut self, label: &str) {
        self.screen();
        let texts = self.frame(Vec::new());
        let at = texts.iter().rev().find(|(text, _)| text == label).unwrap_or_else(|| panic!("no “{label}” in {texts:?}")).1.center();
        let button = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        self.frame(vec![egui::Event::PointerMoved(at)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
    }

    /// Runs frames until `text` is on screen (answers of a server).
    pub fn wait_for(&mut self, text: &str) {
        let start = std::time::Instant::now();
        while !self.screen().contains(text) {
            assert!(start.elapsed().as_secs() < 20, "no “{text}” in {}", self.screen());
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    /// Draws one new node, as a mode of the map does.
    pub fn draw_node(&mut self) {
        self.app.ensure_layer();
        let mut edit = self.app.layer_mut().unwrap().dataset.edit();
        let tags = edit.intern_tags(&[("name".to_string(), "Fiction".to_string())]);
        edit.add_node([1000.0, 1000.0], tags);
        edit.commit("test");
        self.frame(Vec::new());
    }
}

/// A landleft on this machine that serves the world `world` (32 hexadecimal digits): its address, and the requests it
/// received ("GET /api/0.6/capabilities").
pub fn landleft(world: &'static str) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let requests = Arc::new(Mutex::new(Vec::new()));
    let received = requests.clone();
    std::thread::spawn(move || {
        for connection in listener.incoming() {
            let mut connection = connection.unwrap();
            let mut lines = BufReader::new(connection.try_clone().unwrap()).lines().map_while(Result::ok);
            let request = lines.next().unwrap_or_default().trim_end_matches(" HTTP/1.1").to_string();
            let asks_for_presets = request.contains("/presets.xml");
            received.lock().unwrap().push(request);
            lines.find(|line| line.is_empty());
            let body = "<osm version='0.6' generator='landleft'><api><version minimum='0.6' maximum='0.6'/></api><node id='1' version='1' lat='1' lon='1'/></osm>";
            let presets = "<presets><group name='Town'><item name='Canal street' type='node,way'><key key='highway' value='canal_street'/></item></group></presets>";
            let body = if asks_for_presets { presets } else { body };
            let _ = write!(connection, "HTTP/1.1 200 OK\r\nLandleft-World: {world}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        }
    });
    (address, requests)
}

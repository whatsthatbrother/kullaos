//! KullaBox for Windows: the router's KullaBox pages as a desktop app. The menu on the left has the web's
//! sections (System Status, Quick Setup, General Settings, Advanced Settings, Diagnostic Tools) as a tree; every
//! page opens as its own window inside the app (several at once, as WinBox), drawn like the web page (light orange,
//! cards, switches). New Terminal exists only here. Requests run on a worker thread, so nothing freezes.
#![windows_subsystem = "windows"]
mod api;
mod home;
mod last;
mod more;
mod net;
mod pages;
mod sys;
mod ui;

use eframe::egui::{self, Color32, RichText};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};
use ui::*;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub type Job = Box<dyn FnOnce(&mut api::Client) -> Result<Value, String> + Send>;
enum Msg { Connect(String, String, String), Job(String, Job), Quit }

#[derive(Default)]
pub struct TermState { pub lines: Vec<(u8, String)>, pub input: String, pub cwd: String, pub hist: Vec<String>, pub hi: usize, pub busy: bool, pub scroll: bool, pub names: Vec<String> }

/// what a page window keeps between frames
#[derive(Default)]
pub struct Win {
    pub id: u64, pub key: String, pub open: bool,
    pub term: TermState,
    pub f: HashMap<String, String>, pub b: HashMap<String, bool>, pub loaded: bool,
    pub sel: Option<String>, pub editing: Option<String>, // list pages: the selected row, the row being edited ("+" = new)
    pub sure: bool,
}

pub struct App {
    tx: Sender<Msg>, rx: Receiver<(String, Result<Value, String>)>,
    pub addr: String, pub user: String, pass: String, recent: Vec<String>, connecting: bool, err: String,
    pub connected: bool, pub identity: String, pub mode: String,
    pub data: HashMap<String, (Instant, Result<Value, String>)>, pub pending: HashSet<String>,
    wins: Vec<Win>, next_id: u64, pub open_groups: HashSet<String>, pub focus: Option<u64>,
    status: String, status_ok: bool, status_t: Instant, pub to_open: Vec<String>,
    pub search: String, pub search_focus: bool, pub favs: Vec<String>,
}

fn recent_file() -> std::path::PathBuf { api::data_dir().join("recent.txt") }

impl App {
    fn new(cc: &eframe::CreationContext) -> App {
        style(&cc.egui_ctx);
        let (tx, wrx) = channel::<Msg>();
        let (wtx, rx) = channel::<(String, Result<Value, String>)>();
        let ctx = cc.egui_ctx.clone();
        std::thread::spawn(move || {
            let mut cl: Option<api::Client> = None;
            for m in wrx {
                match m {
                    Msg::Connect(a, u, p) => {
                        let mut c = api::Client::new(&a);
                        let r = c.login(&u, &p).map(|_| json!({ "ok": true }));
                        if r.is_ok() { cl = Some(c); }
                        let _ = wtx.send(("@login".into(), r));
                    }
                    Msg::Job(k, f) => {
                        let r = match cl.as_mut() { Some(c) => f(c), None => Err("not connected".into()) };
                        let _ = wtx.send((k, r));
                    }
                    Msg::Quit => break,
                }
                ctx.request_repaint();
            }
        });
        let recent: Vec<String> = std::fs::read_to_string(recent_file()).unwrap_or_default().lines().filter(|l| !l.trim().is_empty()).map(str::to_string).collect();
        let (addr, user) = recent.first().map(|l| { let mut s = l.splitn(2, ' '); (s.next().unwrap_or("").to_string(), s.next().unwrap_or("root").to_string()) })
            .unwrap_or(("172.20.10.2".into(), "root".into()));
        let mut og = HashSet::new();
        og.insert("General Settings".to_string());
        App { tx, rx, addr, user, pass: String::new(), recent, connecting: false, err: String::new(), connected: false, identity: String::new(), mode: "router".into(),
            data: HashMap::new(), pending: HashSet::new(), wins: Vec::new(), next_id: 1, open_groups: og, focus: None,
            status: String::new(), status_ok: true, status_t: Instant::now(), to_open: Vec::new(),
            search: String::new(), search_focus: false, favs: pages::load_favs() }
    }

    pub fn job(&mut self, key: &str, f: impl FnOnce(&mut api::Client) -> Result<Value, String> + Send + 'static) {
        if self.pending.contains(key) { return; }
        self.pending.insert(key.to_string());
        let _ = self.tx.send(Msg::Job(key.to_string(), Box::new(f)));
    }
    /// keeps `key` fresh: asks again when it is older than `every` (or missing)
    pub fn want(&mut self, key: &str, every: Duration, f: impl FnOnce(&mut api::Client) -> Result<Value, String> + Send + 'static) {
        let stale = self.data.get(key).map(|(t, _)| t.elapsed() > every).unwrap_or(true);
        if stale { self.job(key, f); }
    }
    pub fn get(&self, key: &str) -> Option<&Result<Value, String>> { self.data.get(key).map(|x| &x.1) }
    pub fn say(&mut self, s: impl Into<String>, ok: bool) { self.status = s.into(); self.status_ok = ok; self.status_t = Instant::now(); }
    pub fn base_url(&self) -> String {
        let a = self.addr.trim();
        if a.starts_with("http://") || a.starts_with("https://") { a.trim_end_matches('/').to_string() } else { format!("https://{a}") }
    }
    pub fn open(&mut self, key: &str) {
        if key != "terminal" {
            if let Some(w) = self.wins.iter_mut().find(|w| w.key == key) { w.open = true; self.focus = Some(w.id); return; }
        }
        let mut w = Win { id: self.next_id, key: key.to_string(), open: true, ..Default::default() };
        if key == "terminal" {
            w.term.cwd = "/root".into();
            w.term.lines.push((2, format!("KullaBox {VERSION} terminal on {} - type help for all commands", self.addr)));
        }
        self.focus = Some(w.id);
        self.wins.push(w);
        self.next_id += 1;
    }
    fn save_recent(&mut self) {
        let line = format!("{} {}", self.addr.trim(), self.user.trim());
        self.recent.retain(|l| l.split(' ').next() != Some(self.addr.trim()));
        self.recent.insert(0, line);
        self.recent.truncate(12);
        let _ = std::fs::write(recent_file(), self.recent.join("\n"));
    }
    fn disconnect(&mut self) { self.connected = false; self.wins.clear(); self.data.clear(); self.pending.clear(); self.pass.clear(); }
    fn go(&mut self) {
        self.err.clear(); self.connecting = true;
        let _ = self.tx.send(Msg::Connect(self.addr.trim().to_string(), self.user.trim().to_string(), self.pass.clone()));
    }

    fn receive(&mut self) {
        while let Ok((k, r)) = self.rx.try_recv() {
            if k == "@login" {
                self.connecting = false;
                match r { Ok(_) => { self.connected = true; self.err.clear(); self.save_recent(); self.open("home"); } Err(e) => self.err = e }
                continue;
            }
            self.pending.remove(&k);
            if let Some(t) = k.strip_prefix("term:") {
                let id: u64 = t.parse().unwrap_or(0);
                if let Some(w) = self.wins.iter_mut().find(|w| w.id == id) { pages::term_result(&mut w.term, &r); }
                continue;
            }
            if let Some(msg) = k.strip_prefix("w:") {
                match &r { Ok(_) => self.say(format!("{msg}: saved and applied"), true), Err(e) => self.say(format!("{msg}: {e}"), false) }
                // a change: everything is read again
                self.data.retain(|x, _| x.starts_with("tool") || x.starts_with("upd") || x.starts_with("dl"));
                for w in self.wins.iter_mut() { w.loaded = false; w.editing = None; }
            }
            self.data.insert(k, (Instant::now(), r));
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
        self.test_hooks(ctx);
        self.receive();
        paint_bg(ctx);
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::K)) { self.search_focus = true; }
        if !self.connected { self.connect_ui(ctx); return; }

        self.want("kb", Duration::from_secs(30), |c| {
            let sys = c.call("uci", "get", json!({ "config": "system", "type": "system" }))?;
            let kb = c.call("uci", "get", json!({ "config": "kullabox" })).unwrap_or(Value::Null);
            Ok(json!({ "sys": sys, "kb": kb }))
        });
        if let Some(Ok(v)) = self.get("kb").cloned() {
            let h = v["sys"]["values"].as_object().and_then(|o| o.values().next()).map(|x| s(&x["hostname"])).unwrap_or_default();
            self.identity = if h.is_empty() || h == "OpenWrt" { "KullaOS".into() } else { h };
            self.mode = s(&v["kb"]["values"]["main"]["mode"]);
            if self.mode.is_empty() { self.mode = "router".into(); }
        }

        // ---------------------------------------------------------------- top bar
        egui::TopBottomPanel::top("top").frame(egui::Frame::new().inner_margin(egui::Margin { left: 14, right: 14, top: 12, bottom: 4 })).show_separator_line(false).show(ctx, |ui| {
            let r = panel_frame().inner_margin(egui::Margin::symmetric(16, 9)).show(ui, |ui| {
            ui.horizontal(|ui| {
                logo(ui, 26.0);
                ui.label(RichText::new("KullaBox").strong().size(18.0).color(INK));
                ui.add_space(10.0);
                pill(ui, &if self.identity == "KullaOS" { "KullaOS".to_string() } else { format!("{} · KullaOS", self.identity) }, ORANGE_DK);
                ui.label(RichText::new(format!("{}@{}", self.user, self.addr)).color(MUTED));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if danger_btn(ui, "Log out").clicked() { self.disconnect(); }
                    ui.add_space(8.0);
                    ui.label(RichText::new(format!("Mode: {}", pages::mode_name(&self.mode))).color(MUTED));
                    if self.status_t.elapsed() < Duration::from_secs(8) && !self.status.is_empty() {
                        ui.add_space(8.0);
                        pill(ui, &self.status.clone(), if self.status_ok { GOOD } else { BAD });
                    }
                });
            });
            });
            gloss(ui, r.response.rect, 24.0);
        });
        if !self.connected { return; }

        // ---------------------------------------------------------------- the menu tree
        egui::SidePanel::left("menu").exact_width(262.0).resizable(false).show_separator_line(false)
            .frame(egui::Frame::new().inner_margin(egui::Margin { left: 14, right: 6, top: 8, bottom: 14 }))
            .show(ctx, |ui| {
                let r = panel_frame().inner_margin(egui::Margin::symmetric(10, 12)).show(ui, |ui| {
                    ui.set_min_height(ui.available_height());
                    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| { pages::menu(self, ui); });
                });
                gloss(ui, r.response.rect, 24.0);
            });

        // ---------------------------------------------------------------- the windows
        let area = egui::CentralPanel::default().frame(egui::Frame::new()).show(ctx, |ui| ui.max_rect()).inner;
        let mut wins = std::mem::take(&mut self.wins);
        for w in wins.iter_mut() {
            let title = if w.key == "terminal" { format!("Terminal  <{}>", w.id) } else { pages::title(&w.key).to_string() };
            let mut open = w.open;
            let sz = pages::size(&w.key);
            let r = egui::Window::new(RichText::new(title).strong().size(15.0).color(INK)).id(egui::Id::new(("win", w.id))).open(&mut open)
                .default_size(sz).min_width(sz[0] * 0.7).min_height(sz[1] * 0.5)
                .default_pos(area.min + egui::vec2(24.0 + (w.id % 9) as f32 * 28.0, 18.0 + (w.id % 9) as f32 * 24.0))
                .constrain_to(area).resizable(true).frame(window_frame())
                .show(ctx, |ui| {
                    if w.key == "terminal" || w.key == "home" { pages::page(self, ui, w); }
                    else { egui::ScrollArea::vertical().id_salt(("ws", w.id)).auto_shrink([false, false]).show(ui, |ui| pages::page(self, ui, w)); }
                });
            if self.focus == Some(w.id) { if let Some(r) = r { ctx.move_to_top(r.response.layer_id); } self.focus = None; }
            w.open = open;
        }
        wins.retain(|w| w.open);
        wins.append(&mut self.wins);
        self.wins = wins;
        for k in std::mem::take(&mut self.to_open) { self.open(&k); }
        ctx.request_repaint_after(Duration::from_millis(1000));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) { let _ = self.tx.send(Msg::Quit); }
    // an opaque base, so the glass is drawn over the light (not over a transparent window)
    fn clear_color(&self, _v: &egui::Visuals) -> [f32; 4] { [0.984, 0.945, 0.918, 1.0] }
}

impl App {
    fn connect_ui(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().frame(egui::Frame::new()).show(ctx, |ui| {
            ui.add_space(((ui.available_height() - 470.0) / 2.0).max(10.0));
            ui.vertical_centered(|ui| {
                ui.set_max_width(480.0);
                card_frame().inner_margin(egui::Margin::same(26)).show(ui, |ui| {
                    ui.set_width(420.0);
                    ui.horizontal(|ui| { logo(ui, 34.0); ui.label(RichText::new("KullaBox").size(26.0).strong().color(INK)); ui.label(RichText::new(format!("v{VERSION}")).color(MUTED)); });
                    ui.add_space(14.0);
                    let mut enter = false;
                    egui::Grid::new("conn").num_columns(2).spacing([14.0, 12.0]).show(ui, |ui| {
                        ui.label(RichText::new("Connect to").color(MUTED));
                        ui.add(egui::TextEdit::singleline(&mut self.addr).desired_width(280.0).margin(egui::vec2(10.0, 7.0))); ui.end_row();
                        ui.label(RichText::new("User").color(MUTED));
                        ui.add(egui::TextEdit::singleline(&mut self.user).desired_width(280.0).margin(egui::vec2(10.0, 7.0))); ui.end_row();
                        ui.label(RichText::new("Password").color(MUTED));
                        let pw = ui.add(egui::TextEdit::singleline(&mut self.pass).password(true).desired_width(280.0).margin(egui::vec2(10.0, 7.0))); ui.end_row();
                        if pw.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { enter = true; }
                    });
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if self.connecting { ui.spinner(); ui.label("Connecting…"); }
                        else if primary_btn(ui, "Log in").clicked() || enter { self.go(); }
                        if self.err.starts_with("CERT:") && ui.button("Forget certificate").clicked() {
                            api::forget(self.addr.trim().trim_start_matches("https://").trim_end_matches('/')); self.err.clear();
                        }
                    });
                    if !self.err.is_empty() { ui.add_space(6.0); ui.colored_label(BAD, self.err.trim_start_matches("CERT: ")); }
                    if !self.recent.is_empty() {
                        ui.add_space(14.0);
                        ui.label(RichText::new("Saved routers").strong().color(MUTED));
                        let mut pick = None;
                        for l in &self.recent {
                            let mut p = l.splitn(2, ' ');
                            let (a, u) = (p.next().unwrap_or(""), p.next().unwrap_or(""));
                            if ui.add(egui::Button::new(RichText::new(format!("{a}   ·   {u}")).color(INK)).frame(false)).clicked() { pick = Some((a.to_string(), u.to_string())); }
                        }
                        if let Some((a, u)) = pick { self.addr = a; self.user = u; }
                    }
                });
            });
        });
    }

    /// tests: KULLABOX_AUTO="address|user|password|page,page" connects and opens those pages;
    /// KULLABOX_SHOT=file.png saves a picture of KullaBox's own window after ~9 s and closes it
    fn test_hooks(&mut self, ctx: &egui::Context) {
        static FRAMES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let auto = std::env::var("KULLABOX_AUTO").ok();
        let shot = std::env::var("KULLABOX_SHOT").ok();
        if auto.is_none() && shot.is_none() { return; }
        let n = FRAMES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        ctx.request_repaint_after(Duration::from_millis(100));
        if let Some(a) = auto {
            let p: Vec<&str> = a.split('|').collect();
            if n == 2 && p.len() >= 3 { self.addr = p[0].into(); self.user = p[1].into(); self.pass = p[2].into(); self.go(); }
            if self.connected && n == 30 && p.len() == 4 {
                for k in p[3].split(',') { if !k.is_empty() { self.open(k); } }
                self.open_groups.insert("Advanced Settings".into());
                self.open_groups.insert("Network".into());
                if let Some(t) = self.wins.iter_mut().find(|w| w.key == "terminal") { t.term.input = "help".into(); }
            }
            if n == 40 {
                if let Some(id) = self.wins.iter().find(|w| w.key == "terminal").map(|w| w.id) {
                    if let Some(w) = self.wins.iter_mut().find(|w| w.id == id) { w.term.busy = true; w.term.lines.push((4, "[root@KullaOS /root]> help".into())); }
                    self.job(&format!("term:{id}"), |c| c.call("kullabox", "term", json!({ "cmd": "help", "cwd": "/root" })));
                }
            }
        }
        if let Some(f) = shot {
            if n == 90 { ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default())); }
            let img = ctx.input(|i| i.events.iter().find_map(|e| if let egui::Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None }));
            if let Some(img) = img {
                let rgba: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
                let _ = std::fs::write(&f, png(img.size[0] as u32, img.size[1] as u32, &rgba));
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            if n > 600 { ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
        }
    }
}

fn main() -> eframe::Result<()> {
    let vp = egui::ViewportBuilder::default().with_inner_size([1360.0, 860.0]).with_min_inner_size([900.0, 560.0]).with_title("KullaBox");
    eframe::run_native("KullaBox", eframe::NativeOptions { viewport: vp, ..Default::default() }, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

/// a minimal PNG encoder (stored deflate blocks) for the test pictures
fn png(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    fn crc(d: &[u8]) -> u32 {
        let mut c = !0u32;
        for b in d { c ^= *b as u32; for _ in 0..8 { c = if c & 1 != 0 { (c >> 1) ^ 0xedb8_8320 } else { c >> 1 }; } }
        !c
    }
    let mut raw = Vec::with_capacity((w * 4 + 1) as usize * h as usize);
    for y in 0..h as usize { raw.push(0); raw.extend_from_slice(&rgba[y * w as usize * 4..(y + 1) * w as usize * 4]); }
    let mut z = vec![0x78, 0x01];
    let chunks: Vec<&[u8]> = raw.chunks(65535).collect();
    for (i, c) in chunks.iter().enumerate() {
        z.push(u8::from(i + 1 == chunks.len()));
        z.extend_from_slice(&(c.len() as u16).to_le_bytes());
        z.extend_from_slice(&(!(c.len() as u16)).to_le_bytes());
        z.extend_from_slice(c);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for x in &raw { a = (a + *x as u32) % 65521; b = (b + a) % 65521; }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = vec![0x89u8, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let mut chunk = |t: &[u8], d: &[u8]| {
        out.extend_from_slice(&(d.len() as u32).to_be_bytes());
        let mut td = t.to_vec(); td.extend_from_slice(d);
        out.extend_from_slice(&td);
        out.extend_from_slice(&crc(&td).to_be_bytes());
    };
    let mut ih = w.to_be_bytes().to_vec(); ih.extend_from_slice(&h.to_be_bytes()); ih.extend_from_slice(&[8, 6, 0, 0, 0]);
    chunk(b"IHDR", &ih);
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    out
}

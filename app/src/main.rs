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
    pub min: bool,
}

pub struct App {
    tx: Sender<Msg>, rx: Receiver<(String, Result<Value, String>)>,
    pub addr: String, pub user: String, pass: String, recent: Vec<String>, connecting: bool, err: String,
    pub connected: bool, pub identity: String, pub mode: String,
    pub data: HashMap<String, (Instant, Result<Value, String>)>, pub pending: HashSet<String>,
    wins: Vec<Win>, next_id: u64, pub open_groups: HashSet<String>, pub focus: Option<u64>,
    status: String, status_ok: bool, status_t: Instant, pub to_open: Vec<String>,
    pub search: String, pub search_focus: bool, pub favs: Vec<String>,
    pub active: Option<u64>, show_pw: bool, pub counts: (u64, u64), pub pinned_tab: bool, tagged: bool,
    /// the sub-menu open to the right of the menu (MikroTik style): its group and the row it opens from
    pub flyout: Option<(String, egui::Rect)>,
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
        let (addr, user) = recent.first().map(|l| { let l = l.replace('|', " "); let mut s = l.splitn(3, ' '); (s.next().unwrap_or("").to_string(), s.next().unwrap_or("root").to_string()) })
            .unwrap_or(("172.20.10.2".into(), "root".into()));
        let mut og = HashSet::new();
        og.insert("General Settings".to_string());
        App { tx, rx, addr, user, pass: String::new(), recent, connecting: false, err: String::new(), connected: false, identity: String::new(), mode: "router".into(),
            data: HashMap::new(), pending: HashSet::new(), wins: Vec::new(), next_id: 1, open_groups: og, focus: None,
            status: String::new(), status_ok: true, status_t: Instant::now(), to_open: Vec::new(),
            search: String::new(), search_focus: false, favs: pages::load_favs(), active: None, show_pw: false, counts: (0, 0), pinned_tab: false, tagged: false, flyout: None }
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
    /// the page of the window in front, and the pages whose windows are open
    pub fn active_key(&self) -> Option<String> { self.wins.iter().find(|w| Some(w.id) == self.active && !w.min).map(|w| w.key.clone()) }
    pub fn open_keys(&self) -> Vec<String> { self.wins.iter().map(|w| w.key.clone()).collect() }
    pub fn say(&mut self, s: impl Into<String>, ok: bool) { self.status = s.into(); self.status_ok = ok; self.status_t = Instant::now(); }
    pub fn base_url(&self) -> String {
        let a = self.addr.trim();
        if a.starts_with("http://") || a.starts_with("https://") { a.trim_end_matches('/').to_string() } else { format!("https://{a}") }
    }
    pub fn open(&mut self, key: &str) {
        if key != "terminal" {
            if let Some(w) = self.wins.iter_mut().find(|w| w.key == key) { w.open = true; w.min = false; self.focus = Some(w.id); self.active = Some(w.id); return; }
        }
        let mut w = Win { id: self.next_id, key: key.to_string(), open: true, ..Default::default() };
        if key == "terminal" {
            w.term.cwd = "/root".into();
            w.term.lines.push((2, format!("KullaBox {VERSION} terminal on {} - type help for all commands", self.addr)));
        }
        self.focus = Some(w.id);
        self.active = Some(w.id);
        self.wins.push(w);
        self.next_id += 1;
    }
    /// a saved router: "address user tag" (the tag is set once the mode is known, e.g. "LAN · AP")
    fn save_recent(&mut self, tag: Option<String>) {
        let (a, u) = (self.addr.trim().to_string(), self.user.trim().to_string());
        let old = self.recent.iter().find(|l| { let p: Vec<&str> = l.splitn(3, ' ').collect(); p.first() == Some(&a.as_str()) && p.get(1) == Some(&u.as_str()) })
            .and_then(|l| l.splitn(3, ' ').nth(2).map(str::to_string)).unwrap_or_default();
        let t = tag.unwrap_or(old);
        let line = format!("{a} {u} {t}").trim_end().to_string();
        self.recent.retain(|l| { let p: Vec<&str> = l.splitn(3, ' ').collect(); !(p.first() == Some(&a.as_str()) && p.get(1) == Some(&u.as_str())) });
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
                match r { Ok(_) => { self.connected = true; self.err.clear(); self.tagged = false; self.save_recent(None); self.open("home"); } Err(e) => self.err = e }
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
            let about = c.call("kullabox", "about", json!({})).unwrap_or(Value::Null);
            Ok(json!({ "sys": sys, "kb": kb, "about": about }))
        });
        // the numbers of the bottom bar and the menu (CPU, memory, uptime, Wi-Fi clients, devices)
        self.want("bar", Duration::from_secs(5), |c| {
            let info = c.call("system", "info", json!({})).unwrap_or(Value::Null);
            let mut ncl = 0;
            for d in c.list("hostapd.*").unwrap_or_default() { ncl += c.call(&d, "get_clients", json!({})).ok().and_then(|v| v["clients"].as_object().map(|o| o.len())).unwrap_or(0); }
            let nh = c.call("kullabox", "hosts", json!({})).ok().and_then(|v| v["hosts"].as_object().map(|o| o.len())).unwrap_or(0);
            Ok(json!({ "info": info, "clients": ncl, "hosts": nh }))
        });
        let mut version = String::new();
        if let Some(Ok(v)) = self.get("kb").cloned() {
            let h = v["sys"]["values"].as_object().and_then(|o| o.values().next()).map(|x| s(&x["hostname"])).unwrap_or_default();
            self.identity = if h.is_empty() || h == "OpenWrt" { "KullaOS".into() } else { h };
            self.mode = s(&v["kb"]["values"]["main"]["mode"]);
            if self.mode.is_empty() { self.mode = "router".into(); }
            version = s(&v["about"]["version"]).split_whitespace().last().unwrap_or("").to_string();
            if !self.tagged { self.tagged = true; let t = format!("LAN · {}", pages::mode_short(&self.mode)); self.save_recent(Some(t)); }
        }
        let bar = self.get("bar").and_then(|r| r.as_ref().ok()).cloned().unwrap_or(Value::Null);
        self.counts = (bar["clients"].as_u64().unwrap_or(0), bar["hosts"].as_u64().unwrap_or(0));

        // ---------------------------------------------------------------- title bar (the window has no Windows frame)
        egui::TopBottomPanel::top("top").frame(egui::Frame::new().inner_margin(egui::Margin { left: 12, right: 12, top: 10, bottom: 6 })).show_separator_line(false).show(ctx, |ui| {
            // the drag area first: widgets added after it (the buttons) win the clicks
            let whole = ui.max_rect();
            drag_area(ui, whole);
            let fr = panel_frame().corner_radius(12).inner_margin(egui::Margin::symmetric(12, 7)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    logo(ui, 24.0);
                    ui.add_space(4.0);
                    ui.label(RichText::new("KULLABOX").font(bold(14.0)).color(INK).extra_letter_spacing(0.6));
                    ui.add_space(6.0);
                    let id = if self.identity.is_empty() { "KULLAOS".to_string() } else { self.identity.to_uppercase() };
                    pill(ui, &format!("{id} · OS {version}"), ORANGE_DK);
                    ui.label(RichText::new(format!("{}@{}", self.user, self.addr.trim_start_matches("https://").trim_start_matches("http://"))).font(mono(12.5)).color(Color32::from_rgb(0x4a, 0x4e, 0x56)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        window_buttons(ui, true);
                        ui.add_space(6.0);
                        ui.separator();
                        ui.add_space(6.0);
                        if danger_btn(ui, "Log out").clicked() { self.disconnect(); }
                        egui::Frame::new().fill(Color32::WHITE).stroke(egui::Stroke::new(1.0, LINE)).corner_radius(6).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
                            ui.horizontal(|ui| { ui.label(RichText::new(pages::mode_short(&self.mode)).font(bold(11.5)).color(INK)); ui.label(RichText::new("MODE:").font(bold(11.0)).color(MUTED)); dot(ui, GOOD); });
                        });
                        if self.status_t.elapsed() < Duration::from_secs(8) && !self.status.is_empty() {
                            pill(ui, &self.status.clone(), if self.status_ok { GOOD } else { BAD });
                        }
                    });
                });
            });
            let _ = fr;
        });
        if !self.connected { return; }

        // ---------------------------------------------------------------- the bottom bar: open windows + live numbers
        egui::TopBottomPanel::bottom("taskbar").frame(egui::Frame::new().inner_margin(egui::Margin { left: 8, right: 12, top: 4, bottom: 10 })).show_separator_line(false).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(244.0);
                panel_frame().corner_radius(10).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let mut restore = None;
                        for w in &self.wins {
                            let act = self.active == Some(w.id) && !w.min;
                            let name = pages::win_name(&w.key, w.id);
                            let fill = if act { ORANGE_DK } else { Color32::WHITE };
                            let r = egui::Frame::new().fill(fill).stroke(egui::Stroke::new(1.0, if act { ORANGE_DK } else { LINE })).corner_radius(6).inner_margin(egui::Margin::symmetric(8, 3)).show(ui, |ui| {
                                ui.horizontal(|ui| { dot(ui, if act { Color32::WHITE } else if w.min { MUTED } else { GOOD }); ui.label(RichText::new(name).font(bold(11.5)).color(if act { Color32::WHITE } else { INK })); });
                            }).response.interact(egui::Sense::click());
                            if r.clicked() { restore = Some(w.id); }
                        }
                        if let Some(id) = restore {
                            if let Some(w) = self.wins.iter_mut().find(|w| w.id == id) {
                                if self.active == Some(id) && !w.min { w.min = true; } else { w.min = false; self.focus = Some(id); self.active = Some(id); }
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let i = &bar["info"];
                            let mem = &i["memory"];
                            let (tot, av) = (mem["total"].as_f64().unwrap_or(1.0), mem["available"].as_f64().or(mem["free"].as_f64()).unwrap_or(0.0));
                            let stat = |ui: &mut egui::Ui, k: &str, v: String| { ui.label(RichText::new(v).font(bold(11.5)).color(INK)); ui.label(RichText::new(k).font(mono(11.5)).color(MUTED)); ui.add_space(6.0); };
                            stat(ui, "UP", dur(i["uptime"].as_u64().unwrap_or(0)));
                            stat(ui, "MEM", format!("{:.0}%", (1.0 - av / tot) * 100.0));
                            stat(ui, "CPU", format!("{:.0}%", (i["load"][0].as_f64().unwrap_or(0.0) / 65536.0 * 50.0).min(100.0)));
                        });
                    });
                });
            });
        });

        // ---------------------------------------------------------------- the menu
        egui::SidePanel::left("menu").exact_width(244.0).resizable(false).show_separator_line(false)
            .frame(egui::Frame::new().inner_margin(egui::Margin { left: 12, right: 4, top: 4, bottom: 10 }))
            .show(ctx, |ui| {
                panel_frame().inner_margin(egui::Margin::symmetric(10, 12)).show(ui, |ui| {
                    ui.set_min_height(ui.available_height());
                    ui.set_width(ui.available_width());
                    let h = ui.available_height() - 72.0;
                    egui::ScrollArea::vertical().max_height(h).auto_shrink([false, false]).show(ui, |ui| { pages::menu(self, ui); });
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(4.0);
                    if big_btn(ui, ">_  New Terminal", ui.available_width()).clicked() { self.to_open.push("terminal".into()); }
                    ui.vertical_centered(|ui| ui.label(RichText::new("Right-click any page to pin ★").font(mono(11.0)).color(MUTED)));
                });
            });
        pages::flyout(self, ctx);

        // ---------------------------------------------------------------- the windows
        let area = egui::CentralPanel::default().frame(egui::Frame::new().inner_margin(egui::Margin { left: 6, right: 12, top: 4, bottom: 4 })).show(ctx, |ui| ui.max_rect()).inner;
        let press = ctx.input(|i| if i.pointer.any_pressed() { i.pointer.interact_pos() } else { None });
        let mut wins = std::mem::take(&mut self.wins);
        for w in wins.iter_mut() {
            if w.min { continue; }
            let sz = pages::size(&w.key);
            let act = self.active == Some(w.id);
            let mut close = false;
            let mut minimize = false;
            let mut frame = window_frame();
            if act { frame = frame.stroke(egui::Stroke::new(1.5, Color32::from_rgb(0xff, 0x8a, 0x66))); }
            let r = egui::Window::new(pages::win_name(&w.key, w.id)).id(egui::Id::new(("win", w.id))).title_bar(false)
                .default_size(sz).min_width(sz[0] * 0.6).min_height(sz[1] * 0.45)
                .default_pos(area.min + egui::vec2(10.0 + (w.id % 9) as f32 * 26.0, 6.0 + (w.id % 9) as f32 * 22.0))
                .constrain_to(area).resizable(true).frame(frame)
                .show(ctx, |ui| {
                    // the window's own head: dot, [01] NAME, minimize, close
                    egui::Frame::new().inner_margin(egui::Margin { left: 14, right: 10, top: 9, bottom: 9 }).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            dot(ui, if act { ORANGE_DK } else { GOOD });
                            ui.label(RichText::new(format!("[{:02}] {}", w.id, pages::win_name(&w.key, w.id))).font(bold(12.5)).color(INK).extra_letter_spacing(0.4));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if small_box(ui, "×").clicked() { close = true; }
                                if small_box(ui, "–").clicked() { minimize = true; }
                            });
                        });
                    });
                    let lr = ui.max_rect();
                    ui.painter().hline(lr.x_range(), ui.cursor().top(), egui::Stroke::new(1.0, LINE));
                    egui::Frame::new().inner_margin(egui::Margin::same(14)).show(ui, |ui| {
                        if w.key == "terminal" || w.key == "home" { pages::page(self, ui, w); }
                        else { egui::ScrollArea::vertical().id_salt(("ws", w.id)).auto_shrink([false, false]).show(ui, |ui| pages::page(self, ui, w)); }
                    });
                });
            if let Some(r) = &r {
                if self.focus == Some(w.id) { ctx.move_to_top(r.response.layer_id); self.focus = None; }
                if let Some(p) = press { if r.response.rect.contains(p) && ctx.layer_id_at(p) == Some(r.response.layer_id) { self.active = Some(w.id); } }
            }
            if close { w.open = false; }
            if minimize { w.min = true; }
        }
        wins.retain(|w| w.open);
        wins.append(&mut self.wins);
        self.wins = wins;
        for k in std::mem::take(&mut self.to_open) { self.open(&k); }
        ctx.request_repaint_after(Duration::from_millis(1000));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) { let _ = self.tx.send(Msg::Quit); }
    fn clear_color(&self, _v: &egui::Visuals) -> [f32; 4] { [0.933, 0.925, 0.918, 1.0] }
}

/// a small square button of a window head ("–", "×")
fn small_box(ui: &mut egui::Ui, t: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(egui::vec2(24.0, 22.0), egui::Sense::click());
    let p = ui.painter();
    p.rect_filled(r, 5, if resp.hovered() { Color32::from_rgb(0xf2, 0xf3, 0xf5) } else { Color32::WHITE });
    p.rect_stroke(r, 5, egui::Stroke::new(1.0, Color32::from_rgb(0xd9, 0xdb, 0xdf)), egui::StrokeKind::Inside);
    p.text(r.center(), egui::Align2::CENTER_CENTER, t, mono(13.0), Color32::from_rgb(0x4a, 0x4e, 0x56));
    resp
}
/// the app window's own buttons: minimize, maximize (main window only), close
fn window_buttons(ui: &mut egui::Ui, max: bool) {
    let b = |ui: &mut egui::Ui, t: &str| {
        let (r, resp) = ui.allocate_exact_size(egui::vec2(30.0, 26.0), egui::Sense::click());
        if resp.hovered() { ui.painter().rect_filled(r, 5, if t == "×" { Color32::from_rgb(0xff, 0xe2, 0xda) } else { Color32::from_rgb(0xf0, 0xf1, 0xf3) }); }
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, t, mono(14.0), Color32::from_rgb(0x4a, 0x4e, 0x56));
        resp.clicked()
    };
    if b(ui, "×") { ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close); }
    if max && b(ui, "□") { let m = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false)); ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!m)); }
    if b(ui, "–") { ui.ctx().send_viewport_cmd(egui::ViewportCommand::Minimized(true)); }
}
/// dragging the empty part of a bar moves the app window; a double-click maximizes it
fn drag_area(ui: &mut egui::Ui, r: egui::Rect) {
    let resp = ui.interact(r, ui.id().with("drag"), egui::Sense::click_and_drag());
    if resp.drag_started() { ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag); }
    if resp.double_clicked() { let m = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false)); ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!m)); }
}

impl App {
    fn connect_ui(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().frame(egui::Frame::new()).show(ctx, |ui| {
            let full = ui.max_rect();
            drag_area(ui, egui::Rect::from_min_max(full.min, egui::pos2(full.max.x - 110.0, full.min.y + 30.0)));
            ui.horizontal(|ui| { ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| window_buttons(ui, true)); });
            let h = 470.0 + (self.recent.len().min(5) as f32) * 46.0;
            ui.add_space(((ui.available_height() - h) / 2.0).max(4.0));
            ui.vertical_centered(|ui| {
                ui.set_max_width(436.0);
                let fr = egui::Frame::new().fill(rgba(255, 255, 255, 245)).stroke(egui::Stroke::new(1.0, LINE)).corner_radius(16)
                    .shadow(egui::epaint::Shadow { offset: [0, 18], blur: 44, spread: 0, color: rgba(40, 40, 50, 36) }).show(ui, |ui| {
                    ui.set_width(436.0);
                    ui.spacing_mut().item_spacing.y = 6.0;
                    // head: ● CONNECT // SESSION
                    egui::Frame::new().inner_margin(egui::Margin { left: 16, right: 8, top: 11, bottom: 11 }).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            dot(ui, ORANGE_DK);
                            ui.label(RichText::new("CONNECT // SESSION").font(bold(11.5)).color(Color32::from_rgb(0x4a, 0x4e, 0x56)).extra_letter_spacing(1.2));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let (r, rx) = ui.allocate_exact_size(egui::vec2(30.0, 22.0), egui::Sense::click());
                                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "×", mono(15.0), MUTED);
                                if rx.clicked() { ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close); }
                                let (r, rm) = ui.allocate_exact_size(egui::vec2(30.0, 22.0), egui::Sense::click());
                                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "–", mono(15.0), MUTED);
                                if rm.clicked() { ui.ctx().send_viewport_cmd(egui::ViewportCommand::Minimized(true)); }
                                let x = ui.cursor().right() - 4.0;
                                ui.painter().vline(x, ui.max_rect().y_range().expand(11.0), egui::Stroke::new(1.0, LINE));
                            });
                        });
                    });
                    let y = ui.cursor().top();
                    ui.painter().hline(ui.max_rect().x_range(), y, egui::Stroke::new(1.0, LINE));
                    egui::Frame::new().inner_margin(egui::Margin { left: 24, right: 24, top: 22, bottom: 22 }).show(ui, |ui| {
                        ui.set_width(388.0);
                        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                        // brand
                        ui.horizontal(|ui| {
                            logo(ui, 40.0);
                            ui.add_space(6.0);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                ui.horizontal(|ui| { ui.label(RichText::new("KULLABOX").font(bold(17.0)).color(INK)); vtag(ui, &format!("v{VERSION}")); });
                                ui.label(RichText::new("Router Desktop Console").font(mono(12.5)).color(Color32::from_rgb(0x4a, 0x4e, 0x56)));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                                egui::Frame::new().fill(Color32::WHITE).stroke(egui::Stroke::new(1.0, LINE)).corner_radius(6).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let (c, t) = if self.connecting { (WARN, "CONNECTING") } else if self.err.is_empty() { (GOOD, "READY") } else { (BAD, "ERROR") };
                                        // (right-to-left here: the text first, then its dot on the left)
                                        ui.label(RichText::new(t).font(bold(10.5)).color(Color32::from_rgb(0x4a, 0x4e, 0x56))); dot(ui, c);
                                    });
                                });
                            });
                        });
                        ui.add_space(14.0);
                        let field = |ui: &mut egui::Ui, v: &mut String, w: f32, pass: bool| {
                            egui::Frame::new().fill(Color32::WHITE).stroke(egui::Stroke::new(1.0, Color32::from_rgb(0xd9, 0xdb, 0xdf))).corner_radius(8).inner_margin(egui::Margin::symmetric(12, 8))
                                .show(ui, |ui| ui.add(egui::TextEdit::singleline(v).password(pass).frame(false).font(bold(13.5)).desired_width(w))).inner
                        };
                        ui.label(caps("Connect to"));
                        field(ui, &mut self.addr, 362.0, false);
                        ui.add_space(6.0);
                        let mut enter = false;
                        ui.columns(2, |c| {
                            c[0].label(caps("User"));
                            let w0 = c[0].available_width() - 26.0; field(&mut c[0], &mut self.user, w0, false);
                            c[1].label(caps("Password"));
                            let show = self.show_pw;
                            let r = egui::Frame::new().fill(Color32::WHITE).stroke(egui::Stroke::new(1.0, Color32::from_rgb(0xd9, 0xdb, 0xdf))).corner_radius(8).inner_margin(egui::Margin::symmetric(12, 8)).show(&mut c[1], |ui| {
                                ui.horizontal(|ui| {
                                    let r = ui.add(egui::TextEdit::singleline(&mut self.pass).password(!show).frame(false).font(bold(13.5)).desired_width(ui.available_width() - 44.0));
                                    if ui.add(egui::Label::new(RichText::new(if show { "HIDE" } else { "SHOW" }).font(bold(10.5)).color(MUTED)).sense(egui::Sense::click())).clicked() { self.show_pw = !self.show_pw; }
                                    r
                                }).inner
                            }).inner;
                            if r.lost_focus() && c[1].input(|i| i.key_pressed(egui::Key::Enter)) { enter = true; }
                        });
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            if self.connecting { ui.add_sized([290.0, 40.0], egui::Spinner::new()); }
                            else if button_wide(ui, "LOG IN →", 290.0).clicked() || enter { self.go(); }
                            if white_btn(ui, "+ Save", 40.0).clicked() { self.save_recent(None); self.say("Saved", true); }
                        });
                        if self.err.starts_with("CERT:") && ui.button("Forget certificate").clicked() {
                            api::forget(self.addr.trim().trim_start_matches("https://").trim_end_matches('/')); self.err.clear();
                        }
                        if !self.err.is_empty() { ui.colored_label(BAD, self.err.trim_start_matches("CERT: ")); }
                        if !self.recent.is_empty() {
                            ui.add_space(10.0);
                            let y = ui.cursor().top();
                            ui.painter().hline(ui.max_rect().x_range(), y, egui::Stroke::new(1.0, LINE));
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                ui.label(caps("Saved routers"));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(caps(&format!("{} profiles", self.recent.len()))));
                            });
                            ui.add_space(2.0);
                            let mut pick = None;
                            let mut forget = None;
                            for (i, l) in self.recent.iter().enumerate() {
                                let l = l.replace('|', " ");
                                let p: Vec<&str> = l.splitn(3, ' ').collect();
                                let (a, u, t) = (p.first().copied().unwrap_or(""), p.get(1).copied().unwrap_or(""), p.get(2).copied().unwrap_or(""));
                                let sel = a == self.addr.trim() && u == self.user.trim();
                                let fr = egui::Frame::new().fill(if sel { Color32::from_rgb(0xff, 0xec, 0xe5) } else { Color32::WHITE })
                                    .stroke(egui::Stroke::new(1.0, if sel { ORANGE_DK } else { LINE })).corner_radius(8).inner_margin(egui::Margin::symmetric(12, 9)).show(ui, |ui| {
                                        ui.set_width(362.0);
                                        ui.horizontal(|ui| {
                                            dot(ui, if sel { ORANGE_DK } else { MUTED });
                                            ui.label(RichText::new(a).font(bold(13.0)).color(INK));
                                            ui.label(RichText::new("·").color(MUTED));
                                            ui.label(RichText::new(u).font(mono(13.0)).color(if sel { ORANGE_DK } else { Color32::from_rgb(0x4a, 0x4e, 0x56) }));
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { tag(ui, &pages::profile_tag(a, u, t)); });
                                        });
                                    }).response.interact(egui::Sense::click());
                                if fr.clicked() { pick = Some((a.to_string(), u.to_string())); }
                                fr.context_menu(|ui| { if ui.button("Remove this profile").clicked() { forget = Some(i); ui.close_menu(); } });
                            }
                            if let Some((a, u)) = pick { self.addr = a; self.user = u; }
                            if let Some(i) = forget { self.recent.remove(i); let _ = std::fs::write(recent_file(), self.recent.join("\n")); }
                        }
                        });
                    });
                });
                let _ = fr;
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
                for k in p[3].split(',') {
                    if let Some(g) = k.strip_prefix("fly:") { self.flyout = Some((g.to_string(), egui::Rect::from_min_size(egui::pos2(26.0, 410.0), egui::vec2(210.0, 28.0)))); }
                    else if !k.is_empty() { self.open(k); }
                }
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
    let vp = egui::ViewportBuilder::default().with_inner_size([1360.0, 860.0]).with_min_inner_size([900.0, 560.0]).with_title("KullaBox").with_decorations(false);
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

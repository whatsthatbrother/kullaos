//! KullaBox for Windows - a WinBox-style desktop app for KullaBox routers: a connect window, a menu on the left,
//! and every menu opens its own window inside the work area (several at once, movable). New Terminal opens a root
//! shell window (one command at a time, through the router's kullabox.term call). All requests run on a worker
//! thread, so the windows never freeze.
#![windows_subsystem = "windows"]
mod api;

use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const ORANGE: Color32 = Color32::from_rgb(0xf5, 0x7c, 0x2c);
const ORANGE_DK: Color32 = Color32::from_rgb(0xd6, 0x58, 0x14);
const ORANGE_SOFT: Color32 = Color32::from_rgb(0xff, 0xe6, 0xd3);
const DESK: Color32 = Color32::from_rgb(0xec, 0xe4, 0xdc);
const PANEL: Color32 = Color32::from_rgb(0xfb, 0xf6, 0xf1);
const GOOD: Color32 = Color32::from_rgb(0x1f, 0x9d, 0x55);
const BAD: Color32 = Color32::from_rgb(0xc5, 0x30, 0x30);
const MUTED: Color32 = Color32::from_rgb(0x7a, 0x6a, 0x5e);
const TERM_BG: Color32 = Color32::from_rgb(0x1d, 0x17, 0x12);

type Job = Box<dyn FnOnce(&mut api::Client) -> Result<Value, String> + Send>;
enum Msg { Connect(String, String, String), Job(String, Job), Quit }

// ---------------------------------------------------------------- windows ----------------------------------------
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Kind { QuickSet, Interfaces, Wireless, Clients, Addresses, Routes, Leases, Arp, Resources, Identity, Leds, Firmware, Reboot, Log, Ping, Traceroute, Terminal }

impl Kind {
    fn title(self) -> &'static str {
        match self {
            Kind::QuickSet => "Quick Set", Kind::Interfaces => "Interface List", Kind::Wireless => "Wireless", Kind::Clients => "Wi-Fi Clients",
            Kind::Addresses => "IP Addresses", Kind::Routes => "Routes", Kind::Leases => "DHCP Leases", Kind::Arp => "ARP / Neighbors",
            Kind::Resources => "Resources", Kind::Identity => "Identity", Kind::Leds => "LEDs", Kind::Firmware => "Firmware / Update",
            Kind::Reboot => "Reboot", Kind::Log => "Log", Kind::Ping => "Ping", Kind::Traceroute => "Traceroute", Kind::Terminal => "Terminal",
        }
    }
    fn size(self) -> [f32; 2] {
        match self {
            Kind::Terminal => [760.0, 440.0], Kind::Clients => [900.0, 360.0], Kind::Interfaces => [820.0, 320.0], Kind::Log => [860.0, 420.0],
            Kind::Wireless => [780.0, 380.0], Kind::Routes | Kind::Leases | Kind::Arp | Kind::Addresses => [700.0, 320.0],
            Kind::Firmware => [560.0, 380.0], Kind::Ping | Kind::Traceroute => [620.0, 360.0], _ => [440.0, 300.0],
        }
    }
}

#[derive(Default)]
struct TermState { lines: Vec<(u8, String)>, input: String, cwd: String, hist: Vec<String>, hi: usize, busy: bool, scroll: bool, names: Vec<String> }

#[derive(Default)]
struct Form { f: HashMap<String, String>, b: HashMap<String, bool>, loaded: bool, out: String }

struct Win { id: u64, kind: Kind, open: bool, term: TermState, form: Form, sel: Option<String> }

// ---------------------------------------------------------------- app --------------------------------------------
struct App {
    tx: Sender<Msg>, rx: Receiver<(String, Result<Value, String>)>,
    // connect window
    addr: String, user: String, pass: String, recent: Vec<String>, connecting: bool, err: String,
    connected: bool, identity: String,
    data: HashMap<String, (Instant, Result<Value, String>)>, pending: HashSet<String>,
    wins: Vec<Win>, next_id: u64, menu_open: HashSet<String>, status: String, status_t: Instant, confirm_reboot: bool,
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
        App { tx, rx, addr, user, pass: String::new(), recent, connecting: false, err: String::new(), connected: false, identity: String::new(),
            data: HashMap::new(), pending: HashSet::new(), wins: Vec::new(), next_id: 1, menu_open: HashSet::new(), status: String::new(), status_t: Instant::now(), confirm_reboot: false }
    }

    fn job(&mut self, key: &str, f: impl FnOnce(&mut api::Client) -> Result<Value, String> + Send + 'static) {
        if self.pending.contains(key) { return; }
        self.pending.insert(key.to_string());
        let _ = self.tx.send(Msg::Job(key.to_string(), Box::new(f)));
    }
    /// keeps `key` fresh: asks again when it is older than `every` (or missing)
    fn want(&mut self, key: &str, every: Duration, f: impl FnOnce(&mut api::Client) -> Result<Value, String> + Send + 'static) {
        let stale = self.data.get(key).map(|(t, _)| t.elapsed() > every).unwrap_or(true);
        if stale { self.job(key, f); }
    }
    fn get(&self, key: &str) -> Option<&Result<Value, String>> { self.data.get(key).map(|x| &x.1) }
    fn say(&mut self, s: impl Into<String>) { self.status = s.into(); self.status_t = Instant::now(); }
    fn open(&mut self, kind: Kind) {
        if kind != Kind::Terminal {
            if let Some(w) = self.wins.iter_mut().find(|w| w.kind == kind) { w.open = true; return; }
        }
        let mut term = TermState::default();
        term.cwd = "/root".into();
        term.lines.push((2, format!("KullaBox {VERSION} terminal on {} - type help for all commands", self.addr)));
        self.wins.push(Win { id: self.next_id, kind, open: true, term, form: Form::default(), sel: None });
        self.next_id += 1;
    }
    fn save_recent(&mut self) {
        let line = format!("{} {}", self.addr.trim(), self.user.trim());
        self.recent.retain(|l| l.split(' ').next() != Some(self.addr.trim()));
        self.recent.insert(0, line);
        self.recent.truncate(12);
        let _ = std::fs::write(recent_file(), self.recent.join("\n"));
    }
    fn disconnect(&mut self) {
        self.connected = false; self.wins.clear(); self.data.clear(); self.pending.clear(); self.pass.clear();
    }
}

fn style(ctx: &egui::Context) {
    let mut v = egui::Visuals::light();
    v.panel_fill = PANEL;
    v.window_fill = Color32::WHITE;
    v.extreme_bg_color = Color32::WHITE;
    v.faint_bg_color = Color32::from_rgb(0xfb, 0xf3, 0xec);
    v.selection.bg_fill = ORANGE_SOFT;
    v.selection.stroke = Stroke::new(1.0, ORANGE_DK);
    v.hyperlink_color = ORANGE_DK;
    v.window_corner_radius = CornerRadius::same(8);
    v.window_stroke = Stroke::new(1.0, Color32::from_rgb(0xd9, 0xc6, 0xb6));
    v.widgets.hovered.weak_bg_fill = ORANGE_SOFT;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, ORANGE);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(0xff, 0xd6, 0xb8);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(0xf4, 0xec, 0xe4);
    ctx.set_visuals(v);
    let mut s = (*ctx.style()).clone();
    s.spacing.item_spacing = egui::vec2(8.0, 6.0);
    s.spacing.button_padding = egui::vec2(10.0, 4.0);
    ctx.set_style(s);
}

fn btn(ui: &mut egui::Ui, t: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(t).color(Color32::WHITE).strong()).fill(ORANGE).corner_radius(CornerRadius::same(6)))
}
fn s(v: &Value) -> String {
    match v { Value::String(x) => x.clone(), Value::Null => String::new(), Value::Array(a) => a.iter().map(s).collect::<Vec<_>>().join(", "), x => x.to_string() }
}
fn bytes(b: f64) -> String {
    if b >= 1073741824.0 { format!("{:.2} GiB", b / 1073741824.0) } else if b >= 1048576.0 { format!("{:.1} MiB", b / 1048576.0) } else { format!("{:.0} KiB", b / 1024.0) }
}
fn dur(sec: u64) -> String {
    if sec >= 86400 { format!("{}d {:02}:{:02}:{:02}", sec / 86400, sec % 86400 / 3600, sec % 3600 / 60, sec % 60) } else { format!("{:02}:{:02}:{:02}", sec / 3600, sec % 3600 / 60, sec % 60) }
}
fn err_label(ui: &mut egui::Ui, e: &str) { ui.colored_label(BAD, e); }
fn uci_apply(c: &mut api::Client) -> Result<Value, String> { c.call("uci", "apply", json!({ "rollback": false })) }
fn term(c: &mut api::Client, cmd: &str) -> Result<String, String> {
    let r = c.call("kullabox", "term", json!({ "cmd": cmd, "cwd": "/root" }))?;
    Ok(s(&r["output"]))
}

// a striped table: header + rows; returns the clicked row key
fn table(ui: &mut egui::Ui, id: &str, head: &[&str], rows: &[(String, Vec<RichText>)], sel: &Option<String>) -> Option<String> {
    let mut clicked = None;
    egui::ScrollArea::both().id_salt(id).auto_shrink([false, false]).show(ui, |ui| {
        egui::Grid::new(id).striped(true).num_columns(head.len()).min_col_width(40.0).spacing([16.0, 6.0]).show(ui, |ui| {
            for h in head { ui.label(RichText::new(*h).strong().color(MUTED)); }
            ui.end_row();
            for (k, cells) in rows {
                for (i, c) in cells.iter().enumerate() {
                    let mut t = c.clone();
                    if sel.as_deref() == Some(k.as_str()) { t = t.background_color(ORANGE_SOFT); }
                    let r = ui.add(egui::Label::new(t).sense(egui::Sense::click()));
                    if r.clicked() && i < 99 { clicked = Some(k.clone()); }
                }
                ui.end_row();
            }
        });
    });
    clicked
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
        self.test_hooks(ctx);
        while let Ok((k, r)) = self.rx.try_recv() {
            if k == "@login" {
                self.connecting = false;
                match r { Ok(_) => { self.connected = true; self.err.clear(); self.save_recent(); self.open(Kind::Resources); }
                    Err(e) => self.err = e }
                continue;
            }
            self.pending.remove(&k);
            if let Some(t) = k.strip_prefix("term:") {
                let id: u64 = t.parse().unwrap_or(0);
                if let Some(w) = self.wins.iter_mut().find(|w| w.id == id) {
                    let ts = &mut w.term;
                    ts.busy = false; ts.scroll = true;
                    match &r {
                        Ok(v) if v.get("help").is_some() => {
                            let h = &v["help"];
                            let list = |x: &Value| x.as_array().map(|a| a.iter().map(s).collect::<Vec<_>>()).unwrap_or_default();
                            let (bb, other) = (list(&h["busybox"]), list(&h["other"]));
                            ts.names = bb.iter().chain(other.iter()).cloned().collect();
                            ts.lines.push((3, format!("System commands ({}):", bb.len())));
                            for ch in bb.chunks(8) { ts.lines.push((0, ch.iter().map(|x| format!("{x:<15}")).collect::<String>())); }
                            ts.lines.push((3, format!("Other programs ({}):", other.len())));
                            for ch in other.chunks(8) { ts.lines.push((0, ch.iter().map(|x| format!("{x:<15}")).collect::<String>())); }
                            ts.lines.push((2, "Help for one command: name --help   (e.g. ip --help, uci --help)".into()));
                        }
                        Ok(v) => {
                            let out = s(&v["output"]);
                            let code = v["code"].as_i64().unwrap_or(0);
                            for l in out.trim_end_matches('\n').lines() { ts.lines.push((if code != 0 { 1 } else { 0 }, l.to_string())); }
                            if let Some(c) = v["cwd"].as_str() { ts.cwd = c.to_string(); }
                        }
                        Err(e) => ts.lines.push((1, e.clone())),
                    }
                    if ts.lines.len() > 5000 { let n = ts.lines.len() - 5000; ts.lines.drain(..n); }
                }
                continue;
            }
            if let Some(msg) = k.strip_prefix("w:") {
                match &r { Ok(_) => self.say(format!("{msg}: done")), Err(e) => self.say(format!("{msg}: {e}")) }
                // writes refresh what they changed
                self.data.retain(|key, _| !key.starts_with("wl") && !key.starts_with("sys") && !key.starts_with("ifs") && !key.starts_with("cl"));
            }
            self.data.insert(k, (Instant::now(), r));
        }

        if !self.connected { self.connect_ui(ctx); return; }

        // ----------------------------------------------------------- top bar + menu ---------------------------
        self.want("sysid", Duration::from_secs(30), |c| c.call("uci", "get", json!({ "config": "system", "type": "system" })));
        if let Some(Ok(v)) = self.get("sysid") {
            if let Some(o) = v["values"].as_object() { if let Some(x) = o.values().next() { let h = s(&x["hostname"]); self.identity = if h.is_empty() || h == "OpenWrt" { "KullaBox".into() } else { h }; } }
        }
        egui::TopBottomPanel::top("top").frame(egui::Frame::new().fill(Color32::WHITE).inner_margin(egui::Margin::symmetric(12, 7))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("KullaBox").strong().size(17.0).color(ORANGE_DK));
                ui.separator();
                ui.label(RichText::new(format!("{}@{}  ({})", self.user, self.addr, self.identity)).color(MUTED));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Disconnect").clicked() { self.disconnect(); }
                    if self.status_t.elapsed() < Duration::from_secs(8) && !self.status.is_empty() { ui.label(RichText::new(&self.status).color(MUTED)); }
                });
            });
        });
        if !self.connected { return; }
        egui::SidePanel::left("menu").exact_width(176.0).resizable(false).frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::same(8))).show(ctx, |ui| {
            let mut open = None;
            ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let item = |ui: &mut egui::Ui, t: &str| ui.add(egui::SelectableLabel::new(false, RichText::new(format!("  {t}")).size(14.0))).clicked();
                for (t, k) in [("⚡  Quick Set", Kind::QuickSet), ("🖧  Interfaces", Kind::Interfaces), ("📶  Wireless", Kind::Wireless), ("💻  Wi-Fi Clients", Kind::Clients)] {
                    if item(ui, t) { open = Some(k); }
                }
                for (g, t, ks) in [("ip", "🌐  IP", &[Kind::Addresses, Kind::Routes, Kind::Leases, Kind::Arp][..]),
                                   ("sys", "⚙  System", &[Kind::Resources, Kind::Identity, Kind::Leds, Kind::Firmware, Kind::Reboot][..]),
                                   ("tools", "🔧  Tools", &[Kind::Ping, Kind::Traceroute][..])] {
                    let is = self.menu_open.contains(g);
                    if item(ui, &format!("{t}  {}", if is { "▼" } else { "›" })) { if is { self.menu_open.remove(g); } else { self.menu_open.insert(g.to_string()); } }
                    if is { for k in ks { if item(ui, &format!("        {}", k.title())) { open = Some(*k); } } }
                }
                if item(ui, "▶  New Terminal") { open = Some(Kind::Terminal); }
                if item(ui, "📄  Log") { open = Some(Kind::Log); }
            });
            ui.add_space(10.0);
            ui.separator();
            ui.label(RichText::new(format!("KullaBox {VERSION}")).small().color(MUTED));
            if let Some(k) = open { self.open(k); }
        });

        // ----------------------------------------------------------- work area with the windows ----------------
        let area = egui::CentralPanel::default().frame(egui::Frame::new().fill(DESK)).show(ctx, |ui| ui.max_rect()).inner;
        let mut wins = std::mem::take(&mut self.wins);
        for w in wins.iter_mut() {
            let title = if w.kind == Kind::Terminal { format!("Terminal  <{}>", w.id) } else { w.kind.title().to_string() };
            let mut open = w.open;
            egui::Window::new(RichText::new(title).strong()).id(egui::Id::new(("win", w.id))).open(&mut open).default_size(w.kind.size())
                .default_pos(area.min + egui::vec2(20.0 + (w.id % 8) as f32 * 26.0, 14.0 + (w.id % 8) as f32 * 22.0)).constrain_to(area).resizable(true).min_width(w.kind.size()[0] * 0.8).min_height(w.kind.size()[1] * 0.6)
                .show(ctx, |ui| self.window(ui, w));
            w.open = open;
        }
        wins.retain(|w| w.open);
        wins.append(&mut self.wins); // windows opened while drawing
        self.wins = wins;

        if self.confirm_reboot {
            egui::Modal::new(egui::Id::new("reboot")).show(ctx, |ui| {
                ui.label(RichText::new("Reboot the router now?").strong());
                ui.horizontal(|ui| {
                    if btn(ui, "Reboot").clicked() { self.job("w:Reboot", |c| c.call("system", "reboot", json!({}))); self.confirm_reboot = false; }
                    if ui.button("Cancel").clicked() { self.confirm_reboot = false; }
                });
            });
        }
        ctx.request_repaint_after(Duration::from_millis(1000));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) { let _ = self.tx.send(Msg::Quit); }
}

impl App {
    fn connect_ui(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::same(18))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("KullaBox").size(26.0).strong().color(ORANGE_DK));
                ui.label(RichText::new(format!("v{VERSION}")).color(MUTED));
            });
            ui.add_space(8.0);
            egui::Grid::new("conn").num_columns(2).spacing([12.0, 10.0]).show(ui, |ui| {
                ui.label("Connect To:");
                ui.add(egui::TextEdit::singleline(&mut self.addr).desired_width(260.0)); ui.end_row();
                ui.label("Login:");
                ui.add(egui::TextEdit::singleline(&mut self.user).desired_width(260.0)); ui.end_row();
                ui.label("Password:");
                let pw = ui.add(egui::TextEdit::singleline(&mut self.pass).password(true).desired_width(260.0)); ui.end_row();
                if pw.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.connecting { self.go(); }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if self.connecting { ui.spinner(); ui.label("Connecting…"); }
                else if btn(ui, "  Connect  ").clicked() { self.go(); }
                if self.err.starts_with("CERT:") && ui.button("Forget certificate").clicked() {
                    api::forget(self.addr.trim().trim_start_matches("https://").trim_end_matches('/')); self.err.clear();
                }
            });
            if !self.err.is_empty() { ui.add_space(4.0); err_label(ui, self.err.trim_start_matches("CERT: ")); }
            ui.add_space(12.0);
            ui.label(RichText::new("Managed").strong().color(MUTED));
            let mut pick = None;
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("recent").striped(true).num_columns(2).spacing([24.0, 4.0]).show(ui, |ui| {
                    ui.label(RichText::new("Address").color(MUTED)); ui.label(RichText::new("Login").color(MUTED)); ui.end_row();
                    for l in &self.recent {
                        let mut p = l.splitn(2, ' ');
                        let (a, u) = (p.next().unwrap_or(""), p.next().unwrap_or(""));
                        if ui.add(egui::Label::new(a).sense(egui::Sense::click())).clicked() { pick = Some((a.to_string(), u.to_string())); }
                        ui.label(u); ui.end_row();
                    }
                });
            });
            if let Some((a, u)) = pick { self.addr = a; self.user = u; }
        });
    }
    fn go(&mut self) {
        self.err.clear(); self.connecting = true;
        let _ = self.tx.send(Msg::Connect(self.addr.trim().to_string(), self.user.trim().to_string(), self.pass.clone()));
    }

    fn window(&mut self, ui: &mut egui::Ui, w: &mut Win) {
        match w.kind {
            Kind::Terminal => self.w_terminal(ui, w),
            Kind::Resources => self.w_resources(ui),
            Kind::Interfaces => self.w_interfaces(ui, w),
            Kind::Addresses => self.w_addresses(ui),
            Kind::Wireless => self.w_wireless(ui, w),
            Kind::Clients => self.w_clients(ui, w),
            Kind::Routes => self.w_text(ui, "routes", "ip -4 route; echo; ip -6 route", true),
            Kind::Arp => self.w_text(ui, "arp", "ip neigh", true),
            Kind::Log => self.w_text(ui, "log", "logread | tail -n 500", false),
            Kind::Leases => self.w_leases(ui),
            Kind::Identity => self.w_identity(ui, w),
            Kind::Leds => self.w_leds(ui, w),
            Kind::Firmware => self.w_firmware(ui, w),
            Kind::Reboot => {
                ui.label("Restarts the router. Wi-Fi and the network are down for about a minute.");
                ui.add_space(8.0);
                if btn(ui, "Reboot").clicked() { self.confirm_reboot = true; }
            }
            Kind::QuickSet => self.w_quickset(ui, w),
            Kind::Ping | Kind::Traceroute => self.w_tool(ui, w),
        }
    }

    // ---------------------------------------------------------- Terminal ---------------------------------------
    fn w_terminal(&mut self, ui: &mut egui::Ui, w: &mut Win) {
        let id = w.id;
        let t = &mut w.term;
        let mut run: Option<String> = None;
        egui::Frame::new().fill(TERM_BG).inner_margin(egui::Margin::same(8)).corner_radius(CornerRadius::same(4)).show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            let h = ui.available_height() - 30.0;
            egui::ScrollArea::both().id_salt(("t", id)).max_height(h.max(60.0)).auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
                for (k, l) in &t.lines {
                    let c = match k { 1 => Color32::from_rgb(0xff, 0xb4, 0xa2), 2 => Color32::from_rgb(0xa8, 0x96, 0x8a), 3 => Color32::from_rgb(0xff, 0x9a, 0x52), 4 => Color32::from_rgb(0x7e, 0xe2, 0xa8), _ => Color32::from_rgb(0xf3, 0xe6, 0xda) };
                    ui.add(egui::Label::new(RichText::new(l).monospace().color(c)).wrap_mode(egui::TextWrapMode::Extend));
                }
                if t.scroll { ui.scroll_to_cursor(Some(egui::Align::BOTTOM)); t.scroll = false; }
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("[root@KullaBox {}]>", t.cwd)).monospace().color(Color32::from_rgb(0x7e, 0xe2, 0xa8)));
                let r = ui.add(egui::TextEdit::singleline(&mut t.input).font(egui::TextStyle::Monospace).text_color(Color32::WHITE)
                    .background_color(TERM_BG).frame(false).desired_width(f32::INFINITY).interactive(!t.busy).hint_text(if t.busy { "running…" } else { "" }));
                if !t.busy && !r.has_focus() && ui.input(|i| i.pointer.any_click()) == false && t.lines.len() <= 1 { r.request_focus(); }
                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { run = Some(std::mem::take(&mut t.input)); r.request_focus(); }
                if r.has_focus() {
                    if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) && t.hi > 0 { t.hi -= 1; t.input = t.hist[t.hi].clone(); }
                    if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) { t.hi = (t.hi + 1).min(t.hist.len()); t.input = t.hist.get(t.hi).cloned().unwrap_or_default(); }
                    if ui.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::L)) { t.lines.clear(); }
                    if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Tab)) && !t.input.contains(' ') {
                        let m: Vec<&String> = t.names.iter().filter(|n| n.starts_with(t.input.as_str())).collect();
                        if m.len() == 1 { t.input = format!("{} ", m[0]); }
                        else if m.len() > 1 { let l = m.iter().map(|x| format!("{x:<15}")).collect::<String>(); t.lines.push((0, l)); t.scroll = true; }
                        r.request_focus();
                    }
                }
            });
        });
        if let Some(c) = run {
            let t = &mut w.term;
            t.lines.push((4, format!("[root@KullaBox {}]> {c}", t.cwd)));
            t.scroll = true;
            let cmd = c.trim().to_string();
            if !cmd.is_empty() { t.hist.push(cmd.clone()); }
            t.hi = t.hist.len();
            if cmd == "clear" { t.lines.clear(); return; }
            if cmd.is_empty() { return; }
            t.busy = true;
            let cwd = t.cwd.clone();
            if t.names.is_empty() && cmd != "help" {
                // fetch the command list once for Tab completion
                self.job(&format!("termnames:{id}"), |c| c.call("kullabox", "term", json!({ "cmd": "help", "cwd": "/root" })));
            }
            self.job(&format!("term:{id}"), move |c| c.call("kullabox", "term", json!({ "cmd": cmd, "cwd": cwd })));
        }
        if let Some(Ok(v)) = self.data.remove(&format!("termnames:{id}")).map(|x| x.1) {
            let list = |x: &Value| x.as_array().map(|a| a.iter().map(s).collect::<Vec<_>>()).unwrap_or_default();
            w.term.names = list(&v["help"]["busybox"]).into_iter().chain(list(&v["help"]["other"])).collect();
        }
    }

    // ---------------------------------------------------------- Resources -------------------------------------
    fn w_resources(&mut self, ui: &mut egui::Ui) {
        self.want("sys", Duration::from_secs(3), |c| {
            let info = c.call("system", "info", json!({}))?;
            let board = c.call("system", "board", json!({}))?;
            let about = c.call("kullabox", "about", json!({})).unwrap_or(Value::Null);
            let health = c.call("kullabox", "health", json!({})).unwrap_or(Value::Null);
            Ok(json!({ "info": info, "board": board, "about": about, "health": health }))
        });
        match self.get("sys") {
            None => { ui.spinner(); }
            Some(Err(e)) => err_label(ui, e),
            Some(Ok(v)) => {
                let i = &v["info"];
                let mem = &i["memory"];
                let (tot, free) = (mem["total"].as_f64().unwrap_or(0.0), mem["available"].as_f64().or(mem["free"].as_f64()).unwrap_or(0.0));
                let load = |n: usize| i["load"][n].as_f64().unwrap_or(0.0) / 65536.0;
                let h = &v["health"];
                let mut rows: Vec<(&str, String)> = vec![
                    ("Uptime", dur(i["uptime"].as_u64().unwrap_or(0))),
                    ("Version", s(&v["about"]["version"])),
                    ("Board", s(&v["board"]["model"])),
                    ("CPU load", format!("{:.2} / {:.2} / {:.2}", load(0), load(1), load(2))),
                    ("Free memory", format!("{} of {}", bytes(free), bytes(tot))),
                ];
                if let Some(t) = h["cpu"].as_f64() { rows.push(("CPU temperature", format!("{t:.0} °C"))); }
                if let Some(o) = h["wifi"].as_object() { for (k, t) in o { rows.push((if k == "phy0" { "Wi-Fi 2.4G temp." } else { "Wi-Fi 5G temp." }, format!("{:.0} °C", t.as_f64().unwrap_or(0.0)))); } }
                if let (Some(u), Some(t)) = (h["storage"]["used"].as_f64(), h["storage"]["total"].as_f64()) { rows.push(("Storage (settings)", format!("{} of {}", bytes(u * 1024.0), bytes(t * 1024.0)))); }
                if let Some(c) = h["conntrack"].as_u64() { rows.push(("Connections", c.to_string())); }
                egui::Grid::new("res").num_columns(2).spacing([24.0, 8.0]).striped(true).show(ui, |ui| {
                    for (k, val) in rows { ui.label(RichText::new(k).color(MUTED)); ui.label(RichText::new(val).strong()); ui.end_row(); }
                });
            }
        }
    }

    // ---------------------------------------------------------- Interfaces ------------------------------------
    fn w_interfaces(&mut self, ui: &mut egui::Ui, w: &mut Win) {
        self.want("ifs", Duration::from_secs(3), |c| {
            let i = c.call("network.interface", "dump", json!({}))?;
            let d = c.call("network.device", "status", json!({}))?;
            Ok(json!({ "if": i["interface"], "dev": d }))
        });
        let Some(r) = self.get("ifs") else { ui.spinner(); return };
        let v = match r { Ok(v) => v.clone(), Err(e) => { err_label(ui, &e.clone()); return } };
        ui.label(RichText::new("Ports").strong());
        let mut rows = Vec::new();
        if let Some(o) = v["dev"].as_object() {
            let mut names: Vec<&String> = o.keys().filter(|k| !k.starts_with("lo")).collect();
            names.sort();
            for n in names {
                let d = &o[n.as_str()];
                let up = d["carrier"].as_bool().unwrap_or(false);
                let st = &d["statistics"];
                rows.push((n.clone(), vec![
                    RichText::new(if up { "R" } else { "" }).color(GOOD).strong(), RichText::new(n.as_str()),
                    RichText::new(s(&d["type"])), RichText::new(s(&d["speed"])), RichText::new(s(&d["macaddr"])),
                    RichText::new(bytes(st["rx_bytes"].as_f64().unwrap_or(0.0))), RichText::new(bytes(st["tx_bytes"].as_f64().unwrap_or(0.0))),
                ]));
            }
        }
        let h = ui.available_height() * 0.55;
        ui.allocate_ui(egui::vec2(ui.available_width(), h), |ui| {
            if let Some(k) = table(ui, "ifdev", &["", "Name", "Type", "Speed", "MAC address", "Rx", "Tx"], &rows, &w.sel) { w.sel = Some(k); }
        });
        ui.separator();
        ui.label(RichText::new("Networks").strong());
        let mut rows = Vec::new();
        for i in v["if"].as_array().cloned().unwrap_or_default() {
            let n = s(&i["interface"]);
            if n == "loopback" { continue; }
            let ip = i["ipv4-address"].as_array().map(|a| a.iter().map(|x| format!("{}/{}", s(&x["address"]), s(&x["mask"]))).collect::<Vec<_>>().join(", ")).unwrap_or_default();
            rows.push((format!("n{n}"), vec![
                RichText::new(if i["up"].as_bool().unwrap_or(false) { "up" } else { "down" }).color(if i["up"].as_bool().unwrap_or(false) { GOOD } else { BAD }),
                RichText::new(&n), RichText::new(s(&i["proto"])), RichText::new(s(&i["l3_device"])), RichText::new(ip),
                RichText::new(i["uptime"].as_u64().map(dur).unwrap_or_default()),
            ]));
        }
        table(ui, "ifnet", &["State", "Network", "Protocol", "Device", "IPv4", "Uptime"], &rows, &None);
    }

    fn w_addresses(&mut self, ui: &mut egui::Ui) {
        self.want("ifs", Duration::from_secs(5), |c| {
            let i = c.call("network.interface", "dump", json!({}))?;
            let d = c.call("network.device", "status", json!({}))?;
            Ok(json!({ "if": i["interface"], "dev": d }))
        });
        let Some(Ok(v)) = self.get("ifs").cloned() else { ui.spinner(); return };
        let mut rows = Vec::new();
        for i in v["if"].as_array().cloned().unwrap_or_default() {
            for (fam, key) in [("IPv4", "ipv4-address"), ("IPv6", "ipv6-address")] {
                for a in i[key].as_array().cloned().unwrap_or_default() {
                    rows.push((String::new(), vec![RichText::new(format!("{}/{}", s(&a["address"]), s(&a["mask"]))).strong(), RichText::new(fam), RichText::new(s(&i["interface"])), RichText::new(s(&i["l3_device"]))]));
                }
            }
        }
        table(ui, "addr", &["Address", "Family", "Network", "Interface"], &rows, &None);
    }

    // ---------------------------------------------------------- Wireless --------------------------------------
    fn w_wireless(&mut self, ui: &mut egui::Ui, w: &mut Win) {
        self.want("wl", Duration::from_secs(60), |c| c.call("uci", "get", json!({ "config": "wireless" })));
        let Some(r) = self.get("wl").cloned() else { ui.spinner(); return };
        let v = match r { Ok(v) => v, Err(e) => { err_label(ui, &e); return } };
        let vals = v["values"].as_object().cloned().unwrap_or_default();
        let mut rows = Vec::new();
        let mut keys: Vec<&String> = vals.keys().collect();
        keys.sort();
        for k in &keys {
            let x = &vals[k.as_str()];
            if s(&x[".type"]) != "wifi-iface" { continue; }
            let radio = s(&x["device"]);
            let band = s(&vals.get(&radio).map(|r| r["band"].clone()).unwrap_or(Value::Null));
            let on = s(&x["disabled"]) != "1";
            rows.push((k.to_string(), vec![
                RichText::new(if on { "R" } else { "X" }).color(if on { GOOD } else { BAD }).strong(), RichText::new(k.as_str()), RichText::new(s(&x["ssid"])).strong(),
                RichText::new(match band.as_str() { "2g" => "2.4 GHz", "5g" => "5 GHz", b => b }), RichText::new(s(&x["mode"])), RichText::new(s(&x["encryption"])),
                RichText::new(s(&x["network"])), RichText::new(if s(&x["hidden"]) == "1" { "yes" } else { "" }),
            ]));
        }
        ui.label(RichText::new("Wi-Fi networks").strong());
        ui.allocate_ui(egui::vec2(ui.available_width(), 130.0), |ui| {
            if let Some(k) = table(ui, "wlif", &["", "Name", "SSID", "Band", "Mode", "Security", "Network", "Hidden"], &rows, &w.sel) { w.sel = Some(k); w.form = Form::default(); }
        });
        let mut rrows = Vec::new();
        for k in &keys {
            let x = &vals[k.as_str()];
            if s(&x[".type"]) != "wifi-device" { continue; }
            rrows.push((k.to_string(), vec![RichText::new(k.as_str()), RichText::new(s(&x["band"])), RichText::new(s(&x["channel"])), RichText::new(s(&x["htmode"])),
                RichText::new(if s(&x["txpower"]).is_empty() { "max".to_string() } else { format!("{} dBm", s(&x["txpower"])) }), RichText::new(s(&x["country"])),
                RichText::new(if s(&x["disabled"]) == "1" { "off" } else { "on" })]));
        }
        ui.label(RichText::new("Radios").strong());
        ui.allocate_ui(egui::vec2(ui.available_width(), 80.0), |ui| {
            if let Some(k) = table(ui, "wlrad", &["Radio", "Band", "Channel", "Width", "TX power", "Country", "State"], &rrows, &w.sel) { w.sel = Some(k); w.form = Form::default(); }
        });
        ui.separator();
        let Some(sel) = w.sel.clone() else { ui.label(RichText::new("Select a network or a radio to edit it.").color(MUTED)); return };
        let Some(x) = vals.get(&sel).cloned() else { return };
        let iface = s(&x[".type"]) == "wifi-iface";
        let f = &mut w.form;
        if !f.loaded {
            for k in ["ssid", "key", "encryption", "channel", "htmode", "txpower"] { f.f.insert(k.into(), s(&x[k])); }
            f.b.insert("on".into(), s(&x["disabled"]) != "1");
            f.b.insert("hidden".into(), s(&x["hidden"]) == "1");
            f.loaded = true;
        }
        ui.label(RichText::new(format!("Edit {sel}")).strong());
        egui::Grid::new("wled").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label("Enabled"); ui.checkbox(f.b.get_mut("on").unwrap(), ""); ui.end_row();
            if iface {
                ui.label("SSID"); ui.text_edit_singleline(f.f.get_mut("ssid").unwrap()); ui.end_row();
                ui.label("Security");
                egui::ComboBox::from_id_salt("enc").selected_text(f.f["encryption"].clone()).show_ui(ui, |ui| {
                    for e in ["sae-mixed", "psk2", "sae", "psk-mixed", "none"] { ui.selectable_value(f.f.get_mut("encryption").unwrap(), e.to_string(), e); }
                }); ui.end_row();
                ui.label("Password"); ui.add(egui::TextEdit::singleline(f.f.get_mut("key").unwrap()).password(true)); ui.end_row();
                ui.label("Hidden"); ui.checkbox(f.b.get_mut("hidden").unwrap(), ""); ui.end_row();
            } else {
                ui.label("Channel"); ui.text_edit_singleline(f.f.get_mut("channel").unwrap()); ui.end_row();
                ui.label("Width (htmode)"); ui.text_edit_singleline(f.f.get_mut("htmode").unwrap()); ui.end_row();
                ui.label("TX power (dBm, empty = max)"); ui.text_edit_singleline(f.f.get_mut("txpower").unwrap()); ui.end_row();
            }
        });
        if btn(ui, "Apply").clicked() {
            let mut vals = serde_json::Map::new();
            vals.insert("disabled".into(), json!(if f.b["on"] { "0" } else { "1" }));
            if iface {
                let k = f.f["key"].clone();
                if f.f["encryption"] != "none" && (k.len() < 8 || k.len() > 63) { self.say("The password needs 8 to 63 characters"); return; }
                for n in ["ssid", "encryption", "key"] { vals.insert(n.into(), json!(f.f[n])); }
                vals.insert("hidden".into(), json!(if f.b["hidden"] { "1" } else { "0" }));
            } else { for n in ["channel", "htmode", "txpower"] { vals.insert(n.into(), json!(f.f[n])); } }
            let sec = sel.clone();
            self.job("w:Wireless", move |c| { c.call("uci", "set", json!({ "config": "wireless", "section": sec, "values": vals }))?; uci_apply(c) });
            w.form.loaded = false;
        }
    }

    // ---------------------------------------------------------- Wi-Fi clients ---------------------------------
    fn w_clients(&mut self, ui: &mut egui::Ui, w: &mut Win) {
        self.want("cl", Duration::from_secs(3), |c| {
            let mut out = serde_json::Map::new();
            for d in c.list("hostapd.*")? {
                let v = c.call(&d, "get_clients", json!({})).unwrap_or(Value::Null);
                out.insert(d, v["clients"].clone());
            }
            let hosts = c.call("kullabox", "hosts", json!({})).unwrap_or(Value::Null);
            Ok(json!({ "ap": out, "hosts": hosts["hosts"] }))
        });
        let Some(r) = self.get("cl").cloned() else { ui.spinner(); return };
        let v = match r { Ok(v) => v, Err(e) => { err_label(ui, &e); return } };
        let mut rows = Vec::new();
        let mut devof = HashMap::new();
        for (d, cl) in v["ap"].as_object().cloned().unwrap_or_default() {
            let band = if d.contains("phy0") { "2.4 GHz" } else { "5 GHz" };
            for (mac, c) in cl.as_object().cloned().unwrap_or_default() {
                let m = mac.to_lowercase();
                let h = &v["hosts"][m.as_str()];
                devof.insert(m.clone(), d.clone());
                let sig = c["signal"].as_i64().unwrap_or(0);
                let use_ = c["bytes"]["rx"].as_f64().unwrap_or(0.0) + c["bytes"]["tx"].as_f64().unwrap_or(0.0);
                let rate = |x: &Value| x.as_f64().map(|r| format!("{:.0}", r / 1000.0)).unwrap_or_default();
                rows.push((m.clone(), vec![
                    RichText::new(&m).monospace(), RichText::new(s(&h["ip"])), RichText::new(s(&h["name"])).strong(), RichText::new(band),
                    RichText::new(format!("{sig} dBm")).color(if sig > -65 { GOOD } else if sig > -75 { Color32::from_rgb(0xb7, 0x79, 0x1f) } else { BAD }),
                    RichText::new(format!("{} / {}", rate(&c["rate"]["tx"]), rate(&c["rate"]["rx"]))), RichText::new(bytes(use_)),
                ]));
            }
        }
        rows.sort_by(|a, b| a.0.cmp(&b.0));
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{} clients", rows.len())).strong());
            if let Some(m) = w.sel.clone() {
                if let Some(d) = devof.get(&m).cloned() {
                    if ui.button("Reconnect").clicked() {
                        let (d2, m2) = (d.clone(), m.clone());
                        self.job("w:Reconnect", move |c| c.call(&d2, "del_client", json!({ "addr": m2, "reason": 5, "deauth": true, "ban_time": 0 })));
                    }
                    if ui.button(RichText::new("Block").color(BAD)).clicked() {
                        let m2 = m.clone();
                        self.job("w:Block", move |c| {
                            let wl = c.call("uci", "get", json!({ "config": "wireless" }))?;
                            for (k, x) in wl["values"].as_object().cloned().unwrap_or_default() {
                                if s(&x[".type"]) != "wifi-iface" { continue; }
                                let mut l: Vec<String> = x["maclist"].as_array().map(|a| a.iter().map(s).collect()).unwrap_or_default();
                                if s(&x["macfilter"]) == "allow" { continue; }
                                if !l.contains(&m2) { l.push(m2.clone()); }
                                c.call("uci", "set", json!({ "config": "wireless", "section": k, "values": { "macfilter": "deny", "maclist": l } }))?;
                            }
                            uci_apply(c)
                        });
                    }
                }
            }
        });
        if let Some(k) = table(ui, "cl", &["MAC address", "IP address", "Name", "Band", "Signal", "Rate Tx/Rx (Mbps)", "Usage"], &rows, &w.sel) { w.sel = Some(k); }
    }

    // ---------------------------------------------------------- simple text windows ---------------------------
    fn w_text(&mut self, ui: &mut egui::Ui, key: &str, cmd: &'static str, table_like: bool) {
        self.want(key, Duration::from_secs(if table_like { 5 } else { 4 }), move |c| term(c, cmd).map(Value::String));
        ui.horizontal(|ui| { if ui.button("Refresh").clicked() { self.data.remove(key); } });
        match self.get(key) {
            None => { ui.spinner(); }
            Some(Err(e)) => err_label(ui, e),
            Some(Ok(v)) => {
                let t = s(v);
                egui::ScrollArea::both().id_salt(key).auto_shrink([false, false]).stick_to_bottom(!table_like).show(ui, |ui| {
                    for l in t.lines() { ui.add(egui::Label::new(RichText::new(l).monospace()).wrap_mode(egui::TextWrapMode::Extend)); }
                });
            }
        }
    }

    fn w_leases(&mut self, ui: &mut egui::Ui) {
        self.want("leases", Duration::from_secs(10), |c| {
            let t = term(c, "cat /tmp/dhcp.leases 2>/dev/null")?;
            let h = c.call("kullabox", "hosts", json!({})).unwrap_or(Value::Null);
            Ok(json!({ "file": t, "hosts": h["hosts"] }))
        });
        let Some(Ok(v)) = self.get("leases").cloned() else { ui.spinner(); return };
        let mut rows = Vec::new();
        let mut seen = HashSet::new();
        for l in s(&v["file"]).lines() {
            let p: Vec<&str> = l.split_whitespace().collect();
            if p.len() < 4 { continue; }
            let exp = p[0].parse::<u64>().unwrap_or(0);
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            seen.insert(p[1].to_lowercase());
            rows.push((String::new(), vec![RichText::new(p[2]).strong(), RichText::new(p[1]).monospace(), RichText::new(if p[3] == "*" { "" } else { p[3] }),
                RichText::new(if exp > now { dur(exp - now) } else { "static".into() }), RichText::new("dhcp")]));
        }
        for (m, h) in v["hosts"].as_object().cloned().unwrap_or_default() {
            if seen.contains(&m) || s(&h["ip"]).is_empty() { continue; }
            rows.push((String::new(), vec![RichText::new(s(&h["ip"])).strong(), RichText::new(&m).monospace(), RichText::new(s(&h["name"])), RichText::new(""), RichText::new("seen")]));
        }
        if rows.is_empty() { ui.label(RichText::new("No leases: in AP mode the main router gives the addresses.").color(MUTED)); }
        table(ui, "leases", &["Address", "MAC address", "Host name", "Expires after", "Source"], &rows, &None);
    }

    // ---------------------------------------------------------- System ----------------------------------------
    fn w_identity(&mut self, ui: &mut egui::Ui, w: &mut Win) {
        let Some(Ok(v)) = self.get("sysid").cloned() else { ui.spinner(); return };
        let sec = v["values"].as_object().and_then(|o| o.keys().next().cloned()).unwrap_or_default();
        if !w.form.loaded { w.form.f.insert("n".into(), self.identity.clone()); w.form.loaded = true; }
        ui.horizontal(|ui| { ui.label("Identity"); ui.text_edit_singleline(w.form.f.get_mut("n").unwrap()); });
        if btn(ui, "Apply").clicked() {
            let n = w.form.f["n"].trim().to_string();
            if n.is_empty() || !n.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') { self.say("Use letters, digits and -"); return; }
            self.data.remove("sysid");
            self.job("w:Identity", move |c| { c.call("uci", "set", json!({ "config": "system", "section": sec, "values": { "hostname": n } }))?; uci_apply(c) });
        }
    }

    fn w_leds(&mut self, ui: &mut egui::Ui, w: &mut Win) {
        self.want("leds", Duration::from_secs(60), |c| c.call("uci", "get", json!({ "config": "kullabox", "section": "led" })).or(Ok(Value::Null)));
        if !w.form.loaded {
            let Some(Ok(v)) = self.get("leds") else { ui.spinner(); return };
            w.form.b.insert("on".into(), s(&v["values"]["off"]) != "1");
            w.form.loaded = true;
        }
        ui.checkbox(w.form.b.get_mut("on").unwrap(), "Device lights on");
        ui.label(RichText::new("Off: every light on the router stays dark, also after a reboot.").color(MUTED));
        if btn(ui, "Apply").clicked() {
            let on = w.form.b["on"];
            self.data.remove("leds");
            self.job("w:LEDs", move |c| c.call("kullabox", "ledSet", json!({ "on": on })));
        }
    }

    fn w_firmware(&mut self, ui: &mut egui::Ui, w: &mut Win) {
        self.want("about", Duration::from_secs(300), |c| c.call("kullabox", "about", json!({})));
        if let Some(Ok(v)) = self.get("about") { ui.label(RichText::new(format!("Installed: {}", s(&v["version"]))).strong()); }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if btn(ui, "Check for updates").clicked() { self.data.remove("upd"); self.job("upd", |c| c.call("kullabox", "updateCheck", json!({}))); }
            if let Some(Ok(v)) = self.get("upd").cloned() {
                let newer = !s(&v["latest"]).is_empty() && v["latest"] != v["current"];
                if newer && ui.button("Download").clicked() { self.data.remove("dl"); self.job("dl", |c| c.call("kullabox", "updateDownload", json!({}))); }
            }
            if let Some(Ok(v)) = self.get("dl").cloned() {
                if v["valid"].as_bool().unwrap_or(false) {
                    ui.checkbox(w.form.b.entry("keep".into()).or_insert(true), "Keep settings");
                    if btn(ui, "Install").clicked() {
                        let keep = w.form.b["keep"];
                        self.job("w:Install", move |c| c.call("kullabox", "upgrade", json!({ "keep": keep })));
                        self.say("Installing: the router restarts by itself in about 3 minutes");
                    }
                }
            }
        });
        for (k, label) in [("upd", "Check"), ("dl", "Download")] {
            match self.get(k) {
                Some(Err(e)) => err_label(ui, &format!("{label}: {e}")),
                Some(Ok(v)) if k == "upd" => {
                    if v.get("error").is_some() { err_label(ui, &s(&v["error"])); }
                    else if v["latest"] == v["current"] { ui.colored_label(GOOD, format!("You have the latest version ({}).", s(&v["current"]))); }
                    else { ui.colored_label(ORANGE_DK, RichText::new(format!("New version available: {}", s(&v["latest"]))).strong()); if !s(&v["notes"]).is_empty() { ui.label(s(&v["notes"])); } }
                }
                Some(Ok(v)) => {
                    if v["valid"].as_bool().unwrap_or(false) { ui.colored_label(GOOD, "Downloaded and verified. Press Install."); } else { err_label(ui, &format!("Download failed: {}", s(&v["error"]))); }
                }
                None => {}
            }
        }
        if self.pending.contains("upd") || self.pending.contains("dl") { ui.spinner(); }
    }

    // ---------------------------------------------------------- Quick Set -------------------------------------
    fn w_quickset(&mut self, ui: &mut egui::Ui, w: &mut Win) {
        self.want("wl", Duration::from_secs(60), |c| c.call("uci", "get", json!({ "config": "wireless" })));
        self.want("qsmode", Duration::from_secs(60), |c| c.call("uci", "get", json!({ "config": "kullabox" })).or(Ok(Value::Null)));
        let Some(Ok(v)) = self.get("wl").cloned() else { ui.spinner(); return };
        let r0 = v["values"]["default_radio0"].clone();
        if !w.form.loaded {
            w.form.f.insert("ssid".into(), s(&r0["ssid"]));
            w.form.f.insert("key".into(), s(&r0["key"]));
            w.form.f.insert("id".into(), self.identity.clone());
            w.form.loaded = true;
        }
        if let Some(Ok(m)) = self.get("qsmode") {
            let mode = m["values"].as_object().and_then(|o| o.values().find_map(|x| x["mode"].as_str().map(str::to_string))).unwrap_or_else(|| "router".into());
            ui.label(RichText::new(format!("Mode: {mode}")).strong().color(ORANGE_DK));
            ui.label(RichText::new("Change the mode in the web page (Quick Setup): it re-wires the network.").small().color(MUTED));
        }
        ui.add_space(6.0);
        egui::Grid::new("qs").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
            ui.label("Identity"); ui.text_edit_singleline(w.form.f.get_mut("id").unwrap()); ui.end_row();
            ui.label("Wi-Fi name (both bands)"); ui.text_edit_singleline(w.form.f.get_mut("ssid").unwrap()); ui.end_row();
            ui.label("Wi-Fi password"); ui.add(egui::TextEdit::singleline(w.form.f.get_mut("key").unwrap()).password(true)); ui.end_row();
        });
        if btn(ui, "Apply").clicked() {
            let (ssid, key, id) = (w.form.f["ssid"].trim().to_string(), w.form.f["key"].clone(), w.form.f["id"].trim().to_string());
            if ssid.is_empty() || key.len() < 8 || key.len() > 63 { self.say("Wi-Fi name required; password 8 to 63 characters"); return; }
            let sec = self.get("sysid").and_then(|r| r.as_ref().ok()).and_then(|v| v["values"].as_object().and_then(|o| o.keys().next().cloned())).unwrap_or_default();
            self.data.remove("sysid");
            self.job("w:Quick Set", move |c| {
                for r in ["default_radio0", "default_radio1"] { c.call("uci", "set", json!({ "config": "wireless", "section": r, "values": { "ssid": ssid, "key": key } }))?; }
                if !id.is_empty() && !sec.is_empty() { c.call("uci", "set", json!({ "config": "system", "section": sec, "values": { "hostname": id } }))?; }
                uci_apply(c)
            });
            w.form.loaded = false;
        }
    }

    // ---------------------------------------------------------- Ping / Traceroute -----------------------------
    fn w_tool(&mut self, ui: &mut egui::Ui, w: &mut Win) {
        let key = format!("tool{}", w.id);
        if !w.form.loaded { w.form.f.insert("h".into(), "8.8.8.8".into()); w.form.loaded = true; }
        ui.horizontal(|ui| {
            ui.label("Address");
            ui.add(egui::TextEdit::singleline(w.form.f.get_mut("h").unwrap()).desired_width(220.0));
            let busy = self.pending.contains(&key);
            if busy { ui.spinner(); }
            else if btn(ui, "Start").clicked() {
                let h = w.form.f["h"].trim().to_string();
                if h.is_empty() || !h.chars().all(|c| c.is_ascii_alphanumeric() || ".:-".contains(c)) { self.say("Invalid address"); return; }
                let cmd = if w.kind == Kind::Ping { format!("ping -c 5 -W 2 {h}") } else { format!("traceroute -w 2 -q 1 -m 20 {h}") };
                self.data.remove(&key);
                self.job(&key, move |c| term(c, &cmd).map(Value::String));
            }
        });
        if let Some(r) = self.get(&key) {
            match r {
                Err(e) => err_label(ui, e),
                Ok(v) => { egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| { for l in s(v).lines() { ui.label(RichText::new(l).monospace()); } }); }
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    let vp = egui::ViewportBuilder::default().with_inner_size([1280.0, 800.0]).with_min_inner_size([760.0, 480.0]).with_title("KullaBox");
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

impl App {
    /// tests: KULLABOX_AUTO="address|user|password|Window,Window" connects and opens those windows;
    /// KULLABOX_SHOT=file.png saves a picture of KullaBox's own window after ~8 s and closes it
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
                self.menu_open.insert("sys".into());
                for w in p[3].split(',') {
                    let k = [Kind::QuickSet, Kind::Interfaces, Kind::Wireless, Kind::Clients, Kind::Addresses, Kind::Routes, Kind::Leases, Kind::Arp, Kind::Resources,
                        Kind::Identity, Kind::Leds, Kind::Firmware, Kind::Reboot, Kind::Log, Kind::Ping, Kind::Traceroute, Kind::Terminal].into_iter().find(|k| format!("{k:?}") == w);
                    if let Some(k) = k { self.open(k); }
                }
                if let Some(t) = self.wins.iter_mut().find(|w| w.kind == Kind::Terminal) { t.term.input = "help".into(); }
            }
            if n == 40 {
                if let Some(id) = self.wins.iter().find(|w| w.kind == Kind::Terminal).map(|w| w.id) {
                    if let Some(w) = self.wins.iter_mut().find(|w| w.id == id) { w.term.busy = true; w.term.lines.push((4, "[root@KullaBox /root]> help".into())); }
                    self.job(&format!("term:{id}"), |c| c.call("kullabox", "term", json!({ "cmd": "help", "cwd": "/root" })));
                }
            }
        }
        if let Some(f) = shot {
            if n == 80 { ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default())); }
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

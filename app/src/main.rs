//! KullaBox for Windows: standalone compact Login window expanding into a hybrid Console Desktop
//! (docked full-width tabs with 1-click pop-out to WinBox floating windows, Light & Dark Console themes,
//! multi-router switcher, live RTT/telemetry bar, and New Terminal).
#![windows_subsystem = "windows"]
mod api;
mod home;
mod last;
mod more;
mod net;
mod oui;
mod pages;
mod sys;
mod ui;

use eframe::egui::{self, pos2, vec2, Color32, CornerRadius, RichText, Stroke};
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
pub struct Win {
    pub id: u64, pub key: String, pub open: bool, pub docked: bool,
    pub term: TermState,
    pub f: HashMap<String, String>, pub b: HashMap<String, bool>, pub loaded: bool,
    pub sel: Option<String>, pub editing: Option<String>,
    pub sure: bool,
    pub min: bool,
}
impl Default for Win {
    fn default() -> Self {
        Win { id: 0, key: String::new(), open: false, docked: true, term: Default::default(), f: Default::default(), b: Default::default(), loaded: false, sel: None, editing: None, sure: false, min: false }
    }
}

pub struct App {
    tx: Sender<Msg>, rx: Receiver<(String, Result<Value, String>)>,
    pub addr: String, pub user: String, pass: String, recent: Vec<String>, connecting: bool, err: String,
    pub connected: bool, was_connected: bool, login_sized: bool,
    pub identity: String, pub mode: String, pub dark: bool,
    pub data: HashMap<String, (Instant, Result<Value, String>)>, pub pending: HashSet<String>,
    wins: Vec<Win>, next_id: u64, pub open_groups: HashSet<String>, pub focus: Option<u64>,
    status: String, status_ok: bool, status_t: Instant, pub to_open: Vec<String>,
    pub search: String, pub search_focus: bool, pub favs: Vec<String>,
    pub active: Option<u64>, show_pw: bool, pub counts: (u64, u64), pub pinned_tab: bool, tagged: bool,
    pub flyout: Option<(String, egui::Rect)>,
    pub rtt_ms: Option<u64>, pub net_err: bool, pub update_avail: Option<String>,
    pub traffic_hist: Vec<(f32, f32)>, pub last_traffic: Option<(f64, f64, Instant)>,
    pub client_rates: HashMap<String, (Instant, f64, f64, f64, f64)>,
}

fn recent_file() -> std::path::PathBuf { api::data_dir().join("recent.txt") }

impl App {
    fn new(cc: &eframe::CreationContext) -> App {
        style(&cc.egui_ctx);
        let dark = is_dark();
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
        App {
            tx, rx, addr, user, pass: String::new(), recent, connecting: false, err: String::new(),
            connected: false, was_connected: false, login_sized: false,
            identity: String::new(), mode: "router".into(), dark,
            data: HashMap::new(), pending: HashSet::new(), wins: Vec::new(), next_id: 1, open_groups: og, focus: None,
            status: String::new(), status_ok: true, status_t: Instant::now(), to_open: Vec::new(),
            search: String::new(), search_focus: false, favs: pages::load_favs(), active: None, show_pw: false,
            counts: (0, 0), pinned_tab: false, tagged: false, flyout: None,
            rtt_ms: None, net_err: false, update_avail: None,
            traffic_hist: Vec::new(), last_traffic: None, client_rates: HashMap::new(),
        }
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
        let force_float = key.strip_prefix("pop:");
        let key = force_float.unwrap_or(key);
        if key != "terminal" {
            if let Some(w) = self.wins.iter_mut().find(|w| w.key == key) {
                w.open = true; w.min = false;
                if force_float.is_some() { w.docked = false; }
                self.focus = Some(w.id); self.active = Some(w.id);
                return;
            }
        }
        let docked = key != "terminal" && force_float.is_none();
        let mut w = Win { id: self.next_id, key: key.to_string(), open: true, docked, ..Default::default() };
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
    fn disconnect(&mut self) {
        self.connected = false;
        self.wins.clear();
        self.data.clear();
        self.pending.clear();
        self.pass.clear();
        self.rtt_ms = None;
        self.net_err = false;
        self.update_avail = None;
        self.traffic_hist.clear();
        self.last_traffic = None;
        self.client_rates.clear();
    }
    fn go(&mut self) {
        self.err.clear(); self.connecting = true;
        let _ = self.tx.send(Msg::Connect(self.addr.trim().to_string(), self.user.trim().to_string(), self.pass.clone()));
    }

    fn receive(&mut self) {
        while let Ok((k, r)) = self.rx.try_recv() {
            if k == "@login" {
                self.connecting = false;
                match r {
                    Ok(_) => {
                        self.connected = true;
                        self.err.clear();
                        self.tagged = false;
                        self.save_recent(None);
                        self.open("home");
                    }
                    Err(e) => self.err = e,
                }
                continue;
            }
            self.pending.remove(&k);
            if k == "upd_banner" || k == "upd" {
                if let Ok(v) = &r {
                    let cur = s(&v["current"]);
                    let lat = s(&v["latest"]);
                    if pages::ver_newer(&lat, &cur) && v.get("error").is_none() {
                        self.update_avail = Some(lat);
                    }
                }
                if k == "upd_banner" { continue; }
            }
            if k == "bar" {
                match &r {
                    Ok(v) => {
                        self.net_err = false;
                        if let Some(ms) = v["rtt_ms"].as_u64() { self.rtt_ms = Some(ms); }
                    }
                    Err(_) => { self.net_err = true; }
                }
            }
            if let Some(t) = k.strip_prefix("term:") {
                let id: u64 = t.parse().unwrap_or(0);
                if let Some(w) = self.wins.iter_mut().find(|w| w.id == id) { pages::term_result(&mut w.term, &r); }
                continue;
            }
            if let Some(msg) = k.strip_prefix("w:") {
                match &r { Ok(_) => self.say(format!("{msg}: saved and applied"), true), Err(e) => self.say(format!("{msg}: {e}"), false) }
                self.data.retain(|x, _| x.starts_with("tool") || x.starts_with("upd") || x.starts_with("dl") || x == "changelog");
                for w in self.wins.iter_mut() { w.loaded = false; w.editing = None; }
            }
            self.data.insert(k, (Instant::now(), r));
        }
    }

    fn sync_viewport(&mut self, ctx: &egui::Context) {
        let login_h = (470.0 + (self.recent.len().min(4) as f32) * 46.0).clamp(470.0, 650.0);
        if self.connected && !self.was_connected {
            self.was_connected = true;
            self.login_sized = false;
            let mon = ctx.input(|i| i.viewport().monitor_size);
            let target = mon.map(|m| vec2((m.x - 40.0).min(1380.0), (m.y - 60.0).min(860.0))).unwrap_or(vec2(1380.0, 860.0));
            ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(vec2(960.0, 600.0)));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(target));
            if let Some(m) = mon {
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos2(((m.x - target.x) * 0.5).max(0.0), ((m.y - target.y) * 0.5).max(0.0))));
            }
        } else if !self.connected && (self.was_connected || !self.login_sized) {
            self.was_connected = false;
            self.login_sized = true;
            let mon = ctx.input(|i| i.viewport().monitor_size);
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(vec2(420.0, 460.0)));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(456.0, login_h)));
            if let Some(m) = mon {
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos2(((m.x - 456.0) * 0.5).max(0.0), ((m.y - login_h) * 0.5).max(0.0))));
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
        self.test_hooks(ctx);
        self.receive();
        self.sync_viewport(ctx);
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::K)) { self.search_focus = true; }
        if !self.connected { self.connect_ui(ctx); return; }

        paint_bg(ctx);

        self.want("kb", Duration::from_secs(30), |c| {
            let sys = c.call("uci", "get", json!({ "config": "system", "type": "system" }))?;
            let kb = c.call("uci", "get", json!({ "config": "kullabox" })).unwrap_or(Value::Null);
            let about = c.call("kullabox", "about", json!({})).unwrap_or(Value::Null);
            Ok(json!({ "sys": sys, "kb": kb, "about": about }))
        });
        // telemetry for bottom bar, RTT badge, and sidebar counts
        self.want("bar", Duration::from_secs(5), |c| {
            let t0 = Instant::now();
            let info = c.call("system", "info", json!({}))?;
            let rtt_ms = t0.elapsed().as_millis() as u64;
            let health = c.call("kullabox", "health", json!({})).unwrap_or(Value::Null);
            let mut ncl = 0;
            for d in c.list("hostapd.*").unwrap_or_default() {
                ncl += c.call(&d, "get_clients", json!({})).ok().and_then(|v| v["clients"].as_object().map(|o| o.len())).unwrap_or(0);
            }
            let nh = c.call("kullabox", "hosts", json!({})).ok().and_then(|v| v["hosts"].as_object().map(|o| o.len())).unwrap_or(0);
            Ok(json!({ "info": info, "health": health, "clients": ncl, "hosts": nh, "rtt_ms": rtt_ms }))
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
        let bar_val = self.get("bar").and_then(|r| r.as_ref().ok()).cloned().unwrap_or(Value::Null);
        self.counts = (bar_val["clients"].as_u64().unwrap_or(0), bar_val["hosts"].as_u64().unwrap_or(0));

        // ---------------------------------------------------------------- top bar (48px)
        let mut switch_to: Option<(String, String)> = None;
        egui::TopBottomPanel::top("top").frame(egui::Frame::new().inner_margin(egui::Margin { left: 12, right: 12, top: 8, bottom: 4 })).show_separator_line(false).show(ctx, |ui| {
            let whole = ui.max_rect();
            drag_area(ui, whole);
            panel_frame().corner_radius(CornerRadius::same(12)).inner_margin(egui::Margin::symmetric(12, 6)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    logo(ui, 24.0);
                    ui.add_space(4.0);
                    ui.label(RichText::new("KULLABOX").font(bold(14.0)).color(ink()).extra_letter_spacing(0.6));
                    ui.add_space(4.0);

                    // Quick Router Switcher dropdown pill
                    let id = if self.identity.is_empty() { "KULLAOS".to_string() } else { self.identity.to_uppercase() };
                    let sw_id = ui.make_persistent_id("rswitch");
                    let sw_txt = format!("{id} · OS {version} ▾");
                    let sw_g = ui.painter().layout_no_wrap(sw_txt.clone(), bold(10.5), ORANGE_DK);
                    let (sw_r, sw_resp) = ui.allocate_exact_size(sw_g.size() + vec2(14.0, 8.0), egui::Sense::click());
                    ui.painter().rect_filled(sw_r, CornerRadius::same(5), rgba(255, 61, 0, if sw_resp.hovered() { 48 } else { 28 }));
                    ui.painter().rect_stroke(sw_r, CornerRadius::same(5), Stroke::new(1.0_f32, rgba(255, 61, 0, 75)), egui::StrokeKind::Inside);
                    ui.painter().galley(sw_r.min + vec2(7.0, 4.0), sw_g, ORANGE_DK);
                    if sw_resp.hovered() { ctx.set_cursor_icon(egui::CursorIcon::PointingHand); }
                    if sw_resp.clicked() { ui.memory_mut(|m| m.toggle_popup(sw_id)); }
                    egui::popup::popup_below_widget(ui, sw_id, &sw_resp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
                        ui.set_min_width(240.0);
                        ui.label(caps("Switch Router"));
                        ui.separator();
                        for l in &self.recent {
                            let l2 = l.replace('|', " ");
                            let p: Vec<&str> = l2.splitn(3, ' ').collect();
                            let (ra, ru, rt) = (p.first().copied().unwrap_or(""), p.get(1).copied().unwrap_or(""), p.get(2).copied().unwrap_or(""));
                            let cur = ra == self.addr.trim() && ru == self.user.trim();
                            let lbl = if rt.is_empty() { format!("{ru}@{ra}") } else { format!("{ru}@{ra}  [{rt}]") };
                            if ui.add(egui::Button::new(RichText::new(lbl).font(if cur { bold(12.0) } else { mono(12.0) }).color(if cur { ORANGE_DK } else { ink() })).frame(false).min_size(vec2(228.0, 26.0))).clicked() {
                                if !cur { switch_to = Some((ra.to_string(), ru.to_string())); }
                            }
                        }
                    });

                    ui.label(RichText::new(format!("{}@{}", self.user, self.addr.trim_start_matches("https://").trim_start_matches("http://"))).font(mono(12.0)).color(sub_ink()));
                    if let Some(ms) = self.rtt_ms {
                        let rc = if self.net_err { BAD } else if ms < 40 { GOOD } else if ms < 150 { WARN } else { BAD };
                        pill(ui, &format!("{ms} ms"), rc);
                    } else if self.net_err {
                        pill(ui, "OFFLINE", BAD);
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        window_buttons(ui, true);
                        ui.add_space(6.0);
                        ui.separator();
                        ui.add_space(4.0);
                        if danger_btn(ui, "Log out").clicked() { self.disconnect(); }
                        if white_btn(ui, if self.dark { "LIGHT" } else { "DARK" }, 28.0).clicked() {
                            self.dark = !self.dark;
                            set_dark(ctx, self.dark);
                        }
                        egui::Frame::new().fill(card_bg()).stroke(Stroke::new(1.0_f32, line())).corner_radius(CornerRadius::same(6)).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
                            ui.horizontal(|ui| { ui.label(RichText::new(pages::mode_short(&self.mode)).font(bold(11.5)).color(ink())); ui.label(RichText::new("MODE:").font(bold(11.0)).color(muted())); dot(ui, GOOD); });
                        });
                        if let Some(ver) = self.update_avail.clone() {
                            if ghost_btn(ui, &format!("UPDATE {ver}")).clicked() { self.to_open.push("firmware".into()); }
                        }
                        if self.status_t.elapsed() < Duration::from_secs(8) && !self.status.is_empty() {
                            pill(ui, &self.status.clone(), if self.status_ok { GOOD } else { BAD });
                        }
                    });
                });
            });
        });
        if let Some((a, u)) = switch_to {
            self.disconnect();
            self.addr = a;
            self.user = u;
            return;
        }
        if !self.connected { return; }

        // ---------------------------------------------------------------- bottom telemetry bar (34px)
        egui::TopBottomPanel::bottom("taskbar").frame(egui::Frame::new().inner_margin(egui::Margin { left: 8, right: 12, top: 4, bottom: 8 })).show_separator_line(false).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(248.0);
                panel_frame().corner_radius(CornerRadius::same(10)).inner_margin(egui::Margin::symmetric(10, 5)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let mut restore = None;
                        for w in &self.wins {
                            if w.docked && !w.min { continue; }
                            let act = self.active == Some(w.id) && !w.min;
                            let name = pages::win_name(&w.key, w.id);
                            let fill = if act { ORANGE_DK } else { card_bg() };
                            let r = egui::Frame::new().fill(fill).stroke(Stroke::new(1.0_f32, if act { ORANGE_DK } else { line() })).corner_radius(CornerRadius::same(6)).inner_margin(egui::Margin::symmetric(8, 3)).show(ui, |ui| {
                                ui.horizontal(|ui| { dot(ui, if act { Color32::WHITE } else if w.min { muted() } else { GOOD }); ui.label(RichText::new(name).font(bold(11.0)).color(if act { Color32::WHITE } else { ink() })); });
                            }).response.interact(egui::Sense::click());
                            if r.hovered() { ctx.set_cursor_icon(egui::CursorIcon::PointingHand); }
                            if r.clicked() { restore = Some(w.id); }
                        }
                        if let Some(id) = restore {
                            if let Some(w) = self.wins.iter_mut().find(|w| w.id == id) {
                                if self.active == Some(id) && !w.min { w.min = true; } else { w.min = false; self.focus = Some(id); self.active = Some(id); }
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let i = &bar_val["info"];
                            let mem = &i["memory"];
                            let (tot, av) = (mem["total"].as_f64().unwrap_or(1.0), mem["available"].as_f64().or(mem["free"].as_f64()).unwrap_or(0.0));
                            let stat_item = |ui: &mut egui::Ui, k: &str, v: String, col: Color32| {
                                ui.label(RichText::new(v).font(bold(11.5)).color(col));
                                ui.label(RichText::new(k).font(mono(11.0)).color(muted()));
                                ui.add_space(6.0);
                            };
                            if self.net_err { pill(ui, "RECONNECTING", WARN); ui.add_space(6.0); }
                            stat_item(ui, "UP", dur(i["uptime"].as_u64().unwrap_or(0)), ink());
                            if let Some(ct) = bar_val["health"]["conntrack"]["count"].as_u64() {
                                stat_item(ui, "CONN", ct.to_string(), ink());
                            }
                            if let Some(t) = bar_val["health"]["cpu"].as_f64() {
                                let tc = if t >= 85.0 { BAD } else if t >= 70.0 { WARN } else { GOOD };
                                stat_item(ui, "TEMP", format!("{t:.0}°C"), tc);
                            }
                            stat_item(ui, "MEM", format!("{:.0}%", (1.0 - av / tot) * 100.0), ink());
                            let cpu = (i["load"][0].as_f64().unwrap_or(0.0) / 65536.0 * 50.0).min(100.0);
                            stat_item(ui, "CPU", format!("{cpu:.0}%"), if cpu >= 80.0 { WARN } else { ink() });
                            if let Some(ms) = self.rtt_ms {
                                stat_item(ui, "PING", format!("{ms}ms"), if ms < 40 { GOOD } else if ms < 150 { WARN } else { BAD });
                            }
                        });
                    });
                });
            });
        });

        // ---------------------------------------------------------------- left sidebar (248px)
        egui::SidePanel::left("menu").exact_width(248.0).resizable(false).show_separator_line(false)
            .frame(egui::Frame::new().inner_margin(egui::Margin { left: 12, right: 4, top: 4, bottom: 8 }))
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
                    ui.vertical_centered(|ui| ui.label(RichText::new("Right-click any page to pin ★").font(mono(11.0)).color(muted())));
                });
            });
        pages::flyout(self, ctx);

        // ---------------------------------------------------------------- hybrid workspace: docked tabs + floating windows
        let area = egui::CentralPanel::default().frame(egui::Frame::new().inner_margin(egui::Margin { left: 6, right: 12, top: 4, bottom: 4 })).show(ctx, |ui| {
            let area = ui.max_rect();
            let docked_ids: Vec<(u64, String)> = self.wins.iter().filter(|w| w.docked && w.open).map(|w| (w.id, w.key.clone())).collect();
            let active_docked = self.active.filter(|id| docked_ids.iter().any(|(d, _)| d == id)).or_else(|| docked_ids.last().map(|(d, _)| *d));

            if !docked_ids.is_empty() {
                // Docked Tab Strip
                let mut pick_tab = None;
                let mut close_tab = None;
                let mut pop_out_id = None;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for (id, key) in &docked_ids {
                        let is_act = Some(*id) == active_docked;
                        let name = pages::win_name(key, *id);
                        let fill = if is_act { card_bg() } else { sub_bg() };
                        let stroke = if is_act { ORANGE_DK } else { line() };
                        let fr = egui::Frame::new().fill(fill).stroke(Stroke::new(1.0_f32, stroke)).corner_radius(CornerRadius::same(8))
                            .inner_margin(egui::Margin::symmetric(10, 5)).show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    dot(ui, if is_act { ORANGE_DK } else { GOOD });
                                    let lbl = ui.add(egui::Label::new(RichText::new(name).font(if is_act { bold(11.5) } else { mono(11.5) }).color(if is_act { ink() } else { sub_ink() })).sense(egui::Sense::click()));
                                    if lbl.hovered() { ctx.set_cursor_icon(egui::CursorIcon::PointingHand); }
                                    if lbl.clicked() { pick_tab = Some(*id); }
                                    if docked_ids.len() > 1 || key != "home" {
                                        let xr = ui.add(egui::Label::new(RichText::new("×").font(mono(12.5)).color(muted())).sense(egui::Sense::click()));
                                        if xr.hovered() { ctx.set_cursor_icon(egui::CursorIcon::PointingHand); }
                                        if xr.clicked() { close_tab = Some(*id); }
                                    }
                                });
                            });
                        if fr.response.interact(egui::Sense::click()).clicked() { pick_tab = Some(*id); }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(aid) = active_docked {
                            if white_btn(ui, "POP OUT ⧉", 26.0).clicked() { pop_out_id = Some(aid); }
                        }
                    });
                });
                if let Some(id) = pick_tab { self.active = Some(id); }
                if let Some(id) = close_tab {
                    self.wins.retain(|w| w.id != id);
                    if self.active == Some(id) { self.active = self.wins.last().map(|w| w.id); }
                }
                if let Some(id) = pop_out_id {
                    if let Some(w) = self.wins.iter_mut().find(|w| w.id == id) { w.docked = false; w.min = false; self.focus = Some(id); }
                }
                ui.add_space(4.0);

                // Docked Content Panel
                if let Some(aid) = active_docked {
                    if let Some(idx) = self.wins.iter().position(|w| w.id == aid && w.docked && w.open) {
                        let mut w = self.wins.remove(idx);
                        panel_frame().fill(win_bg()).corner_radius(CornerRadius::same(12)).inner_margin(egui::Margin::same(14)).show(ui, |ui| {
                            ui.set_min_size(ui.available_size());
                            egui::ScrollArea::vertical().id_salt(("ds", w.id)).auto_shrink([false, false]).show(ui, |ui| {
                                pages::page(self, ui, &mut w);
                            });
                        });
                        if w.open { self.wins.insert(idx.min(self.wins.len()), w); }
                    }
                }
            } else {
                // Fallback launcher when all docked tabs are closed
                panel_frame().fill(win_bg()).corner_radius(CornerRadius::same(12)).inner_margin(egui::Margin::same(24)).show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    ui.vertical_centered(|ui| {
                        ui.add_space(80.0);
                        logo(ui, 42.0);
                        ui.add_space(8.0);
                        ui.label(RichText::new("NO ACTIVE TAB").font(bold(15.0)).color(ink()));
                        ui.label(RichText::new("Pick any page from the sidebar or quick-launch below.").font(mono(12.5)).color(muted()));
                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            ui.add_space((ui.available_width() - 420.0).max(0.0) * 0.5);
                            for (t, k) in [("Overview", "home"), ("System Status", "status"), ("Wi-Fi", "wireless"), ("Clients", "clients")] {
                                if ghost_btn(ui, t).clicked() { self.to_open.push(k.into()); }
                            }
                        });
                    });
                });
            }
            area
        }).inner;

        // Floating WinBox Windows (`!w.docked && !w.min`)
        let press = ctx.input(|i| if i.pointer.any_pressed() { i.pointer.interact_pos() } else { None });
        let mut wins = std::mem::take(&mut self.wins);
        for w in wins.iter_mut() {
            if w.docked || w.min { continue; }
            let sz = pages::size(&w.key);
            let act = self.active == Some(w.id);
            let mut close = false;
            let mut minimize = false;
            let mut dock_back = false;
            let mut frame = window_frame();
            if act { frame = frame.stroke(Stroke::new(1.5_f32, ORANGE_DK)); }
            let r = egui::Window::new(pages::win_name(&w.key, w.id)).id(egui::Id::new(("win", w.id))).title_bar(false)
                .default_size(sz).min_width(sz[0] * 0.6).min_height(sz[1] * 0.45)
                .default_pos(area.min + vec2(16.0 + (w.id % 9) as f32 * 26.0, 42.0 + (w.id % 9) as f32 * 22.0))
                .constrain_to(area).resizable(true).frame(frame)
                .show(ctx, |ui| {
                    egui::Frame::new().inner_margin(egui::Margin { left: 14, right: 10, top: 8, bottom: 8 }).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            dot(ui, if act { ORANGE_DK } else { GOOD });
                            ui.label(RichText::new(format!("[{:02}] {}", w.id, pages::win_name(&w.key, w.id))).font(bold(12.5)).color(ink()).extra_letter_spacing(0.4));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if small_box(ui, "×").clicked() { close = true; }
                                if small_box(ui, "–").clicked() { minimize = true; }
                                if w.key != "terminal" && small_box(ui, "▣").clicked() { dock_back = true; }
                            });
                        });
                    });
                    let lr = ui.max_rect();
                    ui.painter().hline(lr.x_range(), ui.cursor().top(), Stroke::new(1.0_f32, line()));
                    egui::Frame::new().inner_margin(egui::Margin::same(14)).show(ui, |ui| {
                        if w.key == "terminal" { pages::page(self, ui, w); }
                        else { egui::ScrollArea::vertical().id_salt(("ws", w.id)).auto_shrink([false, false]).show(ui, |ui| pages::page(self, ui, w)); }
                    });
                });
            if let Some(r) = &r {
                if self.focus == Some(w.id) { ctx.move_to_top(r.response.layer_id); self.focus = None; }
                if let Some(p) = press { if r.response.rect.contains(p) && ctx.layer_id_at(p) == Some(r.response.layer_id) { self.active = Some(w.id); } }
            }
            if close { w.open = false; }
            if minimize { w.min = true; }
            if dock_back { w.docked = true; w.min = false; self.active = Some(w.id); }
        }
        wins.retain(|w| w.open);
        wins.append(&mut self.wins);
        self.wins = wins;
        for k in std::mem::take(&mut self.to_open) { self.open(&k); }
        ctx.request_repaint_after(Duration::from_millis(1000));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) { let _ = self.tx.send(Msg::Quit); }
    fn clear_color(&self, _v: &egui::Visuals) -> [f32; 4] {
        let c = desk();
        [c.r() as f32 / 255.0, c.g() as f32 / 255.0, c.b() as f32 / 255.0, 1.0]
    }
}

/// a small square button of a window head ("▣", "–", "×")
fn small_box(ui: &mut egui::Ui, t: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(24.0, 22.0), egui::Sense::click());
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(5), if resp.hovered() { sel_bg() } else { card_bg() });
    p.rect_stroke(r, CornerRadius::same(5), Stroke::new(1.0_f32, input_border()), egui::StrokeKind::Inside);
    p.text(r.center(), egui::Align2::CENTER_CENTER, t, mono(13.0), sub_ink());
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp
}
/// the app window's own buttons: minimize, maximize (main window only), close
fn window_buttons(ui: &mut egui::Ui, max: bool) {
    let b = |ui: &mut egui::Ui, t: &str| {
        let (r, resp) = ui.allocate_exact_size(vec2(30.0, 26.0), egui::Sense::click());
        if resp.hovered() {
            let hv = if t == "×" { rgba(232, 56, 32, 42) } else { sel_bg() };
            ui.painter().rect_filled(r, CornerRadius::same(5), hv);
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, t, mono(14.0), sub_ink());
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
    /// Compact standalone Login window (fills 100% of the OS window, no outer backdrop)
    fn connect_ui(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().frame(egui::Frame::new().fill(card_bg()).stroke(Stroke::new(1.0_f32, line())).inner_margin(egui::Margin::ZERO)).show(ctx, |ui| {
            let full = ui.max_rect();
            // Drag area first (before buttons) covering the header bar
            drag_area(ui, egui::Rect::from_min_max(full.min, pos2(full.max.x, full.min.y + 42.0)));

            // Single header bar: ● CONNECT // KULLABOX   [DARK/LIGHT] | – ×
            egui::Frame::new().fill(surface()).inner_margin(egui::Margin { left: 16, right: 10, top: 10, bottom: 10 }).show(ui, |ui| {
                ui.horizontal(|ui| {
                    dot(ui, ORANGE_DK);
                    ui.label(RichText::new("CONNECT // KULLABOX").font(bold(11.5)).color(sub_ink()).extra_letter_spacing(1.1));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        window_buttons(ui, false);
                        ui.add_space(4.0);
                        let (tr_r, tr_resp) = ui.allocate_exact_size(vec2(52.0, 22.0), egui::Sense::click());
                        ui.painter().rect_filled(tr_r, CornerRadius::same(5), if tr_resp.hovered() { sel_bg() } else { card_bg() });
                        ui.painter().rect_stroke(tr_r, CornerRadius::same(5), Stroke::new(1.0_f32, input_border()), egui::StrokeKind::Inside);
                        ui.painter().text(tr_r.center(), egui::Align2::CENTER_CENTER, if self.dark { "LIGHT" } else { "DARK" }, bold(10.0), sub_ink());
                        if tr_resp.hovered() { ctx.set_cursor_icon(egui::CursorIcon::PointingHand); }
                        if tr_resp.clicked() { self.dark = !self.dark; set_dark(ctx, self.dark); }
                    });
                });
            });
            let y = ui.cursor().top();
            ui.painter().hline(full.x_range(), y, Stroke::new(1.0_f32, line()));

            // Body
            egui::Frame::new().inner_margin(egui::Margin::symmetric(24, 20)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 6.0;

                // Brand row
                ui.horizontal(|ui| {
                    logo(ui, 38.0);
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.horizontal(|ui| { ui.label(RichText::new("KULLABOX").font(bold(17.0)).color(ink())); vtag(ui, &format!("v{VERSION}")); });
                        ui.label(RichText::new("Router Desktop Console").font(mono(12.0)).color(muted()));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                        let (c, t) = if self.connecting { (WARN, "CONNECTING") } else if self.err.is_empty() { (GOOD, "READY") } else { (BAD, "ERROR") };
                        egui::Frame::new().fill(surface()).stroke(Stroke::new(1.0_f32, line())).corner_radius(CornerRadius::same(6)).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
                            ui.horizontal(|ui| { ui.label(RichText::new(t).font(bold(10.5)).color(sub_ink())); dot(ui, c); });
                        });
                    });
                });
                ui.add_space(10.0);

                let mut enter = false;
                let mut field = |ui: &mut egui::Ui, v: &mut String, w: f32, pass: bool| {
                    let r = egui::Frame::new().fill(surface()).stroke(Stroke::new(1.0_f32, input_border())).corner_radius(CornerRadius::same(8)).inner_margin(egui::Margin::symmetric(12, 8))
                        .show(ui, |ui| ui.add(egui::TextEdit::singleline(v).password(pass).frame(false).font(bold(13.5)).desired_width(w))).inner;
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { enter = true; }
                    r
                };
                ui.label(caps("Connect to"));
                field(ui, &mut self.addr, ui.available_width() - 26.0, false);
                ui.add_space(4.0);

                ui.columns(2, |c| {
                    c[0].label(caps("User"));
                    let w0 = c[0].available_width() - 26.0;
                    let r0 = egui::Frame::new().fill(surface()).stroke(Stroke::new(1.0_f32, input_border())).corner_radius(CornerRadius::same(8)).inner_margin(egui::Margin::symmetric(12, 8))
                        .show(&mut c[0], |ui| ui.add(egui::TextEdit::singleline(&mut self.user).frame(false).font(bold(13.5)).desired_width(w0))).inner;
                    if r0.lost_focus() && c[0].input(|i| i.key_pressed(egui::Key::Enter)) { enter = true; }

                    c[1].label(caps("Password"));
                    let show = self.show_pw;
                    let r1 = egui::Frame::new().fill(surface()).stroke(Stroke::new(1.0_f32, input_border())).corner_radius(CornerRadius::same(8)).inner_margin(egui::Margin::symmetric(12, 8)).show(&mut c[1], |ui| {
                        ui.horizontal(|ui| {
                            let r = ui.add(egui::TextEdit::singleline(&mut self.pass).password(!show).frame(false).font(bold(13.5)).desired_width(ui.available_width() - 44.0));
                            let tog = ui.add(egui::Label::new(RichText::new(if show { "HIDE" } else { "SHOW" }).font(bold(10.5)).color(muted())).sense(egui::Sense::click()));
                            if tog.hovered() { ctx.set_cursor_icon(egui::CursorIcon::PointingHand); }
                            if tog.clicked() { self.show_pw = !self.show_pw; }
                            r
                        }).inner
                    }).inner;
                    if r1.lost_focus() && c[1].input(|i| i.key_pressed(egui::Key::Enter)) { enter = true; }
                });
                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    let bw = ui.available_width() - 88.0;
                    if self.connecting { ui.add_sized([bw, 40.0], egui::Spinner::new()); }
                    else if button_wide(ui, "LOG IN →", bw).clicked() || enter { self.go(); }
                    if white_btn(ui, "+ Save", 40.0).clicked() { self.save_recent(None); self.login_sized = false; }
                });
                if self.err.starts_with("CERT:") && ghost_btn(ui, "Forget certificate").clicked() {
                    api::forget(self.addr.trim().trim_start_matches("https://").trim_end_matches('/'));
                    self.err.clear();
                }
                if !self.err.is_empty() { ui.colored_label(BAD, self.err.trim_start_matches("CERT: ")); }

                if !self.recent.is_empty() {
                    ui.add_space(8.0);
                    let dy = ui.cursor().top();
                    ui.painter().hline(ui.max_rect().x_range(), dy, Stroke::new(1.0_f32, line()));
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.label(caps("Saved routers"));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(caps(&format!("{} profiles", self.recent.len()))));
                    });
                    ui.add_space(2.0);
                    let mut pick = None;
                    let mut forget = None;
                    egui::ScrollArea::vertical().id_salt("login_recent").max_height(176.0).show(ui, |ui| {
                        for (i, l) in self.recent.iter().enumerate() {
                            let l = l.replace('|', " ");
                            let p: Vec<&str> = l.splitn(3, ' ').collect();
                            let (a, u, t) = (p.first().copied().unwrap_or(""), p.get(1).copied().unwrap_or(""), p.get(2).copied().unwrap_or(""));
                            let sel = a == self.addr.trim() && u == self.user.trim();
                            let fr = egui::Frame::new().fill(if sel { hover_tint() } else { surface() })
                                .stroke(Stroke::new(1.0_f32, if sel { ORANGE_DK } else { line() })).corner_radius(CornerRadius::same(8)).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        dot(ui, if sel { ORANGE_DK } else { muted() });
                                        ui.label(RichText::new(a).font(bold(13.0)).color(ink()));
                                        ui.label(RichText::new("·").color(muted()));
                                        ui.label(RichText::new(u).font(mono(12.5)).color(if sel { ORANGE_DK } else { sub_ink() }));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            let del_r = ui.add(egui::Label::new(RichText::new("×").font(mono(13.0)).color(muted())).sense(egui::Sense::click()));
                                            if del_r.hovered() { ctx.set_cursor_icon(egui::CursorIcon::PointingHand); }
                                            if del_r.clicked() { forget = Some(i); }
                                            tag(ui, &pages::profile_tag(a, u, t));
                                        });
                                    });
                                }).response.interact(egui::Sense::click());
                            if fr.hovered() { ctx.set_cursor_icon(egui::CursorIcon::PointingHand); }
                            if fr.clicked() { pick = Some((a.to_string(), u.to_string())); }
                            fr.context_menu(|ui| { if ui.button("Remove this profile").clicked() { forget = Some(i); ui.close_menu(); } });
                        }
                    });
                    if let Some((a, u)) = pick { self.addr = a; self.user = u; }
                    if let Some(i) = forget { self.recent.remove(i); let _ = std::fs::write(recent_file(), self.recent.join("\n")); self.login_sized = false; }
                }
            });
        });
    }

    /// tests: KULLABOX_AUTO="login" or "login|dark" captures the Login window;
    /// KULLABOX_AUTO="address|user|password|page,page" connects and opens those pages;
    /// KULLABOX_SHOT=file.png saves a picture of KullaBox's own window and closes it
    fn test_hooks(&mut self, ctx: &egui::Context) {
        static FRAMES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let auto = std::env::var("KULLABOX_AUTO").ok();
        let shot = std::env::var("KULLABOX_SHOT").ok();
        if auto.is_none() && shot.is_none() { return; }
        let n = FRAMES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        ctx.request_repaint_after(Duration::from_millis(100));
        let mut shot_at = 90u32;
        if let Some(a) = auto {
            let p: Vec<&str> = a.split('|').collect();
            if p.first().copied() == Some("login") {
                shot_at = 35;
                if n == 2 && p.get(1).copied() == Some("dark") { self.dark = true; set_dark(ctx, true); }
            } else {
                if n == 2 && p.len() >= 3 { self.addr = p[0].into(); self.user = p[1].into(); self.pass = p[2].into(); self.go(); }
                if self.connected && n == 30 && p.len() == 4 {
                    for k in p[3].split(',') {
                        if k == "theme:dark" { self.dark = true; set_dark(ctx, true); }
                        else if k == "theme:light" { self.dark = false; set_dark(ctx, false); }
                        else if let Some(g) = k.strip_prefix("fly:") { self.flyout = Some((g.to_string(), egui::Rect::from_min_size(pos2(26.0, 410.0), vec2(210.0, 28.0)))); }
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
        }
        if let Some(f) = shot {
            if n == shot_at { ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default())); }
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
    let vp = egui::ViewportBuilder::default().with_inner_size([456.0, 560.0]).with_min_inner_size([420.0, 460.0]).with_resizable(false).with_title("KullaBox").with_decorations(false);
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

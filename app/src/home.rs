//! Overview, the first window after login (design "Studio + Topology"): a greeting, three glass cards (Internet,
//! Wi-Fi, Protection), quick actions, and the network as a live map: Internet -> KullaOS -> every device, cables as
//! solid lines, Wi-Fi as dashed ones colored by signal, with light moving along them. Click a device for its page.
use crate::pages::mode_name;
use crate::ui::*;
use crate::{App, Win};
use eframe::egui::{self, pos2, vec2, Color32, RichText, Stroke};
use serde_json::{json, Map, Value};
use std::time::Duration;

fn stat(ui: &mut egui::Ui, icon: &str, title: &str, big: &str, small: &str, col: Color32) {
    let r = card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height(104.0);
        ui.horizontal(|ui| {
            let (rc, _) = ui.allocate_exact_size(vec2(38.0, 38.0), egui::Sense::hover());
            ui.painter().rect_filled(rc, 12, rgba(col.r(), col.g(), col.b(), 40));
            ui.painter().text(rc.center(), egui::Align2::CENTER_CENTER, icon, egui::FontId::proportional(19.0), col);
            ui.label(RichText::new(title).color(MUTED));
        });
        ui.label(RichText::new(big).size(22.0).strong());
        ui.label(RichText::new(small).color(MUTED));
    });
    gloss(ui, r.response.rect, 18.0);
}

pub fn home(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    app.want("home", Duration::from_secs(2), |c| {
        let dev = c.call("network.device", "status", json!({})).unwrap_or(Value::Null);
        let ifs = c.call("network.interface", "dump", json!({})).unwrap_or(Value::Null);
        let wl = c.call("uci", "get", json!({ "config": "wireless" })).map(|v| v["values"].clone()).unwrap_or(Value::Null);
        let fw = c.call("uci", "get", json!({ "config": "firewall" })).map(|v| v["values"].clone()).unwrap_or(Value::Null);
        let mut cl = Map::new();
        for d in c.list("hostapd.*").unwrap_or_default() {
            if let Some(o) = c.call(&d, "get_clients", json!({})).ok().and_then(|v| v["clients"].as_object().cloned()) {
                for (m, x) in o { let mut x = x; x["band"] = json!(if d.contains("phy0") { "2.4G" } else { "5G" }); cl.insert(m.to_lowercase(), x); }
            }
        }
        let hosts = c.call("kullabox", "hosts", json!({})).map(|v| v["hosts"].clone()).unwrap_or(Value::Null);
        Ok(json!({ "dev": dev, "if": ifs["interface"], "wl": wl, "fw": fw, "cl": cl, "hosts": hosts }))
    });
    let Some(r) = app.get("home").cloned() else { ui.spinner(); return };
    let v = match r { Ok(v) => v, Err(e) => { err(ui, &e); return } };

    // the uplink: WAN in router mode, else the LAN's way to the main router
    let rt = app.mode == "router" || app.mode == "wisp";
    let up_if = if app.mode == "wisp" { "wwan" } else if rt { "wan" } else { "lan" };
    let ifc = v["if"].as_array().and_then(|a| a.iter().find(|i| s(&i["interface"]) == up_if).cloned()).unwrap_or(Value::Null);
    let online = ifc["up"].as_bool().unwrap_or(false) && ifc["route"].as_array().map(|a| !a.is_empty()).unwrap_or(rt);
    // live speed from the uplink port's byte counters
    let port = if rt { "wan" } else { "br-lan" };
    let st = &v["dev"][port]["statistics"];
    let (rx, tx) = (st["rx_bytes"].as_f64().unwrap_or(0.0), st["tx_bytes"].as_f64().unwrap_or(0.0));
    let now = ui.input(|i| i.time);
    let (prx, ptx, pt) = (w.f.get("rx").and_then(|x| x.parse::<f64>().ok()), w.f.get("tx").and_then(|x| x.parse::<f64>().ok()), w.f.get("t").and_then(|x| x.parse::<f64>().ok()));
    if w.f.get("seen").map(|x| x != &format!("{rx}")).unwrap_or(true) {
        if let (Some(a), Some(b), Some(t0)) = (prx, ptx, pt) {
            let dt = (now - t0).max(0.5);
            w.f.insert("down".into(), format!("{:.1}", ((rx - a).max(0.0) * 8.0 / dt / 1e6)));
            w.f.insert("upr".into(), format!("{:.1}", ((tx - b).max(0.0) * 8.0 / dt / 1e6)));
        }
        w.f.insert("rx".into(), rx.to_string()); w.f.insert("tx".into(), tx.to_string()); w.f.insert("t".into(), now.to_string()); w.f.insert("seen".into(), format!("{rx}"));
    }
    let (down, upr) = (w.f.get("down").cloned().unwrap_or("–".into()), w.f.get("upr").cloned().unwrap_or("–".into()));
    let ssid = s(&v["wl"]["default_radio0"]["ssid"]);
    let ncl = v["cl"].as_object().map(|o| o.len()).unwrap_or(0);
    let spi = v["fw"].as_object().map(|o| o.values().any(|z| s(&z[".type"]) == "zone" && s(&z["name"]) == "wan" && s(&z["input"]) != "ACCEPT")).unwrap_or(true);

    // ------------------------------------------------------------------- greeting
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(format!("Hello, {}", app.user)).size(26.0).strong());
            ui.label(RichText::new(format!("{} · {} · KullaOS", app.identity, mode_name(&app.mode))).color(MUTED));
        });
    });
    ui.add_space(10.0);
    ui.columns(3, |c| {
        stat(&mut c[0], "🌐", if rt { "Internet" } else { "Main router" }, if online { "Online" } else { "Offline" }, &format!("Down {down} · Up {upr} Mb/s"), if online { GOOD } else { BAD });
        stat(&mut c[1], "📶", "Wi-Fi", if ssid.is_empty() { "–" } else { &ssid }, &format!("{ncl} devices connected"), ORANGE_DK);
        stat(&mut c[2], "🛡", "Protection", if spi { "Protected" } else { "Open" }, if spi { "Firewall on" } else { "Firewall off" }, if spi { GOOD } else { WARN });
    });
    ui.add_space(8.0);
    // ------------------------------------------------------------------- quick actions
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Quick actions").color(MUTED));
        for (t, k) in [("Wi-Fi", "wireless"), ("Guest Wi-Fi", "guest"), ("Devices", "clients"), ("Update", "firmware"), ("New Terminal", "terminal"), ("Reboot", "reboot")] {
            if ghost_btn(ui, t).clicked() { app.to_open.push(k.into()); }
        }
    });
    ui.add_space(10.0);
    // ------------------------------------------------------------------- the map
    let fr = card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new("Your network").size(16.0).strong());
            ui.label(RichText::new("live").size(12.0).color(GOOD));
        });
        topology(app, ui, &v, rt, online);
    });
    gloss(ui, fr.response.rect, 18.0);
}

fn dashed(p: &egui::Painter, a: egui::Pos2, b: egui::Pos2, st: Stroke) {
    let d = b - a;
    let len = d.length();
    let n = (len / 9.0) as i32;
    for i in 0..n { let t0 = i as f32 / n as f32; let t1 = (i as f32 + 0.55) / n as f32; p.line_segment([a + d * t0, a + d * t1], st); }
}

fn topology(app: &mut App, ui: &mut egui::Ui, v: &Value, rt: bool, online: bool) {
    // the devices: Wi-Fi clients (with their signal) and the others the router knows
    let hosts = v["hosts"].as_object().cloned().unwrap_or_default();
    let cl = v["cl"].as_object().cloned().unwrap_or_default();
    let mut devs: Vec<(String, String, Option<i64>, String)> = vec![]; // mac, name, signal, band
    for (m, x) in &cl { devs.push((m.clone(), s(&hosts.get(m).cloned().unwrap_or(Value::Null)["name"]), x["signal"].as_i64(), s(&x["band"]))); }
    for (m, h) in &hosts { if !cl.contains_key(m) && !s(&h["ip"]).is_empty() { devs.push((m.clone(), s(&h["name"]), None, "LAN".into())); } }
    devs.sort_by(|a, b| a.2.is_none().cmp(&b.2.is_none()).then(a.1.cmp(&b.1)));
    devs.truncate(14);

    let h = (devs.len().max(4) as f32 * 46.0 + 40.0).clamp(300.0, 700.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), egui::Sense::hover());
    let p = ui.painter_at(rect);
    let t = ui.input(|i| i.time) as f32;
    let cy = rect.center().y;
    let inet = pos2(rect.left() + 70.0, cy);
    let core = pos2(rect.left() + rect.width() * 0.36, cy);
    let lx = rect.left() + rect.width() * 0.70;

    // uplink line with moving light
    let st = Stroke::new(2.5, if online { ORANGE_DK } else { BAD });
    p.line_segment([inet + vec2(26.0, 0.0), core - vec2(56.0, 0.0)], st);
    if online { let f = (t * 0.6).fract(); let a = inet + vec2(26.0, 0.0); let b = core - vec2(56.0, 0.0); p.circle_filled(a + (b - a) * f, 4.0, rgba(255, 255, 255, 230)); }
    // Internet / main router node
    p.circle_filled(inet, 26.0, glass(220));
    p.circle_stroke(inet, 26.0, Stroke::new(2.0, if online { ORANGE_DK } else { BAD }));
    p.text(inet, egui::Align2::CENTER_CENTER, if rt { "🌐" } else { "🖧" }, egui::FontId::proportional(22.0), ORANGE_DK);
    p.text(inet + vec2(0.0, 40.0), egui::Align2::CENTER_CENTER, if rt { "Internet" } else { "Main router" }, egui::FontId::proportional(13.0), INK);

    // devices
    let n = devs.len().max(1) as f32;
    let mut clicked = None;
    for (i, (m, name, sig, band)) in devs.iter().enumerate() {
        let y = if devs.len() == 1 { cy } else { rect.top() + 34.0 + (rect.height() - 68.0) * i as f32 / (n - 1.0) };
        let pos = pos2(lx, y);
        let col = match sig { Some(x) if *x > -65 => GOOD, Some(x) if *x > -75 => WARN, Some(_) => BAD, None => ORANGE_DK };
        let a = core + vec2(56.0, 0.0);
        let b = pos - vec2(20.0, 0.0);
        if sig.is_some() { dashed(&p, a, b, Stroke::new(1.8, col)); } else { p.line_segment([a, b], Stroke::new(2.0, col)); }
        let f = (t * 0.45 + i as f32 * 0.17).fract();
        p.circle_filled(a + (b - a) * f, 3.0, rgba(col.r(), col.g(), col.b(), 200));
        let id = ui.id().with(("dev", m));
        let hit = ui.interact(egui::Rect::from_center_size(pos + vec2(80.0, 0.0), vec2(200.0, 40.0)), id, egui::Sense::click());
        let hov = hit.hovered();
        p.circle_filled(pos, if hov { 20.0 } else { 18.0 }, glass(if hov { 250 } else { 225 }));
        p.circle_stroke(pos, if hov { 20.0 } else { 18.0 }, Stroke::new(1.6, col));
        p.text(pos, egui::Align2::CENTER_CENTER, if sig.is_some() { "📱" } else { "💻" }, egui::FontId::proportional(15.0), INK);
        let label = if name.is_empty() { m.clone() } else { name.clone() };
        p.text(pos + vec2(28.0, -7.0), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(13.5), INK);
        p.text(pos + vec2(28.0, 9.0), egui::Align2::LEFT_CENTER, match sig { Some(x) => format!("{band} · {x} dBm"), None => "cable / LAN".into() }, egui::FontId::proportional(11.5), MUTED);
        if hit.clicked() { clicked = Some(sig.is_some()); }
        if hov { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    }
    if devs.is_empty() { p.text(pos2(lx + 60.0, cy), egui::Align2::CENTER_CENTER, "No devices yet", egui::FontId::proportional(13.0), MUTED); }

    // the router itself, in the middle: a glass tile with the logo, glowing
    let core_r = egui::Rect::from_center_size(core, vec2(112.0, 72.0));
    for k in 0..8 { let g = 8.0 - k as f32; p.rect_filled(core_r.expand(g * 2.5), 24, rgba(255, 140, 60, 6)); }
    p.rect_filled(core_r, 22, ORANGE_DK);
    p.rect_filled(egui::Rect::from_min_max(core_r.min + vec2(3.0, 2.0), pos2(core_r.max.x - 3.0, core_r.center().y)), egui::CornerRadius { nw: 20, ne: 20, sw: 6, se: 6 }, rgba(255, 255, 255, 50));
    p.text(core - vec2(0.0, 8.0), egui::Align2::CENTER_CENTER, "KullaOS", egui::FontId::proportional(17.0), Color32::WHITE);
    p.text(core + vec2(0.0, 14.0), egui::Align2::CENTER_CENTER, &app.identity, egui::FontId::proportional(11.5), rgba(255, 255, 255, 220));
    let ch = ui.interact(core_r, ui.id().with("core"), egui::Sense::click());
    if ch.clicked() { app.to_open.push("status".into()); }
    if ch.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if let Some(wifi) = clicked { app.to_open.push(if wifi { "clients" } else { "devices" }.into()); }
    ui.ctx().request_repaint_after(Duration::from_millis(40));
}

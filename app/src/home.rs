//! Overview: console header bar, three status cards, quick actions, live traffic sparkline, and theme-aware
//! network topology map with custom nicknames and OUI vendor metadata.
use crate::oui;
use crate::pages::{mode_name, mode_short};
use crate::ui::*;
use crate::{App, Win};
use eframe::egui::{self, pos2, vec2, Color32, CornerRadius, Rect, RichText, Stroke};
use serde_json::{json, Map, Value};
use std::time::{Duration, Instant};

fn stat(ui: &mut egui::Ui, title: &str, badge: &str, big: &str, small: &str, col: Color32) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height(96.0);
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(3.0, 12.0), egui::Sense::hover());
            ui.painter().rect_filled(r, CornerRadius::same(1), col);
            ui.label(caps(title));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                pill(ui, badge, col);
            });
        });
        let y = ui.cursor().top() + 3.0_f32;
        ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(1.0_f32, line_soft()));
        ui.add_space(10.0);
        ui.label(RichText::new(big).font(bold(20.0)).color(ink()));
        ui.add_space(2.0);
        ui.label(RichText::new(small).font(mono(11.5)).color(muted()));
    });
}

pub fn home(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    app.want("home", Duration::from_secs(2), |c| {
        let dev = c.call("network.device", "status", json!({})).unwrap_or(Value::Null);
        let ifs = c.call("network.interface", "dump", json!({})).unwrap_or(Value::Null);
        let wl = c.call("uci", "get", json!({ "config": "wireless" })).map(|v| v["values"].clone()).unwrap_or(Value::Null);
        let fw = c.call("uci", "get", json!({ "config": "firewall" })).map(|v| v["values"].clone()).unwrap_or(Value::Null);
        let kb = c.call("uci", "get", json!({ "config": "kullabox" })).map(|v| v["values"].clone()).unwrap_or(Value::Null);
        let mut cl = Map::new();
        for d in c.list("hostapd.*").unwrap_or_default() {
            if let Some(o) = c.call(&d, "get_clients", json!({})).ok().and_then(|v| v["clients"].as_object().cloned()) {
                for (m, x) in o {
                    let mut x = x;
                    x["band"] = json!(if d.contains("phy0") { "2.4G" } else { "5G" });
                    cl.insert(m.to_lowercase(), x);
                }
            }
        }
        let hosts = c.call("kullabox", "hosts", json!({})).map(|v| v["hosts"].clone()).unwrap_or(Value::Null);
        Ok(json!({ "dev": dev, "if": ifs["interface"], "wl": wl, "fw": fw, "kb": kb, "cl": cl, "hosts": hosts }))
    });
    let Some(r) = app.get("home").cloned() else { ui.spinner(); return };
    let v = match r { Ok(v) => v, Err(e) => { err(ui, &e); return } };

    // the uplink: WAN in router mode, else the LAN's way to the main router
    let rt = app.mode == "router" || app.mode == "wisp";
    let up_if = if app.mode == "wisp" { "wwan" } else if rt { "wan" } else { "lan" };
    let ifc = v["if"].as_array().and_then(|a| a.iter().find(|i| s(&i["interface"]) == up_if).cloned()).unwrap_or(Value::Null);
    let online = ifc["up"].as_bool().unwrap_or(false) && ifc["route"].as_array().map(|a| !a.is_empty()).unwrap_or(rt);
    let up_ip = ifc["ipv4-address"].as_array().and_then(|a| a.first()).map(|x| s(&x["address"])).unwrap_or_default();

    // live speed from the uplink port's byte counters + sparkline ring buffer
    let port = if rt { "wan" } else { "br-lan" };
    let st = &v["dev"][port]["statistics"];
    let (rx, tx) = (st["rx_bytes"].as_f64().unwrap_or(0.0), st["tx_bytes"].as_f64().unwrap_or(0.0));
    let sample_key = format!("{rx:.0}:{tx:.0}");
    if w.f.get("seen").map(|x| x != &sample_key).unwrap_or(true) {
        let now_inst = Instant::now();
        if let Some((prx, ptx, t0)) = app.last_traffic {
            let dt = now_inst.duration_since(t0).as_secs_f64().max(0.5);
            let dn = ((rx - prx).max(0.0) * 8.0 / dt / 1e6) as f32;
            let up = ((tx - ptx).max(0.0) * 8.0 / dt / 1e6) as f32;
            w.f.insert("down".into(), format!("{dn:.2}"));
            w.f.insert("upr".into(), format!("{up:.2}"));
            app.traffic_hist.push((dn, up));
            if app.traffic_hist.len() > 40 {
                let extra = app.traffic_hist.len() - 40;
                app.traffic_hist.drain(..extra);
            }
        }
        app.last_traffic = Some((rx, tx, now_inst));
        w.f.insert("seen".into(), sample_key);
    }
    let (down, upr) = (w.f.get("down").cloned().unwrap_or("–".into()), w.f.get("upr").cloned().unwrap_or("–".into()));

    let r0 = &v["wl"]["default_radio0"];
    let r1 = &v["wl"]["default_radio1"];
    let r0_on = !r0.is_null() && s(&r0["disabled"]) != "1";
    let r1_on = !r1.is_null() && s(&r1["disabled"]) != "1";
    let wifi_on = r0_on || r1_on;
    let ssid = if r0_on && !s(&r0["ssid"]).is_empty() {
        s(&r0["ssid"])
    } else if r1_on && !s(&r1["ssid"]).is_empty() {
        s(&r1["ssid"])
    } else if !s(&r0["ssid"]).is_empty() {
        s(&r0["ssid"])
    } else {
        s(&r1["ssid"])
    };
    let ncl = v["cl"].as_object().map(|o| o.len()).unwrap_or(0);
    let spi = v["fw"].as_object().map(|o| o.values().any(|z| s(&z[".type"]) == "zone" && s(&z["name"]) == "wan" && s(&z["input"]) != "ACCEPT")).unwrap_or(true);

    let id = if app.identity.is_empty() { "KULLAOS".to_string() } else { app.identity.to_uppercase() };
    let host = app.addr.trim().trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/');

    // ------------------------------------------------------------------- console header bar
    ui.horizontal(|ui| {
        logo(ui, 30.0);
        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{id} // OVERVIEW")).font(bold(16.0)).color(ink()));
                ui.add_space(4.0);
                pill(ui, mode_name(&app.mode), ORANGE_DK);
            });
            ui.label(RichText::new(format!("{}@{host} · KullaOS", app.user)).font(mono(11.5)).color(muted()));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            egui::Frame::new().fill(card_bg()).stroke(Stroke::new(1.0_f32, line())).corner_radius(CornerRadius::same(6))
                .inner_margin(egui::Margin::symmetric(10, 5)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(if online { "ONLINE" } else { "OFFLINE" }).font(bold(11.0)).color(ink()));
                        dot(ui, if online { GOOD } else { BAD });
                    });
                });
        });
    });
    ui.add_space(10.0);

    // ------------------------------------------------------------------- three console stat cards
    let net_big = if online { if up_ip.is_empty() { "Connected" } else { up_ip.as_str() } } else { "Offline" };
    ui.columns(3, |c| {
        stat(
            &mut c[0],
            if rt { "Internet" } else { "Main router" },
            if online { "ONLINE" } else { "OFFLINE" },
            net_big,
            &format!("DOWN {down} · UP {upr} MB/S"),
            if online { GOOD } else { BAD },
        );
        stat(
            &mut c[1],
            "Wi-Fi",
            if wifi_on { "ACTIVE" } else { "OFF" },
            if ssid.is_empty() { "–" } else { &ssid },
            &format!("{ncl} CONNECTED"),
            if wifi_on { ORANGE_DK } else { muted() },
        );
        stat(
            &mut c[2],
            "Protection",
            if spi { "ACTIVE" } else { "OPEN" },
            if spi { "Protected" } else { "Open" },
            if spi { "SPI FIREWALL ON" } else { "SPI FIREWALL OFF" },
            if spi { GOOD } else { WARN },
        );
    });
    ui.add_space(8.0);

    // ------------------------------------------------------------------- quick actions strip
    card_frame().inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(3.0, 12.0), egui::Sense::hover());
            ui.painter().rect_filled(r, CornerRadius::same(1), ORANGE_DK);
            ui.label(caps("QUICK ACTIONS"));
            ui.add_space(6.0);
            for (t, k) in [("Wi-Fi", "wireless"), ("Guest Wi-Fi", "guest"), ("Wi-Fi Clients", "clients"), ("Devices", "devices"), ("Firmware", "firmware"), ("Reboot", "reboot")] {
                if white_btn(ui, t, 28.0).clicked() { app.to_open.push(k.into()); }
            }
            if ghost_btn(ui, ">_ Terminal").clicked() { app.to_open.push("terminal".into()); }
        });
    });
    ui.add_space(8.0);

    // ------------------------------------------------------------------- live traffic sparkline
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(3.0, 12.0), egui::Sense::hover());
            ui.painter().rect_filled(r, CornerRadius::same(1), BLUE);
            ui.label(caps(&format!("LIVE TRAFFIC ({port})")));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(format!("↑ {upr} Mbps")).font(bold(11.5)).color(ORANGE_DK));
                ui.add_space(8.0);
                ui.label(RichText::new(format!("↓ {down} Mbps")).font(bold(11.5)).color(BLUE));
            });
        });
        let y = ui.cursor().top() + 3.0_f32;
        ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(1.0_f32, line_soft()));
        ui.add_space(8.0);
        let dn_vals: Vec<f32> = app.traffic_hist.iter().map(|x| x.0).collect();
        let up_vals: Vec<f32> = app.traffic_hist.iter().map(|x| x.1).collect();
        sparkline(ui, 82.0, &[("DOWN", BLUE, &dn_vals), ("UP", ORANGE_DK, &up_vals)], "Mbps");
    });
    ui.add_space(8.0);

    // ------------------------------------------------------------------- network topology map
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(3.0, 12.0), egui::Sense::hover());
            ui.painter().rect_filled(r, CornerRadius::same(1), ORANGE_DK);
            ui.label(caps("NETWORK TOPOLOGY"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                pill(ui, "LIVE", GOOD);
                dot(ui, GOOD);
                tag(ui, "DASHED · WI-FI");
                tag(ui, "SOLID · LAN");
            });
        });
        let y = ui.cursor().top() + 3.0_f32;
        ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(1.0_f32, line_soft()));
        ui.add_space(8.0);
        topology(app, ui, &v, rt, online, &up_ip, &id);
    });
}

fn dashed(p: &egui::Painter, a: egui::Pos2, b: egui::Pos2, st: Stroke) {
    let d = b - a;
    let len = d.length();
    let n = (len / 9.0_f32).max(1.0_f32) as i32;
    for i in 0..n {
        let t0 = i as f32 / n as f32;
        let t1 = (i as f32 + 0.55) / n as f32;
        p.line_segment([a + d * t0, a + d * t1], st);
    }
}

fn topology(app: &mut App, ui: &mut egui::Ui, v: &Value, rt: bool, online: bool, up_ip: &str, id: &str) {
    let hosts = v["hosts"].as_object().cloned().unwrap_or_default();
    let names = &v["kb"]["names"];
    let cl = v["cl"].as_object().cloned().unwrap_or_default();
    let mut devs: Vec<(String, String, String, Option<i64>, String)> = vec![]; // mac, name, ip, signal, band
    for (m, x) in &cl {
        let name = oui::display_name(names, &v["hosts"], m);
        let ip = hosts.get(m).map(|h| s(&h["ip"])).unwrap_or_default();
        devs.push((m.clone(), name, ip, x["signal"].as_i64(), s(&x["band"])));
    }
    for (m, h) in &hosts {
        let ip = s(&h["ip"]);
        if !cl.contains_key(m) && !ip.is_empty() {
            let name = oui::display_name(names, &v["hosts"], m);
            devs.push((m.clone(), name, ip, None, "LAN".into()));
        }
    }
    devs.sort_by(|a, b| a.3.is_none().cmp(&b.3.is_none()).then(a.1.cmp(&b.1)).then(a.0.cmp(&b.0)));
    devs.truncate(14);

    let h = (devs.len().max(3) as f32 * 48.0 + 36.0).clamp(240.0, 680.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), egui::Sense::hover());
    let p = ui.painter_at(rect);

    // theme-aware console canvas with faint dot grid
    p.rect_filled(rect, CornerRadius::same(8), surface());
    p.rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0_f32, line()), egui::StrokeKind::Inside);
    let dot_col = if is_dark() { rgba(170, 180, 200, 26) } else { rgba(120, 120, 130, 38) };
    let mut gy = rect.top() + 12.0;
    while gy < rect.bottom() - 6.0 {
        let mut gx = rect.left() + 12.0;
        while gx < rect.right() - 6.0 {
            p.circle_filled(pos2(gx, gy), 0.85, dot_col);
            gx += 18.0;
        }
        gy += 18.0;
    }

    let t = ui.input(|i| i.time) as f32;
    let cy = rect.center().y;
    let inet_r = Rect::from_center_size(pos2(rect.left() + 80.0, cy), vec2(128.0, 64.0));
    let core_r = Rect::from_center_size(pos2(rect.left() + rect.width() * 0.37, cy), vec2(148.0, 72.0));
    let lx = rect.left() + rect.width() * 0.61;
    let chip_w = (rect.right() - lx - 16.0).clamp(170.0, 310.0);

    // uplink line with endpoint dots and moving pulse
    let ua = inet_r.right_center();
    let ub = core_r.left_center();
    let ucol = if online { ORANGE_DK } else { BAD };
    p.line_segment([ua, ub], Stroke::new(2.0_f32, ucol));
    p.circle_filled(ua, 3.0, ucol);
    p.circle_filled(ub, 3.0, ucol);
    if online {
        let f = (t * 0.6).fract();
        let pt = ua + (ub - ua) * f;
        p.circle_filled(pt, 3.2, ORANGE_DK);
        p.circle_filled(pt, 1.5, Color32::WHITE);
    }

    // uplink node
    p.rect_filled(inet_r, CornerRadius::same(8), card_bg());
    p.rect_stroke(inet_r, CornerRadius::same(8), Stroke::new(1.0_f32, if online { line() } else { BAD }), egui::StrokeKind::Inside);
    let bar_r = Rect::from_min_max(inet_r.min + vec2(6.0, 10.0), pos2(inet_r.left() + 9.0, inet_r.bottom() - 10.0));
    p.rect_filled(bar_r, CornerRadius::same(1), if online { GOOD } else { BAD });
    p.text(inet_r.left_top() + vec2(18.0, 17.0), egui::Align2::LEFT_CENTER, if rt { "INTERNET" } else { "MAIN ROUTER" }, bold(11.5), ink());
    p.text(inet_r.left_top() + vec2(18.0, 34.0), egui::Align2::LEFT_CENTER, if online { "ONLINE" } else { "OFFLINE" }, bold(10.5), if online { GOOD } else { BAD });
    if !up_ip.is_empty() {
        p.text(inet_r.left_top() + vec2(18.0, 50.0), egui::Align2::LEFT_CENTER, up_ip, mono(10.0), muted());
    }

    // device lines and chips
    let n = devs.len().max(1) as f32;
    let mut clicked = None;
    let src = core_r.right_center();
    for (i, (m, name, ip, sig, band)) in devs.iter().enumerate() {
        let y = if devs.len() == 1 { cy } else { rect.top() + 34.0 + (rect.height() - 68.0) * i as f32 / (n - 1.0) };
        let chip_r = Rect::from_min_size(pos2(lx, y - 19.0), vec2(chip_w, 38.0));
        let col = match sig { Some(x) if *x > -65 => GOOD, Some(x) if *x > -75 => WARN, Some(_) => BAD, None => BLUE };
        let dst = chip_r.left_center();
        if sig.is_some() { dashed(&p, src, dst, Stroke::new(1.6_f32, col)); } else { p.line_segment([src, dst], Stroke::new(1.8_f32, col)); }
        let f = (t * 0.45 + i as f32 * 0.17).fract();
        p.circle_filled(src + (dst - src) * f, 2.8, rgba(col.r(), col.g(), col.b(), 210));

        let hit = ui.interact(chip_r, ui.id().with(("dev", m)), egui::Sense::click());
        let hov = hit.hovered();
        p.rect_filled(chip_r, CornerRadius::same(6), if hov { hover_tint() } else { card_bg() });
        p.rect_stroke(chip_r, CornerRadius::same(6), Stroke::new(1.0_f32, if hov { ORANGE_DK } else { line() }), egui::StrokeKind::Inside);
        let dbar = Rect::from_min_max(chip_r.min + vec2(5.0, 6.0), pos2(chip_r.left() + 8.0, chip_r.bottom() - 6.0));
        p.rect_filled(dbar, CornerRadius::same(1), col);

        let label = if name.is_empty() { m.clone() } else { name.clone() };
        let max_ch = ((chip_w - 80.0) / 7.2).max(8.0) as usize;
        let shown: String = if label.chars().count() > max_ch {
            label.chars().take(max_ch.saturating_sub(1)).collect::<String>() + "…"
        } else {
            label
        };
        p.text(pos2(chip_r.left() + 15.0, chip_r.top() + 12.0), egui::Align2::LEFT_CENTER, shown, bold(12.0), ink());
        p.text(pos2(chip_r.right() - 10.0, chip_r.top() + 12.0), egui::Align2::RIGHT_CENTER, band, bold(10.0), col);
        let vend = oui::vendor(m);
        let sub = match sig {
            Some(x) if !ip.is_empty() => format!("{x} dBm · {ip}"),
            Some(x) if vend != "–" => format!("{x} dBm · {vend}"),
            Some(x) => format!("{x} dBm"),
            None if vend != "–" => format!("{ip} · {vend}"),
            None => format!("CABLE · {ip}"),
        };
        p.text(pos2(chip_r.left() + 15.0, chip_r.top() + 27.0), egui::Align2::LEFT_CENTER, sub, mono(10.5), muted());
        if hit.clicked() { clicked = Some(sig.is_some()); }
        if hov { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    }
    if devs.is_empty() {
        p.text(pos2(lx + chip_w * 0.5_f32, cy), egui::Align2::CENTER_CENTER, "NO DEVICES DETECTED", mono(12.0), muted());
    }

    // router core node (drawn after lines so connections anchor behind its border)
    let ch = ui.interact(core_r, ui.id().with("core"), egui::Sense::click());
    p.rect_filled(core_r.expand(4.0), CornerRadius::same(12), rgba(255, 61, 0, if ch.hovered() { 38 } else { 22 }));
    p.rect_filled(core_r, CornerRadius::same(10), Color32::from_rgb(0x14, 0x16, 0x1b));
    p.rect_stroke(core_r, CornerRadius::same(10), Stroke::new(1.5_f32, if ch.hovered() { ORANGE } else { ORANGE_DK }), egui::StrokeKind::Inside);
    let mark_r = Rect::from_min_size(pos2(core_r.left() + 14.0, core_r.center().y - 13.0), vec2(26.0, 26.0));
    logo_at(&p, mark_r);
    p.text(pos2(core_r.left() + 48.0, core_r.center().y - 8.0), egui::Align2::LEFT_CENTER, "KULLAOS", bold(14.5), Color32::WHITE);
    p.text(pos2(core_r.left() + 48.0, core_r.center().y + 10.0), egui::Align2::LEFT_CENTER, format!("{id} · {}", mode_short(&app.mode)), mono(10.5), Color32::from_rgb(0xb8, 0xbc, 0xc4));
    if ch.clicked() { app.to_open.push("status".into()); }
    if ch.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if let Some(wifi) = clicked { app.to_open.push(if wifi { "clients" } else { "devices" }.into()); }
    ui.ctx().request_repaint_after(Duration::from_millis(40));
}

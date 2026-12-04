//! The last pages: Quick Setup (operation mode), WISP / Uplink network (scan and join), Parental Control,
//! Captive Portal and Diagnosis. The same changes as the web page (ops.js modeSet, uplinkSet, features.js).
use crate::net::apply_safe;
use crate::pages::{load_configs, mode_name, sections_of, uci_apply};
use crate::ui::*;
use crate::{api, App, Win};
use eframe::egui::{self, Color32, CornerRadius, RichText};
use serde_json::{json, Map, Value};

fn get(c: &mut api::Client, cfg: &str) -> Map<String, Value> {
    c.call("uci", "get", json!({ "config": cfg })).ok().and_then(|v| v["values"].as_object().cloned()).unwrap_or_default()
}
fn by_type(m: &Map<String, Value>, t: &str) -> Vec<(String, Value)> { sections_of(m, t).into_iter().map(|(n, v)| (n.clone(), v.clone())).collect() }
fn set(c: &mut api::Client, cfg: &str, sec: &str, vals: Value) -> Result<(), String> { c.call("uci", "set", json!({ "config": cfg, "section": sec, "values": vals })).map(|_| ()) }
fn del(c: &mut api::Client, cfg: &str, sec: &str) -> Result<(), String> { c.call("uci", "delete", json!({ "config": cfg, "section": sec })).map(|_| ()) }
fn add_named(c: &mut api::Client, cfg: &str, typ: &str, name: &str, vals: Value) -> Result<(), String> {
    c.call("uci", "add", json!({ "config": cfg, "type": typ, "name": name }))?; set(c, cfg, name, vals)
}
fn as_list(v: &Value) -> Vec<String> { match v { Value::Array(a) => a.iter().map(s).collect(), Value::String(x) if !x.is_empty() => x.split_whitespace().map(str::to_string).collect(), _ => vec![] } }
fn note(ui: &mut egui::Ui, t: &str) { ui.label(RichText::new(t).size(12.5).color(muted())); }
fn save_row(ui: &mut egui::Ui, t: &str) -> bool { let mut r = false; ui.horizontal(|ui| { ui.add_space(188.0); r = primary_btn(ui, t).clicked(); }); r }
fn fv(w: &Win, k: &str) -> String { w.f.get(k).cloned().unwrap_or_default().trim().to_string() }
fn bv(w: &Win, k: &str) -> bool { w.b.get(k).copied().unwrap_or(false) }
fn loaded(app: &App, key: &str) -> Option<Value> { app.get(key).and_then(|r| r.as_ref().ok()).cloned() }
fn hhmm(v: &str) -> bool { v.len() == 5 && v.split_once(':').map(|(h, m)| h.parse::<u32>().map(|h| h < 24).unwrap_or(false) && m.parse::<u32>().map(|m| m < 60).unwrap_or(false)).unwrap_or(false) }

// ---------------------------------------------------------------------------------------- Quick Setup ----------
const MODES: [(&str, &str); 5] = [
    ("router", "The Internet comes by cable to WAN; the device makes its own network."),
    ("ap", "Connects by cable to the main router and gives Wi-Fi."),
    ("ext", "Takes Wi-Fi from the main router and extends it."),
    ("wisp", "The Internet comes over Wi-Fi from the provider; the device makes its own network."),
    ("client", "Takes Wi-Fi and gives it by cable to the devices."),
];
/// the small picture of a mode: globe / main router, a link (cable or Wi-Fi), this device, the devices
fn mode_pic(ui: &mut egui::Ui, m: &str, col: Color32) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(150.0, 46.0), egui::Sense::hover());
    let p = ui.painter();
    let st = egui::Stroke::new(2.0_f32, col);
    let y = r.center().y;
    let x0 = r.left() + 14.0;
    if m == "router" || m == "wisp" { p.circle_stroke(egui::pos2(x0, y), 11.0, st); p.line_segment([egui::pos2(x0 - 11.0, y), egui::pos2(x0 + 11.0, y)], st); }
    else { p.rect_stroke(egui::Rect::from_center_size(egui::pos2(x0, y), egui::vec2(24.0, 14.0)), CornerRadius::same(3), st, egui::StrokeKind::Middle); }
    let wifi_in = m == "wisp" || m == "ext" || m == "client";
    let (a, b) = (x0 + 16.0, r.left() + 62.0);
    if wifi_in { let mut x = a; while x < b { p.line_segment([egui::pos2(x, y), egui::pos2((x + 3.0).min(b), y)], st); x += 6.0; } } else { p.line_segment([egui::pos2(a, y), egui::pos2(b, y)], st); }
    let dev = egui::Rect::from_center_size(egui::pos2(r.left() + 78.0, y + 3.0), egui::vec2(30.0, 16.0));
    p.rect_filled(dev, CornerRadius::same(4), col);
    let wifi_out = m != "client";
    let (c, d) = (r.left() + 95.0, r.left() + 124.0);
    if wifi_out { let mut x = c; while x < d { p.line_segment([egui::pos2(x, y), egui::pos2((x + 3.0).min(d), y)], st); x += 6.0; } } else { p.line_segment([egui::pos2(c, y), egui::pos2(d, y)], st); }
    p.rect_stroke(egui::Rect::from_center_size(egui::pos2(r.left() + 136.0, y), egui::vec2(18.0, 14.0)), CornerRadius::same(2), st, egui::StrokeKind::Middle);
}
pub fn mode(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    if !w.loaded { w.f.insert("m".into(), app.mode.clone()); w.loaded = true; }
    card(ui, "", |ui| {
        ui.horizontal_wrapped(|ui| {
            for (k, d) in MODES {
                let cur = app.mode == k;
                let sel = fv(w, "m") == k;
                let fill = if cur { rgba(59, 130, 246, 24) } else if sel { hover_tint() } else { card_bg() };
                let stroke = if cur { egui::Stroke::new(2.0_f32, BLUE) } else if sel { egui::Stroke::new(2.0_f32, ORANGE_DK) } else { egui::Stroke::new(1.0_f32, line()) };
                let r = egui::Frame::new().fill(fill).stroke(stroke).corner_radius(CornerRadius::same(12)).inner_margin(12).show(ui, |ui| {
                    ui.set_width(170.0); ui.set_height(150.0);
                    ui.vertical(|ui| {
                        if cur { pill(ui, "Current", BLUE); } else { ui.add_space(22.0); }
                        mode_pic(ui, k, if cur { BLUE } else { ORANGE_DK });
                        ui.label(RichText::new(mode_name(k)).strong().color(if cur { BLUE } else { ink() }));
                        ui.label(RichText::new(d).size(12.0).color(muted()));
                    });
                }).response.interact(egui::Sense::click());
                if r.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
                if r.clicked() { w.f.insert("m".into(), k.into()); }
            }
        });
        ui.add_space(6.0);
        note(ui, "Changing the mode changes the network: it is applied with automatic undo after 90 s if the router can't be reached. In AP / Extender / Client the device's address comes from the main router.");
        if primary_btn(ui, "Change mode").clicked() {
            let m = fv(w, "m");
            if m == app.mode { app.say("This is already the current mode", false); return; }
            app.job("w:Mode", move |c| { mode_set(c, &m)?; apply_safe(c) });
        }
    });
}
fn lan_addr(l: &Value) -> (String, u32) {
    let v = as_list(&l["ipaddr"]).first().cloned().unwrap_or_default();
    match v.split_once('/') {
        Some((ip, n)) => (ip.to_string(), n.parse().unwrap_or(24)),
        None => { let m = s(&l["netmask"]); (v, if m.is_empty() { 24 } else { m.split('.').filter_map(|o| o.parse::<u8>().ok()).map(|o| o.count_ones()).sum() }) }
    }
}
fn mode_set(c: &mut api::Client, m: &str) -> Result<(), String> {
    let (net, wl, kb) = (get(c, "network"), get(c, "wireless"), get(c, "kullabox"));
    let br = by_type(&net, "device").into_iter().find(|(_, d)| s(&d["name"]) == "br-lan");
    let ports: Vec<String> = br.as_ref().map(|(_, d)| as_list(&d["ports"]).into_iter().filter(|p| p != "wan").collect()).unwrap_or_default();
    if kb.contains_key("main") { set(c, "kullabox", "main", json!({ "mode": m }))?; } else { add_named(c, "kullabox", "kullabox", "main", json!({ "mode": m }))?; }
    let router = m == "router" || m == "wisp";
    if let Some((bn, _)) = &br { let mut p = ports.clone(); if m == "ap" { p.push("wan".into()); } set(c, "network", bn, json!({ "ports": p }))?; }
    set(c, "network", "wan", json!({ "disabled": if m == "router" { "0" } else { "1" } }))?;
    set(c, "network", "wan6", json!({ "disabled": if m == "router" { "0" } else { "1" } }))?;
    let lan = net.get("lan").cloned().unwrap_or(Value::Null);
    if ["ap", "client", "ext"].contains(&m) { set(c, "network", "lan", json!({ "proto": "dhcp" }))?; }
    else {
        let (ip, pfx) = lan_addr(&lan);
        let ip = if ip.is_empty() || s(&lan["proto"]) == "dhcp" && ip.is_empty() { "192.168.10.1".to_string() } else { ip };
        set(c, "network", "lan", json!({ "proto": "static", "ipaddr": [format!("{ip}/{pfx}")] }))?;
        let _ = c.call("uci", "delete", json!({ "config": "network", "section": "lan", "option": "netmask" }));
    }
    set(c, "dhcp", "lan", json!({ "ignore": if router { "0" } else { "1" } }))?;
    if (m == "ap" || m == "router") && wl.contains_key("kb_sta") { del(c, "wireless", "kb_sta")?; }
    if m != "ext" && m != "client" && net.contains_key("stabridge") { del(c, "network", "stabridge")?; }
    if m == "ext" || m == "client" {
        if !net.contains_key("wwan") { add_named(c, "network", "interface", "wwan", json!({ "proto": "dhcp" }))?; }
        if !net.contains_key("stabridge") { add_named(c, "network", "interface", "stabridge", json!({ "proto": "relay", "network": ["lan", "wwan"] }))?; }
    }
    if m == "wisp" && !net.contains_key("wwan") { add_named(c, "network", "interface", "wwan", json!({ "proto": "dhcp" }))?; }
    for sec in ["default_radio0", "default_radio1"] { if wl.contains_key(sec) { set(c, "wireless", sec, json!({ "disabled": if m == "client" { "1" } else { "0" } }))?; } }
    let fw = get(c, "firewall");
    if let Some((n, z)) = by_type(&fw, "zone").into_iter().find(|(_, z)| s(&z["name"]) == "wan") {
        let mut l: Vec<String> = as_list(&z["network"]).into_iter().filter(|x| x != "wwan").collect();
        if m == "wisp" { l.push("wwan".into()); }
        c.set_list("firewall", &n, "network", &l)?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------- WISP / Uplink --------
pub fn scan(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, &format!("cfg:{}", w.key), vec!["wireless".into()]);
    let Some(v) = loaded(app, &format!("cfg:{}", w.key)) else { ui.spinner(); return };
    let sta = v["wireless"]["values"]["kb_sta"].clone();
    if !w.loaded { w.f.insert("band".into(), "5".into()); w.loaded = true; }
    let skey = format!("scan{}", w.id);
    card(ui, "", |ui| {
        form_grid(ui, ("up", w.id), |ui| {
            label(ui, "Connected to"); ui.label(RichText::new(if s(&sta["ssid"]).is_empty() { "–".into() } else { s(&sta["ssid"]) }).strong()); ui.end_row();
            label(ui, "Band"); ui.label(if sta.is_null() { "–" } else if s(&sta["device"]) == "radio0" { "2.4 GHz" } else { "5 GHz" }); ui.end_row();
        });
        ui.horizontal(|ui| {
            combo(ui, ("b", w.id), w.f.get_mut("band").unwrap(), &[("5".into(), "5 GHz".into()), ("2.4".into(), "2.4 GHz".into())]);
            if app.pending.contains(&skey) { ui.spinner(); }
            else if primary_btn(ui, "Scan").clicked() {
                let band = fv(w, "band");
                app.data.remove(&skey);
                app.job(&skey, move |c| {
                    let d = c.call("iwinfo", "devices", json!({}))?;
                    let devs: Vec<String> = d["devices"].as_array().map(|a| a.iter().map(s).collect()).unwrap_or_default();
                    let want = if band == "2.4" { ["phy0", "radio0"] } else { ["phy1", "radio1"] };
                    let dev = devs.iter().find(|x| want.iter().any(|k| x.contains(k))).or(devs.first()).cloned().ok_or("No Wi-Fi radio found")?;
                    let r = c.call("iwinfo", "scan", json!({ "device": dev }))?;
                    let mut l: Vec<Value> = r["results"].as_array().cloned().unwrap_or_default().into_iter().map(|x| {
                        let e = &x["encryption"];
                        let auth: Vec<String> = e["authentication"].as_array().map(|a| a.iter().map(s).collect()).unwrap_or_default();
                        let wpa: Vec<i64> = e["wpa"].as_array().map(|a| a.iter().filter_map(|v| v.as_i64()).collect()).unwrap_or_default();
                        let enc = if !e["enabled"].as_bool().unwrap_or(false) { "none" } else if auth.iter().any(|a| a == "sae") && auth.iter().any(|a| a == "psk") { "sae-mixed" } else if auth.iter().any(|a| a == "sae") { "sae" } else if wpa.contains(&2) { "psk2" } else { "psk" };
                        json!({ "ssid": if s(&x["ssid"]).is_empty() { "(hidden)".into() } else { s(&x["ssid"]) }, "bssid": x["bssid"], "channel": x["channel"], "signal": x["signal"], "enc": enc })
                    }).collect();
                    l.sort_by_key(|x| -x["signal"].as_i64().unwrap_or(-100));
                    Ok(Value::Array(l))
                });
            }
        });
        ui.horizontal(|ui| { ui.label(RichText::new("Network password").color(muted())); text_in(ui, w.f.entry("pw".into()).or_default(), "", true); });
        match app.get(&skey).cloned() {
            Some(Err(e)) => err(ui, &e),
            Some(Ok(Value::Array(l))) => {
                if l.is_empty() { note(ui, "No network found."); }
                let rows: Vec<(String, Vec<RichText>)> = l.iter().enumerate().map(|(i, n)| (i.to_string(), vec![RichText::new(s(&n["ssid"])).strong(), RichText::new(s(&n["bssid"])).monospace().size(12.0),
                    RichText::new(s(&n["channel"])), RichText::new(format!("{} dBm", s(&n["signal"]))), RichText::new(if s(&n["enc"]) == "none" { "Open".into() } else { s(&n["enc"]).to_uppercase() })])).collect();
                if let Some(k) = table(ui, &format!("sc{}", w.id), &["SSID", "BSSID", "Channel", "Signal", "Security"], &rows, &w.sel) { w.sel = Some(k); }
                if let Some(i) = w.sel.clone().and_then(|x| x.parse::<usize>().ok()) {
                    if let Some(n) = l.get(i).cloned() {
                        if primary_btn(ui, &format!("Connect to {}", s(&n["ssid"]))).clicked() {
                            let (band, key) = (fv(w, "band"), w.f.get("pw").cloned().unwrap_or_default());
                            if s(&n["enc"]) != "none" && key.len() < 8 { app.say("Write the network password", false); return; }
                            app.job("w:Uplink", move |c| {
                                let mut v = json!({ "device": if band == "2.4" { "radio0" } else { "radio1" }, "mode": "sta", "network": "wwan", "ssid": n["ssid"], "bssid": n["bssid"], "encryption": n["enc"], "key": key });
                                if s(&n["enc"]) == "none" { v.as_object_mut().unwrap().remove("key"); }
                                if get(c, "wireless").contains_key("kb_sta") { set(c, "wireless", "kb_sta", v)?; } else { add_named(c, "wireless", "wifi-iface", "kb_sta", v)?; }
                                apply_safe(c)
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    });
}

// ---------------------------------------------------------------------------------------- Parental Control -----
const DAYS: [(&str, &str); 7] = [("mon", "Mon"), ("tue", "Tue"), ("wed", "Wed"), ("thu", "Thu"), ("fri", "Fri"), ("sat", "Sat"), ("sun", "Sun")];
pub fn parental(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:parental", vec!["firewall".into(), "kullabox".into()]);
    let Some(v) = loaded(app, "cfg:parental") else { ui.spinner(); return };
    let fw = v["firewall"]["values"].as_object().cloned().unwrap_or_default();
    let rules: Vec<(String, Value)> = by_type(&fw, "rule").into_iter().filter(|(_, r)| s(&r["name"]).starts_with("KB-PC ")).collect();
    if !w.loaded {
        w.f.insert("from".into(), "08:00".into()); w.f.insert("to".into(), "22:00".into());
        for (k, _) in DAYS { w.b.insert(format!("d_{k}"), true); }
        w.f.insert("words".into(), as_list(&v["kullabox"]["values"]["parental"]["words"]).join("\n"));
        w.loaded = true;
    }
    ui.columns(2, |cols| {
        card(&mut cols[0], "Profiles", |ui| {
            let rows: Vec<(String, Vec<RichText>)> = rules.iter().map(|(n, r)| (n.clone(), vec![RichText::new(s(&r["name"]).trim_start_matches("KB-PC ").to_string()).strong(), RichText::new(s(&r["src_mac"])).monospace().size(12.0),
                RichText::new(format!("{}–{}", s(&r["stop_time"]).get(..5).unwrap_or(""), s(&r["start_time"]).get(..5).unwrap_or(""))),
                RichText::new({ let d = as_list(&r["weekdays"]); if d.is_empty() { "every day".into() } else { d.join(" ") } })])).collect();
            if rows.is_empty() { note(ui, "No profile yet."); }
            if let Some(k) = table(ui, "pc", &["Profile", "Device (MAC)", "Internet allowed", "Days"], &rows, &w.sel) { w.sel = Some(k); }
            if let Some(sel) = w.sel.clone() { if danger_btn(ui, "Remove").clicked() { app.job("w:Parental profile", move |c| { del(c, "firewall", &sel)?; uci_apply(c) }); w.sel = None; } }
            ui.add_space(6.0);
            ui.label(RichText::new("Add profile").strong());
            form_grid(ui, ("pa", w.id), |ui| {
                label(ui, "Name"); text_in(ui, w.f.entry("n".into()).or_default(), "Kids", false); ui.end_row();
                label(ui, "Device MAC"); text_in(ui, w.f.entry("mac".into()).or_default(), "aa:bb:cc:dd:ee:ff", false); ui.end_row();
                label(ui, "Internet allowed from"); text_in(ui, w.f.get_mut("from").unwrap(), "HH:MM", false); ui.end_row();
                label(ui, "until"); text_in(ui, w.f.get_mut("to").unwrap(), "HH:MM", false); ui.end_row();
                label(ui, "Days"); ui.horizontal_wrapped(|ui| { for (k, l) in DAYS { ui.checkbox(w.b.entry(format!("d_{k}")).or_insert(true), l); } }); ui.end_row();
            });
            if save_row(ui, "Add & Apply") {
                let (n, m, f, t) = (fv(w, "n"), fv(w, "mac").to_lowercase(), fv(w, "from"), fv(w, "to"));
                let okmac = m.len() == 17 && m.split(':').count() == 6 && m.split(':').all(|x| x.len() == 2 && u8::from_str_radix(x, 16).is_ok());
                if !okmac { app.say("Invalid MAC", false); return; }
                if !hhmm(&f) || !hhmm(&t) { app.say("Time must be HH:MM", false); return; }
                let ds: Vec<String> = DAYS.iter().filter(|(k, _)| bv(w, &format!("d_{k}"))).map(|(k, _)| k.to_string()).collect();
                if ds.is_empty() { app.say("Pick at least one day", false); return; }
                let name = format!("KB-PC {}", if n.is_empty() { m.clone() } else { n });
                // blocked outside the allowed hours: from "until" to "from" (fw4 handles the wrap past midnight)
                app.job("w:Parental profile", move |c| {
                    let mut rv = json!({ "name": name, "src": "lan", "dest": "wan", "src_mac": m, "start_time": format!("{t}:00"), "stop_time": format!("{f}:00"), "target": "REJECT" });
                    if ds.len() < 7 { rv["weekdays"] = json!(ds); }
                    c.call("uci", "add", json!({ "config": "firewall", "type": "rule", "values": rv }))?;
                    uci_apply(c)
                });
            }
        });
        card(&mut cols[1], "Web filter", |ui| {
            note(ui, "Blocked domains for the whole network (e.g. tiktok.com), one per line.");
            egui::Frame::new().fill(card_bg()).stroke(egui::Stroke::new(1.0_f32, input_border())).corner_radius(CornerRadius::same(8)).inner_margin(8).show(ui, |ui| {
                ui.add(egui::TextEdit::multiline(w.f.entry("words".into()).or_default()).frame(false).desired_rows(8).desired_width(f32::INFINITY));
            });
            if ui.horizontal(|ui| primary_btn(ui, "Save filter").clicked()).inner {
                let l: Vec<String> = w.f["words"].split(|c: char| c.is_whitespace() || c == ',').map(|x| x.trim().to_lowercase())
                    .filter(|x| !x.is_empty() && x.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')).collect();
                app.job("w:Web filter", move |c| {
                    if !get(c, "kullabox").contains_key("parental") { add_named(c, "kullabox", "kullabox", "parental", json!({}))?; }
                    c.set_list("kullabox", "parental", "words", &l)?;
                    crate::sys::domains_apply(c)?;
                    uci_apply(c)
                });
            }
        });
    });
}

// ---------------------------------------------------------------------------------------- Captive Portal -------
pub fn portal(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:portal", vec!["opennds".into()]);
    let Some(v) = loaded(app, "cfg:portal") else { ui.spinner(); return };
    let o = v["opennds"]["values"].as_object().cloned().unwrap_or_default();
    let s0 = by_type(&o, "opennds").into_iter().next();
    if !w.loaded {
        let x = s0.as_ref().map(|x| x.1.clone()).unwrap_or(Value::Null);
        w.b.insert("on".into(), s(&x["enabled"]) == "1");
        w.f.insert("t".into(), if s(&x["gatewayname"]).is_empty() { "Welcome".into() } else { s(&x["gatewayname"]) });
        w.f.insert("to".into(), if s(&x["sessiontimeout"]).is_empty() { "1440".into() } else { s(&x["sessiontimeout"]) });
        w.loaded = true;
    }
    card(ui, "", |ui| {
        form_grid(ui, ("po", w.id), |ui| {
            label(ui, "Enabled"); switch(ui, w.b.get_mut("on").unwrap()); ui.end_row();
            label(ui, "Page title"); text_in(ui, w.f.get_mut("t").unwrap(), "", false); ui.end_row();
            label(ui, "Session time (minutes)"); text_in(ui, w.f.get_mut("to").unwrap(), "1440", false); ui.end_row();
        });
        note(ui, "For the guest network: guests first see the page and press \"Continue\". Turn on the guest network first.");
        if save_row(ui, "Save & Apply") {
            let on = bv(w, "on");
            let t = if fv(w, "t").is_empty() { "KullaOS".into() } else { fv(w, "t") };
            let to = fv(w, "to").parse::<u32>().unwrap_or(1440).max(1);
            let name = s0.clone().map(|x| x.0);
            app.job("w:Captive Portal", move |c| {
                let v = json!({ "enabled": if on { "1" } else { "0" }, "gatewayinterface": "br-guest", "gatewayname": t, "login_option_enabled": "1", "sessiontimeout": to.to_string() });
                match name { Some(n) => set(c, "opennds", &n, v)?, None => add_named(c, "opennds", "opennds", "setup", v)? }
                uci_apply(c)
            });
        }
    });
}

// ---------------------------------------------------------------------------------------- Diagnosis ------------
pub fn diagnosis(app: &mut App, ui: &mut egui::Ui, _w: &mut Win) {
    app.want("diag", std::time::Duration::from_secs(60), |c| {
        let ifs = c.call("network.interface", "dump", json!({}))?;
        let wl = get(c, "wireless");
        let h = c.call("kullabox", "hosts", json!({})).unwrap_or(Value::Null);
        let ping = c.call("kullabox", "term", json!({ "cmd": "ping -c 2 -W 2 1.1.1.1", "cwd": "/root" })).map(|r| s(&r["output"]).contains("bytes from")).unwrap_or(false);
        let find = |n: &str| ifs["interface"].as_array().and_then(|a| a.iter().find(|i| s(&i["interface"]) == n).cloned()).unwrap_or(Value::Null);
        let wifi = ["default_radio0", "default_radio1"].iter().filter(|x| wl.get(**x).map(|v| s(&v["disabled"]) != "1").unwrap_or(false)).count();
        Ok(json!({ "net": ping, "wan": find("wan")["up"], "lan": find("lan")["up"], "wifi": wifi, "hosts": h["hosts"].as_object().map(|o| o.len()).unwrap_or(0) }))
    });
    card(ui, "", |ui| {
        ui.horizontal(|ui| {
            if ghost_btn(ui, "Run again").clicked() { app.data.remove("diag"); }
            if primary_btn(ui, "Export Report").clicked() {
                app.job("w:Report", |c| {
                    let b = c.call("system", "board", json!({})).unwrap_or(Value::Null);
                    let i = c.call("system", "info", json!({})).unwrap_or(Value::Null);
                    let ab = c.call("kullabox", "about", json!({})).unwrap_or(Value::Null);
                    let log = c.call("kullabox", "term", json!({ "cmd": "logread | tail -n 500", "cwd": "/root" })).map(|r| s(&r["output"])).unwrap_or_default();
                    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
                    let txt = format!("KullaOS Diagnostic Report\nModel: {}\nVersion: {}\nUptime: {}s\n\nLog:\n{log}", s(&b["model"]), s(&ab["version"]), s(&i["uptime"]));
                    let p = api::save_download(&format!("kullaos-report-{secs}.txt"), &txt);
                    Ok(json!({ "path": p }))
                });
            }
        });
        ui.add_space(6.0);
        let Some(r) = app.get("diag").cloned() else { ui.spinner(); return };
        let v = match r { Ok(v) => v, Err(e) => { err(ui, &e); return } };
        let rt = ["router", "wisp"].contains(&app.mode.as_str());
        form_grid(ui, "dg", |ui| {
            let row = |ui: &mut egui::Ui, l: &str, ok: bool, t: String| { label(ui, l); pill(ui, &t, if ok { GOOD } else { BAD }); ui.end_row(); };
            let net = v["net"].as_bool().unwrap_or(false);
            row(ui, "Internet", net, if net { "OK".into() } else { "No connection".into() });
            let wan = v["wan"].as_bool().unwrap_or(false);
            row(ui, "WAN", !rt || wan, if rt { if wan { "Connected".into() } else { "Disconnected".into() } } else { "Not used in this mode".into() });
            let lan = v["lan"].as_bool().unwrap_or(false);
            row(ui, "LAN", lan, if lan { "OK".into() } else { "Problem".into() });
            let wf = v["wifi"].as_u64().unwrap_or(0);
            row(ui, "Wi-Fi", wf > 0, format!("{wf} networks on"));
            row(ui, "Devices", true, format!("{} known", v["hosts"].as_u64().unwrap_or(0)));
        });
    });
}

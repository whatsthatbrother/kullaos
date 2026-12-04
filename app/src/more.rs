//! The Wi-Fi and VPN pages that need more than a plain form: Guest network, extra SSIDs, Wi-Fi schedule, WPS,
//! WireGuard (server, its clients and a client), VPN servers (OpenVPN, L2TP, PPTP), VPN clients (L2TP/PPTP,
//! OpenVPN), ZeroTier and IPSec. They make the same uci changes the web page makes (ops.js / features.js).
use crate::pages::{ip4, load_configs, sections_of, uci_apply};
use crate::ui::*;
use crate::{api, App, Win};
use base64::Engine;
use eframe::egui::{self, RichText};
use serde_json::{json, Map, Value};

const ENC: &[(&str, &str)] = &[("sae-mixed", "WPA2/WPA3-PSK"), ("psk2", "WPA2-PSK"), ("sae", "WPA3-SAE"), ("none", "No password")];
fn opts(v: &[(&str, &str)]) -> Vec<(String, String)> { v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() }

// ---------------------------------------------------------------------------------------- uci helpers (worker) ---
fn get(c: &mut api::Client, cfg: &str) -> Map<String, Value> {
    c.call("uci", "get", json!({ "config": cfg })).ok().and_then(|v| v["values"].as_object().cloned()).unwrap_or_default()
}
fn by_type(m: &Map<String, Value>, t: &str) -> Vec<(String, Value)> { sections_of(m, t).into_iter().map(|(n, v)| (n.clone(), v.clone())).collect() }
fn add(c: &mut api::Client, cfg: &str, typ: &str, vals: Value, name: Option<&str>) -> Result<(), String> {
    match name {
        Some(n) => { c.call("uci", "add", json!({ "config": cfg, "type": typ, "name": n }))?; c.call("uci", "set", json!({ "config": cfg, "section": n, "values": vals }))?; }
        None => { c.call("uci", "add", json!({ "config": cfg, "type": typ, "values": vals }))?; }
    }
    Ok(())
}
fn set(c: &mut api::Client, cfg: &str, sec: &str, vals: Value) -> Result<(), String> { c.call("uci", "set", json!({ "config": cfg, "section": sec, "values": vals })).map(|_| ()) }
fn del(c: &mut api::Client, cfg: &str, sec: &str) -> Result<(), String> { c.call("uci", "delete", json!({ "config": cfg, "section": sec })).map(|_| ()) }
/// a named section: set it, or make it first
fn upsert(c: &mut api::Client, m: &Map<String, Value>, cfg: &str, name: &str, typ: &str, vals: Value) -> Result<(), String> {
    if m.contains_key(name) { set(c, cfg, name, vals) } else { add(c, cfg, typ, vals, Some(name)) }
}
fn as_list(v: &Value) -> Vec<String> { match v { Value::Array(a) => a.iter().map(s).collect(), Value::String(x) if !x.is_empty() => x.split_whitespace().map(str::to_string).collect(), _ => vec![] } }
/// a firewall rule from the WAN, by its name (made once, then switched on/off)
fn fw_rule(c: &mut api::Client, name: &str, proto: &[&str], port: &str, on: bool) -> Result<(), String> {
    let fw = get(c, "firewall");
    let mut v = json!({ "name": name, "src": "wan", "proto": proto, "target": "ACCEPT", "enabled": if on { "1" } else { "0" } });
    if !port.is_empty() { v["dest_port"] = json!(port); }
    match by_type(&fw, "rule").into_iter().find(|(_, x)| s(&x["name"]) == name) { Some((n, _)) => set(c, "firewall", &n, v), None => add(c, "firewall", "rule", v, None) }
}
/// the VPN clients' own zone (masquerade); with the kill switch the LAN reaches the internet only through it
fn vpn_zone(c: &mut api::Client, itf: &str, kill: Option<bool>) -> Result<(), String> {
    let fw = get(c, "firewall");
    let zones = by_type(&fw, "zone");
    if let Some((n, z)) = zones.iter().find(|(_, z)| s(&z["name"]) == "wan") {
        let l = as_list(&z["network"]);
        if l.iter().any(|x| x == itf) {
            let kept: Vec<String> = l.into_iter().filter(|x| x != itf).collect();
            c.set_list("firewall", n, "network", &kept)?;
        }
    }
    match zones.iter().find(|(_, z)| s(&z["name"]) == "vpn") {
        Some((n, z)) => { let mut l = as_list(&z["network"]); if !l.iter().any(|x| x == itf) { l.push(itf.into()); set(c, "firewall", n, json!({ "network": l }))?; } }
        None => {
            add(c, "firewall", "zone", json!({ "name": "vpn", "network": [itf], "input": "REJECT", "output": "ACCEPT", "forward": "REJECT", "masq": "1", "mtu_fix": "1" }), None)?;
            add(c, "firewall", "forwarding", json!({ "src": "lan", "dest": "vpn" }), None)?;
        }
    }
    if let Some(k) = kill {
        if let Some((n, _)) = by_type(&fw, "forwarding").into_iter().find(|(_, x)| s(&x["src"]) == "lan" && s(&x["dest"]) == "wan") { set(c, "firewall", &n, json!({ "enabled": if k { "0" } else { "1" } }))?; }
    }
    Ok(())
}
fn wan_ip(c: &mut api::Client) -> String {
    c.call("network.interface", "dump", json!({})).ok().and_then(|d| d["interface"].as_array().cloned()).unwrap_or_default().into_iter()
        .find(|i| s(&i["interface"]) == "wan").map(|i| s(&i["ipv4-address"][0]["address"])).unwrap_or_default()
}
use crate::api::save_download;

// ---------------------------------------------------------------------------------------- page helpers (UI) -----
fn row_text(ui: &mut egui::Ui, w: &mut Win, k: &str, l: &str, hint: &str, pass: bool) { label(ui, l); text_in(ui, w.f.entry(k.into()).or_default(), hint, pass); ui.end_row(); }
fn row_switch(ui: &mut egui::Ui, w: &mut Win, k: &str, l: &str) { label(ui, l); switch(ui, w.b.entry(k.into()).or_insert(false)); ui.end_row(); }
fn row_combo(ui: &mut egui::Ui, w: &mut Win, k: &str, l: &str, o: &[(String, String)]) { label(ui, l); combo(ui, (w.id, k), w.f.entry(k.into()).or_default(), o); ui.end_row(); }
fn note(ui: &mut egui::Ui, t: &str) { ui.label(RichText::new(t).size(12.5).color(muted())); }
fn save_row(ui: &mut egui::Ui, t: &str) -> bool { let mut r = false; ui.horizontal(|ui| { ui.add_space(188.0); r = primary_btn(ui, t).clicked(); }); r }
fn fv(w: &Win, k: &str) -> String { w.f.get(k).cloned().unwrap_or_default().trim().to_string() }
fn bv(w: &Win, k: &str) -> bool { w.b.get(k).copied().unwrap_or(false) }
fn pw_ok(enc: &str, k: &str) -> bool { enc == "none" || (8..=63).contains(&k.len()) }

// ---------------------------------------------------------------------------------------- Guest network --------
pub fn guest(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:guest", vec!["network".into(), "wireless".into()]);
    let Some(Ok(v)) = app.get("cfg:guest").cloned() else { ui.spinner(); return };
    if !w.loaded {
        let wl = &v["wireless"]["values"];
        let (g0, g1) = (&wl["kb_guest0"], &wl["kb_guest1"]);
        let g = if !s(&g0["ssid"]).is_empty() { g0 } else { g1 };
        w.b.insert("on24".into(), !g0.is_null() && s(&g0["disabled"]) != "1");
        w.b.insert("on5".into(), !g1.is_null() && s(&g1["disabled"]) != "1");
        w.f.insert("ssid".into(), if s(&g["ssid"]).is_empty() { "KullaOS-Guest".into() } else { s(&g["ssid"]) });
        w.f.insert("enc".into(), if s(&g["encryption"]).is_empty() { "sae-mixed".into() } else { s(&g["encryption"]) });
        w.f.insert("key".into(), s(&g["key"]));
        w.b.insert("hidden".into(), s(&g["hidden"]) == "1");
        let ip = s(&v["network"]["values"]["guest"]["ipaddr"]);
        w.f.insert("ip".into(), if ip.is_empty() { "192.168.20.1".into() } else { ip });
        w.loaded = true;
    }
    card(ui, "", |ui| {
        form_grid(ui, ("g", w.id), |ui| {
            row_switch(ui, w, "on24", "Guests on 2.4G"); row_switch(ui, w, "on5", "Guests on 5G");
            row_text(ui, w, "ssid", "SSID", "", false); row_combo(ui, w, "enc", "Encryption", &opts(ENC)); row_text(ui, w, "key", "Password", "", true);
            row_switch(ui, w, "hidden", "Hidden network"); row_text(ui, w, "ip", "Network address", "192.168.20.1", false);
        });
        note(ui, "Guests get addresses here, have Internet only and don't see the home devices or each other.");
        if save_row(ui, "Save & Apply") {
            let (ip, ssid, enc, key) = (fv(w, "ip"), fv(w, "ssid"), fv(w, "enc"), w.f.get("key").cloned().unwrap_or_default());
            if !ip4(&ip) { app.say("Invalid network address", false); return; }
            if !pw_ok(&enc, &key) { app.say("The password needs 8 to 63 characters", false); return; }
            let (on24, on5, hidden) = (bv(w, "on24"), bv(w, "on5"), bv(w, "hidden"));
            app.job("w:Guest network", move |c| {
                let (net, dh, fw, wl) = (get(c, "network"), get(c, "dhcp"), get(c, "firewall"), get(c, "wireless"));
                if !by_type(&net, "device").iter().any(|(_, d)| s(&d["name"]) == "br-guest") { add(c, "network", "device", json!({ "name": "br-guest", "type": "bridge", "bridge_empty": "1" }), None)?; }
                upsert(c, &net, "network", "guest", "interface", json!({ "device": "br-guest", "proto": "static", "ipaddr": ip, "netmask": "255.255.255.0" }))?;
                if !dh.contains_key("guest") { add(c, "dhcp", "dhcp", json!({ "interface": "guest", "start": "100", "limit": "100", "leasetime": "2h" }), Some("guest"))?; }
                if !by_type(&fw, "zone").iter().any(|(_, z)| s(&z["name"]) == "guest") {
                    add(c, "firewall", "zone", json!({ "name": "guest", "network": ["guest"], "input": "REJECT", "output": "ACCEPT", "forward": "REJECT" }), None)?;
                    add(c, "firewall", "forwarding", json!({ "src": "guest", "dest": "wan" }), None)?;
                    add(c, "firewall", "rule", json!({ "name": "KB-Guest-DHCP-DNS", "src": "guest", "dest_port": ["53", "67"], "proto": ["tcp", "udp"], "target": "ACCEPT" }), None)?;
                }
                for (sec, r, on) in [("kb_guest0", "radio0", on24), ("kb_guest1", "radio1", on5)] {
                    let mut x = json!({ "device": r, "mode": "ap", "network": "guest", "ssid": ssid, "encryption": enc, "key": key, "hidden": if hidden { "1" } else { "0" }, "isolate": "1", "disabled": if on { "0" } else { "1" } });
                    if enc == "none" { x.as_object_mut().unwrap().remove("key"); }
                    upsert(c, &wl, "wireless", sec, "wifi-iface", x)?;
                }
                uci_apply(c)
            });
        }
    });
}

// ---------------------------------------------------------------------------------------- Extra SSIDs ----------
pub fn ssids(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:ssids", vec!["network".into(), "wireless".into()]);
    let Some(Ok(v)) = app.get("cfg:ssids").cloned() else { ui.spinner(); return };
    let net = v["network"]["values"].as_object().cloned().unwrap_or_default();
    let nets: Vec<String> = sections_of(&net, "interface").into_iter().map(|(n, _)| n.clone())
        .filter(|n| !["loopback", "wan", "wan6", "wwan", "stabridge"].contains(&n.as_str()) && !n.starts_with("wg")).collect();
    let wl = v["wireless"]["values"].as_object().cloned().unwrap_or_default();
    let list: Vec<(String, Value)> = by_type(&wl, "wifi-iface").into_iter().filter(|(n, _)| n.starts_with("kb_ssid_")).collect();
    if !w.loaded { w.f.insert("band".into(), "both".into()); w.f.insert("net".into(), nets.first().cloned().unwrap_or_default()); w.f.insert("enc".into(), "sae-mixed".into()); w.loaded = true; }
    card(ui, "Extra SSIDs", |ui| {
        let rows: Vec<(String, Vec<RichText>)> = list.iter().map(|(n, x)| (n.clone(), vec![RichText::new(s(&x["ssid"])).strong(), RichText::new(if s(&x["device"]) == "radio0" { "2.4 GHz" } else { "5 GHz" }),
            RichText::new(s(&x["network"])), RichText::new(if s(&x["disabled"]) == "1" { "Off" } else { "On" }).color(if s(&x["disabled"]) == "1" { muted() } else { GOOD })])).collect();
        if rows.is_empty() { note(ui, "No extra SSID yet."); }
        if let Some(k) = table(ui, "ss", &["SSID", "Band", "Network / VLAN", "State"], &rows, &w.sel) { w.sel = Some(k); }
        if let Some(sel) = w.sel.clone() {
            ui.horizontal(|ui| {
                let on = list.iter().find(|(n, _)| *n == sel).map(|(_, x)| s(&x["disabled"]) != "1").unwrap_or(false);
                if ghost_btn(ui, if on { "Turn off" } else { "Turn on" }).clicked() { let sc = sel.clone(); app.job("w:Extra SSID", move |c| { set(c, "wireless", &sc, json!({ "disabled": if on { "1" } else { "0" } }))?; uci_apply(c) }); }
                if danger_btn(ui, "Remove").clicked() { let sc = sel.clone(); app.job("w:Extra SSID", move |c| { del(c, "wireless", &sc)?; uci_apply(c) }); w.sel = None; }
            });
        }
    });
    card(ui, "Add SSID", |ui| {
        let no: Vec<(String, String)> = nets.iter().map(|n| (n.clone(), n.clone())).collect();
        form_grid(ui, ("sa", w.id), |ui| {
            row_text(ui, w, "ssid", "Name", "KullaNet-IoT", false);
            row_combo(ui, w, "band", "Band", &opts(&[("both", "2.4 + 5 GHz"), ("radio0", "2.4 GHz"), ("radio1", "5 GHz")]));
            row_combo(ui, w, "net", "Network / VLAN", &no);
            row_combo(ui, w, "enc", "Encryption", &opts(ENC)); row_text(ui, w, "key", "Password", "", true); row_switch(ui, w, "iso", "Client isolation");
        });
        note(ui, "New VLANs are made in \"VLAN and Ports\".");
        if save_row(ui, "Add & Apply") {
            let (ssid, band, netw, enc, key, iso) = (fv(w, "ssid"), fv(w, "band"), fv(w, "net"), fv(w, "enc"), w.f.get("key").cloned().unwrap_or_default(), bv(w, "iso"));
            if ssid.is_empty() { app.say("Write the SSID name", false); return; }
            if !pw_ok(&enc, &key) { app.say("The password needs 8 to 63 characters", false); return; }
            let n = format!("{:x}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0));
            app.job("w:Extra SSID", move |c| {
                let radios: Vec<&str> = if band == "both" { vec!["radio0", "radio1"] } else { vec![band.as_str()] };
                for r in radios {
                    let mut x = json!({ "device": r, "mode": "ap", "network": netw, "ssid": ssid, "encryption": enc, "key": key, "isolate": if iso { "1" } else { "0" } });
                    if enc == "none" { x.as_object_mut().unwrap().remove("key"); }
                    add(c, "wireless", "wifi-iface", x, Some(&format!("kb_ssid_{n}_{}", &r[r.len() - 1..])))?;
                }
                uci_apply(c)
            });
        }
    });
}

// ---------------------------------------------------------------------------------------- Wi-Fi schedule -------
const DAYS: [(&str, &str, u8); 7] = [("mon", "Mon", 1), ("tue", "Tue", 2), ("wed", "Wed", 3), ("thu", "Thu", 4), ("fri", "Fri", 5), ("sat", "Sat", 6), ("sun", "Sun", 0)];
fn hhmm(v: &str) -> Option<(u32, u32)> { let (h, m) = v.split_once(':')?; let (h, m) = (h.parse().ok()?, m.parse().ok()?); if h < 24 && m < 60 && v.len() == 5 { Some((h, m)) } else { None } }
fn days_ui(ui: &mut egui::Ui, w: &mut Win) {
    ui.horizontal_wrapped(|ui| { for (k, l, _) in DAYS { ui.checkbox(w.b.entry(format!("d_{k}")).or_insert(false), l); } });
}
fn days_of(w: &Win) -> Vec<String> { DAYS.iter().filter(|(k, _, _)| bv(w, &format!("d_{k}"))).map(|(k, _, _)| k.to_string()).collect() }
fn dow(ds: &[String]) -> String { if ds.len() == 7 { "*".into() } else { DAYS.iter().filter(|d| ds.iter().any(|x| x == d.0)).map(|d| d.2.to_string()).collect::<Vec<_>>().join(",") } }
pub fn wsch(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:wsch", vec!["kullabox".into()]);
    app.want("cron", std::time::Duration::from_secs(3600), |c| c.call("kullabox", "cronGet", json!({})));
    let Some(Ok(v)) = app.get("cfg:wsch").cloned() else { ui.spinner(); return };
    let kb = v["kullabox"]["values"]["wsch"].clone();
    if !w.loaded {
        w.b.insert("on".into(), s(&kb["enabled"]) == "1");
        w.f.insert("off".into(), if s(&kb["off"]).is_empty() { "00:00".into() } else { s(&kb["off"]) });
        w.f.insert("onat".into(), if s(&kb["on"]).is_empty() { "06:00".into() } else { s(&kb["on"]) });
        let ds = as_list(&kb["days"]);
        for (k, _, _) in DAYS { w.b.insert(format!("d_{k}"), ds.is_empty() || ds.iter().any(|x| x == k)); }
        w.loaded = true;
    }
    let active = app.get("cron").and_then(|r| r.as_ref().ok()).map(|j| j["jobs"].get("wsch").is_some()).unwrap_or(false);
    let has = v["kullabox"]["values"].get("wsch").is_some();
    card(ui, "", |ui| {
        form_grid(ui, ("ws", w.id), |ui| {
            row_switch(ui, w, "on", "Enabled"); row_text(ui, w, "off", "Turn Wi-Fi off at", "HH:MM", false); row_text(ui, w, "onat", "Turn it on at", "HH:MM", false);
            label(ui, "Days"); days_ui(ui, w); ui.end_row();
        });
        pill(ui, if active { "The schedule is active" } else { "The schedule is not active" }, if active { GOOD } else { muted() });
        if save_row(ui, "Save & Apply") {
            let (Some((fh, fm)), Some((oh, om))) = (hhmm(&fv(w, "off")), hhmm(&fv(w, "onat"))) else { app.say("Time must be HH:MM", false); return };
            let ds = days_of(w);
            if ds.is_empty() { app.say("Pick the days", false); return; }
            let (on, off, onat) = (bv(w, "on"), fv(w, "off"), fv(w, "onat"));
            app.job("w:Wi-Fi schedule", move |c| {
                let kbm = get(c, "kullabox");
                let vals = json!({ "enabled": if on { "1" } else { "0" }, "off": off, "on": onat, "days": ds });
                if has || kbm.contains_key("wsch") { set(c, "kullabox", "wsch", vals)?; } else { add(c, "kullabox", "kullabox", vals, Some("wsch"))?; }
                uci_apply(c)?;
                let lines = if on { vec![format!("{fm} {fh} * * {} wifi down", dow(&ds)), format!("{om} {oh} * * * wifi up")] } else { vec![] };
                let r = c.call("kullabox", "cronSet", json!({ "name": "wsch", "lines": lines }))?;
                if r["result"].as_bool() == Some(false) { return Err(s(&r["error"])); }
                Ok(r)
            });
        }
    });
}

// ---------------------------------------------------------------------------------------- WPS ------------------
pub fn wps(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:wps", vec!["wireless".into()]);
    let Some(Ok(v)) = app.get("cfg:wps").cloned() else { ui.spinner(); return };
    let wl = v["wireless"]["values"].clone();
    if !w.loaded { w.b.insert("on".into(), ["default_radio0", "default_radio1"].iter().any(|x| s(&wl[x]["wps_pushbutton"]) == "1")); w.loaded = true; }
    card(ui, "", |ui| {
        form_grid(ui, ("wp", w.id), |ui| { row_switch(ui, w, "on", "WPS (push button)"); });
        note(ui, "Only with WPA2-PSK.");
        ui.horizontal(|ui| {
            ui.add_space(188.0);
            if primary_btn(ui, "Save & Apply").clicked() {
                let on = bv(w, "on");
                app.job("w:WPS", move |c| { for x in ["default_radio0", "default_radio1"] { set(c, "wireless", x, json!({ "wps_pushbutton": if on { "1" } else { "0" } }))?; } uci_apply(c) });
            }
            if ghost_btn(ui, "Start WPS pairing (2 min)").clicked() {
                app.job("w:WPS pairing", |c| { let r = c.call("kullabox", "wps", json!({}))?; if r["result"].as_bool() == Some(true) { Ok(r) } else { Err("WPS is not on for any Wi-Fi".into()) } });
                app.say("Press WPS on the device within 2 minutes", true);
            }
        });
    });
}

// ---------------------------------------------------------------------------------------- WireGuard ------------
fn wg_keys() -> (String, String) {
    let sk = x25519_dalek::StaticSecret::random_from_rng(rand_core::OsRng);
    let pk = x25519_dalek::PublicKey::from(&sk);
    let e = base64::engine::general_purpose::STANDARD;
    (e.encode(sk.to_bytes()), e.encode(pk.as_bytes()))
}
fn wg_pub(priv_b64: &str) -> Option<String> {
    let e = base64::engine::general_purpose::STANDARD;
    let b: [u8; 32] = e.decode(priv_b64.trim()).ok()?.try_into().ok()?;
    Some(e.encode(x25519_dalek::PublicKey::from(&x25519_dalek::StaticSecret::from(b)).as_bytes()))
}
pub fn wireguard(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:vpn", vec!["network".into(), "firewall".into()]);
    app.want("wanip", std::time::Duration::from_secs(600), |c| Ok(json!(wan_ip(c))));
    let Some(Ok(v)) = app.get("cfg:vpn").cloned() else { ui.spinner(); return };
    let net = v["network"]["values"].as_object().cloned().unwrap_or_default();
    let fw = v["firewall"]["values"].as_object().cloned().unwrap_or_default();
    let wg0 = net.get("wg0").cloned().unwrap_or(Value::Null);
    let peers = by_type(&net, "wireguard_wg0");
    let kill_on = by_type(&fw, "forwarding").into_iter().any(|(_, x)| s(&x["src"]) == "lan" && s(&x["dest"]) == "wan" && s(&x["enabled"]) == "0");
    if !w.loaded {
        w.b.insert("on".into(), !wg0.is_null() && s(&wg0["disabled"]) != "1");
        w.f.insert("port".into(), if s(&wg0["listen_port"]).is_empty() { "51820".into() } else { s(&wg0["listen_port"]) });
        w.f.insert("ip".into(), as_list(&wg0["addresses"]).first().map(|a| a.split('/').next().unwrap_or("").to_string()).unwrap_or_else(|| "10.10.10.1".into()));
        let wgc = net.get("wgc").cloned().unwrap_or(Value::Null);
        w.b.insert("con".into(), !wgc.is_null() && s(&wgc["disabled"]) != "1");
        w.f.insert("caddr".into(), as_list(&wgc["addresses"]).first().cloned().unwrap_or_default());
        if let Some((_, p)) = by_type(&net, "wireguard_wgc").into_iter().next() {
            w.f.insert("cpub".into(), s(&p["public_key"]));
            let (eh, ep) = (s(&p["endpoint_host"]), s(&p["endpoint_port"]));
            w.f.insert("cep".into(), if eh.is_empty() { String::new() } else if ep.is_empty() { eh } else { format!("{eh}:{ep}") });
            w.b.insert("call".into(), s(&p["route_allowed_ips"]) != "0");
        } else { w.b.insert("call".into(), true); }
        w.b.insert("ckill".into(), kill_on);
        if let Some(Ok(ip)) = app.get("wanip") { w.f.insert("ep".into(), s(ip)); }
        w.loaded = true;
    }
    ui.columns(2, |cols| {
        card(&mut cols[0], "WireGuard server", |ui| {
            form_grid(ui, ("wgs", w.id), |ui| { row_switch(ui, w, "on", "Enabled"); row_text(ui, w, "port", "Port", "51820", false); row_text(ui, w, "ip", "VPN address", "10.10.10.1", false); });
            if save_row(ui, "Save & Apply") {
                let (on, port, ip) = (bv(w, "on"), fv(w, "port"), fv(w, "ip"));
                if !ip4(&ip) { app.say("Invalid VPN address", false); return; }
                if !port.parse::<u16>().map(|p| p > 0).unwrap_or(false) { app.say("The port must be 1 to 65535", false); return; }
                let has = !wg0.is_null();
                app.job("w:WireGuard server", move |c| {
                    if !has { let (k, _) = wg_keys(); add(c, "network", "interface", json!({ "proto": "wireguard", "private_key": k }), Some("wg0"))?; }
                    set(c, "network", "wg0", json!({ "listen_port": port, "addresses": [format!("{ip}/24")], "disabled": if on { "0" } else { "1" } }))?;
                    let fw = get(c, "firewall");
                    if let Some((n, z)) = by_type(&fw, "zone").into_iter().find(|(_, z)| s(&z["name"]) == "lan") {
                        let mut l = as_list(&z["network"]);
                        if !l.iter().any(|x| x == "wg0") { l.push("wg0".into()); set(c, "firewall", &n, json!({ "network": l }))?; }
                    }
                    fw_rule(c, "KB-WireGuard", &["udp"], &port, on)?;
                    uci_apply(c)
                });
            }
            ui.add_space(8.0);
            ui.label(RichText::new("Clients").strong());
            let rows: Vec<(String, Vec<RichText>)> = peers.iter().map(|(n, p)| (n.clone(), vec![RichText::new(s(&p["description"])).strong(), RichText::new(as_list(&p["allowed_ips"]).first().cloned().unwrap_or_default())])).collect();
            if rows.is_empty() { note(ui, "No client yet."); }
            if let Some(k) = table(ui, "wgp", &["Name", "IP"], &rows, &w.sel) { w.sel = Some(k); }
            if let Some(sel) = w.sel.clone() { if danger_btn(ui, "Remove client").clicked() { app.job("w:WireGuard client", move |c| { del(c, "network", &sel)?; uci_apply(c) }); w.sel = None; } }
            form_grid(ui, ("wga", w.id), |ui| { row_text(ui, w, "pn", "Name", "Phone", false); row_text(ui, w, "ep", "Public IP or DDNS", "", false); });
            if save_row(ui, "Add client") {
                let (name, ep) = (fv(w, "pn"), fv(w, "ep"));
                if ep.is_empty() { app.say("Write the public IP or the domain", false); return; }
                let Some(spub) = wg_pub(&s(&wg0["private_key"])) else { app.say("Turn the server on and save it first", false); return };
                let sip = fv(w, "ip");
                let used: Vec<u32> = peers.iter().filter_map(|(_, p)| as_list(&p["allowed_ips"]).first().and_then(|a| a.split('/').next()?.rsplit('.').next()?.parse().ok())).collect();
                let mut n = 2; while used.contains(&n) { n += 1; }
                let base = sip.rsplitn(2, '.').nth(1).unwrap_or("10.10.10").to_string();
                let (k, pubk) = wg_keys();
                let port = fv(w, "port");
                let conf = format!("[Interface]\nPrivateKey = {k}\nAddress = {base}.{n}/24\nDNS = {sip}\n\n[Peer]\nPublicKey = {spub}\nEndpoint = {ep}:{port}\nAllowedIPs = 0.0.0.0/0\nPersistentKeepalive = 25\n");
                let desc = if name.is_empty() { format!("client-{n}") } else { name };
                w.f.insert("conf".into(), conf.clone());
                w.f.insert("confpath".into(), save_download(&format!("{desc}.conf"), &conf));
                app.job("w:WireGuard client", move |c| { add(c, "network", "wireguard_wg0", json!({ "description": desc, "public_key": pubk, "allowed_ips": [format!("{base}.{n}/32")] }), None)?; uci_apply(c) });
            }
            if let Some(conf) = w.f.get("conf").cloned().filter(|x| !x.is_empty()) {
                ui.add_space(6.0);
                note(ui, &format!("Saved to {} . Keep it now: the client's private key is not kept on the router. Import it in the WireGuard app.", w.f.get("confpath").cloned().unwrap_or_default()));
                ui.add(egui::Label::new(RichText::new(conf.clone()).monospace().size(12.0)));
                if ghost_btn(ui, "Copy").clicked() { ui.ctx().copy_text(conf); }
            }
        });
        card(&mut cols[1], "WireGuard client", |ui| {
            form_grid(ui, ("wgc", w.id), |ui| {
                row_switch(ui, w, "con", "Enabled"); row_text(ui, w, "cpriv", "Private key", "empty = keep the old one", true); row_text(ui, w, "caddr", "Address", "10.8.0.2/32", false);
                row_text(ui, w, "cpub", "Server public key", "", false); row_text(ui, w, "cep", "Server", "vpn.example.com:51820", false);
                row_switch(ui, w, "call", "All traffic through the VPN"); row_switch(ui, w, "ckill", "VPN kill switch");
            });
            note(ui, "Kill switch: when the VPN goes down, the LAN devices stay without Internet instead of going out without the VPN.");
            if save_row(ui, "Save & Apply") {
                let (on, mut pk, addr, pubk, ep, all, kill) = (bv(w, "con"), fv(w, "cpriv"), fv(w, "caddr"), fv(w, "cpub"), fv(w, "cep"), bv(w, "call"), bv(w, "ckill"));
                if pk.is_empty() { pk = s(&net.get("wgc").cloned().unwrap_or(Value::Null)["private_key"]); }
                if pk.is_empty() || addr.is_empty() || pubk.is_empty() || ep.is_empty() { app.say("Fill in all the client fields", false); return; }
                app.job("w:WireGuard client", move |c| {
                    let net = get(c, "network");
                    upsert(c, &net, "network", "wgc", "interface", json!({ "proto": "wireguard", "private_key": pk, "addresses": [addr], "disabled": if on { "0" } else { "1" } }))?;
                    for (n, _) in by_type(&net, "wireguard_wgc") { del(c, "network", &n)?; }
                    let (host, port) = ep.split_once(':').map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or((ep.clone(), "51820".into()));
                    add(c, "network", "wireguard_wgc", json!({ "public_key": pubk, "endpoint_host": host, "endpoint_port": port, "allowed_ips": ["0.0.0.0/0"], "route_allowed_ips": if all { "1" } else { "0" }, "persistent_keepalive": "25" }), None)?;
                    vpn_zone(c, "wgc", Some(kill))?;
                    uci_apply(c)
                });
            }
        });
    });
}

// ---------------------------------------------------------------------------------------- VPN servers ----------
pub fn vpnsrv(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:vpnsrv", vec!["openvpn".into(), "pptpd".into()]);
    app.want("ovc", std::time::Duration::from_secs(3600), |c| {
        let oc = c.call("kullabox", "ovpnClients", json!({})).unwrap_or(Value::Null);
        let l2 = c.call("kullabox", "l2tpGet", json!({})).unwrap_or(Value::Null);
        Ok(json!({ "oc": oc, "l2": l2, "wan": wan_ip(c) }))
    });
    let (Some(Ok(v)), Some(Ok(x))) = (app.get("cfg:vpnsrv").cloned(), app.get("ovc").cloned()) else { ui.spinner(); return };
    let os = v["openvpn"]["values"]["kbserver"].clone();
    let pp = v["pptpd"]["values"].as_object().cloned().unwrap_or_default();
    let pps = pp.get("pptpd").cloned().unwrap_or(Value::Null);
    let ppl = by_type(&pp, "login");
    let l2 = x["l2"].clone();
    if !w.loaded {
        w.b.insert("oon".into(), s(&os["enabled"]) == "1");
        w.f.insert("opr".into(), if s(&x["oc"]["proto"]).is_empty() { "udp".into() } else { s(&x["oc"]["proto"]) });
        w.f.insert("opt".into(), if s(&x["oc"]["port"]).is_empty() { "1194".into() } else { s(&x["oc"]["port"]) });
        w.f.insert("osn".into(), if s(&x["oc"]["subnet"]).is_empty() { "10.8.0.0".into() } else { s(&x["oc"]["subnet"]) });
        w.f.insert("oce".into(), s(&x["wan"]));
        w.b.insert("lon".into(), l2["on"].as_bool().unwrap_or(false));
        w.f.insert("llo".into(), if s(&l2["local"]).is_empty() { "10.9.0.1".into() } else { s(&l2["local"]) });
        w.f.insert("lra".into(), if s(&l2["range"]).is_empty() { "10.9.0.10-10.9.0.50".into() } else { s(&l2["range"]) });
        w.f.insert("lus".into(), l2["users"].as_array().map(|a| a.iter().map(|u| format!("{} ********", s(u))).collect::<Vec<_>>().join("\n")).unwrap_or_default());
        w.b.insert("pon".into(), s(&pps["enabled"]) == "1");
        w.f.insert("plo".into(), if s(&pps["localip"]).is_empty() { "10.7.0.1".into() } else { s(&pps["localip"]) });
        w.f.insert("pra".into(), if s(&pps["remoteip"]).is_empty() { "10.7.0.10-50".into() } else { s(&pps["remoteip"]) });
        w.f.insert("pus".into(), ppl.first().map(|(_, l)| s(&l["username"])).unwrap_or_default());
        w.loaded = true;
    }
    let zone = |c: &mut api::Client| -> Result<(), String> {
        let fw = get(c, "firewall");
        if let Some((n, z)) = by_type(&fw, "zone").into_iter().find(|(_, z)| s(&z["name"]) == "lan") {
            let mut d = as_list(&z["device"]);
            for x in ["tun-kb", "ppp+"] { if !d.iter().any(|y| y == x) { d.push(x.into()); } }
            set(c, "firewall", &n, json!({ "device": d }))?;
        }
        Ok(())
    };
    card(ui, "OpenVPN server", |ui| {
        form_grid(ui, ("os", w.id), |ui| {
            row_switch(ui, w, "oon", "Enabled"); row_combo(ui, w, "opr", "Protocol", &opts(&[("udp", "UDP"), ("tcp", "TCP")]));
            row_text(ui, w, "opt", "Port", "1194", false); row_text(ui, w, "osn", "VPN subnet", "10.8.0.0", false);
        });
        if save_row(ui, "Save & Apply") {
            let (on, proto, port, sn) = (bv(w, "oon"), fv(w, "opr"), fv(w, "opt"), fv(w, "osn"));
            let Ok(pn) = port.parse::<u16>() else { app.say("Invalid port", false); return };
            app.job("w:OpenVPN server", move |c| {
                let r = c.call("kullabox", "ovpnServer", json!({ "on": on, "port": pn, "proto": proto, "subnet": sn }))?;
                if r["result"].as_bool() != Some(true) { return Err(if s(&r["error"]).is_empty() { "OpenVPN did not start".into() } else { s(&r["error"]) }); }
                fw_rule(c, "KB-OpenVPN", &[proto.as_str()], &port, on)?; zone(c)?; uci_apply(c)
            });
        }
        ui.label(RichText::new("Clients").strong());
        let cl: Vec<String> = x["oc"]["clients"].as_array().map(|a| a.iter().map(s).collect()).unwrap_or_default();
        let rows: Vec<(String, Vec<RichText>)> = cl.iter().map(|n| (n.clone(), vec![RichText::new(n).strong()])).collect();
        if rows.is_empty() { note(ui, "No client yet."); }
        if let Some(k) = table(ui, "ovc", &["Name"], &rows, &w.sel) { w.sel = Some(k); }
        if let Some(sel) = w.sel.clone() { if danger_btn(ui, "Remove client").clicked() { app.data.remove("ovc"); app.job("w:OpenVPN client", move |c| c.call("kullabox", "ovpnRemove", json!({ "name": sel }))); w.sel = None; } }
        form_grid(ui, ("oa", w.id), |ui| { row_text(ui, w, "ocn", "Name", "Laptop", false); row_text(ui, w, "oce", "Public IP or DDNS", "", false); });
        if save_row(ui, "Add client (.ovpn)") {
            let (n, e) = (fv(w, "ocn"), fv(w, "oce"));
            if n.is_empty() || e.is_empty() { app.say("Write the name and the address", false); return; }
            app.data.remove("ovc");
            app.job("ovadd", move |c| {
                let r = c.call("kullabox", "ovpnClient", json!({ "name": n, "endpoint": e }))?;
                if r["result"].as_bool() != Some(true) { return Err(if s(&r["error"]).is_empty() { "The client was not made".into() } else { s(&r["error"]) }); }
                Ok(json!(save_download(&format!("{n}.ovpn"), &s(&r["ovpn"]))))
            });
        }
        match app.get("ovadd") { Some(Ok(p)) => { ui.colored_label(GOOD, format!("Saved: {}", s(p))); } Some(Err(e)) => err(ui, e), None => {} }
        note(ui, "No CA: every client has its own certificate, known by its SHA-256 fingerprint (OpenVPN 2.6). The .ovpn file is given once; the key is not kept on the router.");
    });
    ui.columns(2, |cols| {
        card(&mut cols[0], "L2TP server", |ui| {
            form_grid(ui, ("l2", w.id), |ui| {
                row_switch(ui, w, "lon", "Enabled"); row_text(ui, w, "llo", "Server address", "10.9.0.1", false); row_text(ui, w, "lra", "Addresses for clients", "10.9.0.10-10.9.0.50", false);
                label(ui, "Users"); ui.add(egui::TextEdit::multiline(w.f.entry("lus".into()).or_default()).hint_text("name password (one per line)").desired_rows(3).desired_width(280.0)); ui.end_row();
            });
            note(ui, "No IPsec: iPhone and new Windows need L2TP/IPsec; for them use WireGuard or OpenVPN.");
            if save_row(ui, "Save & Apply") {
                let (on, local, ra, us) = (bv(w, "lon"), fv(w, "llo"), fv(w, "lra"), w.f.get("lus").cloned().unwrap_or_default());
                let (st, en) = ra.split_once('-').map(|(a, b)| (a.trim().to_string(), b.trim().to_string())).unwrap_or_default();
                let users: Vec<Value> = us.lines().filter_map(|l| { let p: Vec<&str> = l.split_whitespace().collect(); (p.len() >= 2 && p[1] != "********").then(|| json!({ "user": p[0], "pass": p[1] })) }).collect();
                if us.contains("********") && users.is_empty() { app.say("Write the users' passwords again", false); return; }
                app.job("w:L2TP server", move |c| {
                    let r = c.call("kullabox", "l2tpServer", json!({ "on": on, "local": local, "start": st, "end": en, "users": users }))?;
                    if r["result"].as_bool() != Some(true) { return Err(if s(&r["error"]).is_empty() { "L2TP was not saved".into() } else { s(&r["error"]) }); }
                    fw_rule(c, "KB-L2TP", &["udp"], "1701", on)?; zone(c)?; uci_apply(c)
                });
            }
        });
        card(&mut cols[1], "PPTP server", |ui| {
            form_grid(ui, ("pp", w.id), |ui| {
                row_switch(ui, w, "pon", "Enabled"); row_text(ui, w, "plo", "Server address", "10.7.0.1", false); row_text(ui, w, "pra", "Addresses for clients", "10.7.0.10-50", false);
                row_text(ui, w, "pus", "User", "", false); row_text(ui, w, "pps", "Password", "", true);
            });
            note(ui, "PPTP is not secure; use it only for old devices.");
            if save_row(ui, "Save & Apply") {
                let (on, lo, ra, u, pw) = (bv(w, "pon"), fv(w, "plo"), fv(w, "pra"), fv(w, "pus"), w.f.get("pps").cloned().unwrap_or_default());
                if !pw.is_empty() && !(8..=64).contains(&pw.len()) { app.say("Password: 8 to 64 characters", false); return; }
                app.job("w:PPTP server", move |c| {
                    let pp = get(c, "pptpd");
                    upsert(c, &pp, "pptpd", "pptpd", "service", json!({ "enabled": if on { "1" } else { "0" }, "localip": lo, "remoteip": ra }))?;
                    if !u.is_empty() && !pw.is_empty() { for (n, _) in by_type(&pp, "login") { del(c, "pptpd", &n)?; } add(c, "pptpd", "login", json!({ "username": u, "password": pw }), None)?; }
                    fw_rule(c, "KB-PPTP", &["tcp"], "1723", on)?; zone(c)?; uci_apply(c)
                });
            }
        });
    });
}

// ---------------------------------------------------------------------------------------- VPN clients ----------
pub fn vpn2(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:vpn2", vec!["network".into(), "openvpn".into()]);
    let Some(Ok(v)) = app.get("cfg:vpn2").cloned() else { ui.spinner(); return };
    let vc = v["network"]["values"]["vpnc"].clone();
    let ov_on = s(&v["openvpn"]["values"]["kullabox"]["enabled"]) == "1";
    if !w.loaded {
        w.b.insert("ve".into(), !vc.is_null() && s(&vc["disabled"]) != "1");
        w.f.insert("vt".into(), if s(&vc["proto"]).is_empty() { "l2tp".into() } else { s(&vc["proto"]) });
        w.f.insert("vs".into(), s(&vc["server"])); w.f.insert("vu".into(), s(&vc["username"]));
        w.loaded = true;
    }
    ui.columns(2, |cols| {
        card(&mut cols[0], "L2TP / PPTP client", |ui| {
            form_grid(ui, ("vc", w.id), |ui| {
                row_switch(ui, w, "ve", "Enabled"); row_combo(ui, w, "vt", "Type", &opts(&[("l2tp", "L2TP"), ("pptp", "PPTP")]));
                row_text(ui, w, "vs", "Server", "vpn.example.com", false); row_text(ui, w, "vu", "User", "", false); row_text(ui, w, "vp", "Password", "empty = keep", true);
            });
            if save_row(ui, "Save & Apply") {
                let (on, proto, server, user, pw) = (bv(w, "ve"), fv(w, "vt"), fv(w, "vs"), fv(w, "vu"), w.f.get("vp").cloned().unwrap_or_default());
                if on && (server.is_empty() || user.is_empty()) { app.say("Fill in the server and the user", false); return; }
                app.job("w:VPN client", move |c| {
                    let net = get(c, "network");
                    let mut val = json!({ "proto": proto, "server": server, "username": user, "disabled": if on { "0" } else { "1" }, "defaultroute": "0", "peerdns": "0" });
                    if !pw.is_empty() { val["password"] = json!(pw); }
                    upsert(c, &net, "network", "vpnc", "interface", val)?;
                    vpn_zone(c, "vpnc", None)?;
                    uci_apply(c)
                });
            }
        });
        card(&mut cols[1], "OpenVPN client", |ui| {
            pill(ui, if ov_on { "On" } else { "Off" }, if ov_on { GOOD } else { muted() });
            note(ui, "Paste the .ovpn file from your VPN provider:");
            ui.add(egui::TextEdit::multiline(w.f.entry("ovpn".into()).or_default()).font(egui::TextStyle::Monospace).desired_rows(8).desired_width(f32::INFINITY));
            ui.horizontal(|ui| {
                if primary_btn(ui, "Upload & turn on").clicked() {
                    let t = w.f.get("ovpn").cloned().unwrap_or_default();
                    if !t.contains("remote") { app.say("Paste the content of the .ovpn file", false); return; }
                    let ov = v["openvpn"]["values"].as_object().cloned().unwrap_or_default();
                    app.job("w:OpenVPN client", move |c| {
                        let r = c.call("kullabox", "term", json!({ "cmd": format!("mkdir -p /etc/openvpn; cat > /etc/openvpn/kullabox.ovpn <<'KBEOF'\n{}\nKBEOF", t.trim_end()), "cwd": "/root" }))?;
                        if r["code"].as_i64().unwrap_or(0) != 0 { return Err(s(&r["output"])); }
                        upsert(c, &ov, "openvpn", "kullabox", "openvpn", json!({ "enabled": "1", "config": "/etc/openvpn/kullabox.ovpn" }))?;
                        uci_apply(c)
                    });
                }
                if ghost_btn(ui, "Turn off").clicked() { app.job("w:OpenVPN client", |c| { set(c, "openvpn", "kullabox", json!({ "enabled": "0" }))?; uci_apply(c) }); }
            });
        });
    });
}

// ---------------------------------------------------------------------------------------- ZeroTier -------------
pub fn zerotier(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:zt", vec!["zerotier".into()]);
    app.want("ztinfo", std::time::Duration::from_secs(10), |c| Ok(c.call("kullabox", "zerotier", json!({})).unwrap_or(Value::Null)));
    let Some(Ok(v)) = app.get("cfg:zt").cloned() else { ui.spinner(); return };
    let zt = v["zerotier"]["values"].as_object().cloned().unwrap_or_default();
    let nets = by_type(&zt, "network");
    if !w.loaded {
        w.b.insert("on".into(), s(&zt.get("global").cloned().unwrap_or(Value::Null)["enabled"]) == "1");
        w.f.insert("id".into(), nets.first().map(|(_, n)| s(&n["id"])).unwrap_or_default());
        w.loaded = true;
    }
    card(ui, "", |ui| {
        form_grid(ui, ("zt", w.id), |ui| { row_switch(ui, w, "on", "Enabled"); row_text(ui, w, "id", "Network ID", "16 digits from my.zerotier.com", false); });
        if save_row(ui, "Save & Apply") {
            let (on, id) = (bv(w, "on"), fv(w, "id").to_lowercase());
            if !id.is_empty() && !(id.len() == 16 && id.chars().all(|c| c.is_ascii_hexdigit())) { app.say("The Network ID has 16 hex digits", false); return; }
            app.job("w:ZeroTier", move |c| {
                let zt = get(c, "zerotier");
                upsert(c, &zt, "zerotier", "global", "zerotier", json!({ "enabled": if on { "1" } else { "0" } }))?;
                for (n, _) in by_type(&zt, "network") { del(c, "zerotier", &n)?; }
                if !id.is_empty() { add(c, "zerotier", "network", json!({ "id": id, "allow_managed": "1" }), Some("kb"))?; }
                uci_apply(c)
            });
        }
        ui.add_space(6.0);
        ui.label(RichText::new("Status").strong());
        let info = app.get("ztinfo").and_then(|r| r.as_ref().ok()).map(|i| [s(&i["info"]), s(&i["networks"])].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join("\n")).unwrap_or_default();
        ui.label(RichText::new(if info.is_empty() { "Not running.".into() } else { info }).monospace().size(12.5));
        note(ui, "After it joins, approve the device at my.zerotier.com.");
    });
}

// ---------------------------------------------------------------------------------------- IPSec ----------------
pub fn ipsec(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:ipsec", vec!["ipsec".into()]);
    let Some(Ok(v)) = app.get("cfg:ipsec").cloned() else { ui.spinner(); return };
    let c0 = v["ipsec"]["values"].as_object().cloned().unwrap_or_default();
    let r = c0.get("kbsite").cloned().unwrap_or(Value::Null);
    let t = c0.get("kbnet").cloned().unwrap_or(Value::Null);
    if !w.loaded {
        w.b.insert("on".into(), s(&r["enabled"]) == "1");
        w.f.insert("gw".into(), s(&r["gateway"]));
        w.f.insert("ln".into(), as_list(&t["local_subnet"]).first().cloned().unwrap_or_default());
        w.f.insert("rn".into(), as_list(&t["remote_subnet"]).first().cloned().unwrap_or_default());
        w.f.insert("dpd".into(), if s(&r["dpdaction"]).is_empty() { "restart".into() } else { s(&r["dpdaction"]) });
        w.loaded = true;
    }
    card(ui, "IPSec (site-to-site)", |ui| {
        form_grid(ui, ("ip", w.id), |ui| {
            row_switch(ui, w, "on", "Enabled"); row_text(ui, w, "gw", "Remote gateway", "vpn.example.com", false);
            row_text(ui, w, "ln", "Local subnet", "192.168.10.0/24", false); row_text(ui, w, "rn", "Remote subnet", "192.168.20.0/24", false);
            row_text(ui, w, "psk", "Pre-shared key (PSK)", "empty = keep the old one", true);
            row_combo(ui, w, "dpd", "Dead Peer Detection", &opts(&[("restart", "Restart"), ("hold", "Hold"), ("clear", "Clear")]));
        });
        note(ui, "IKEv2, AES-256, SHA-256, DH group 14. The other side needs the same.");
        if save_row(ui, "Save & Apply") {
            let (on, gw, ln, rn, pk, dpd) = (bv(w, "on"), fv(w, "gw"), fv(w, "ln"), fv(w, "rn"), w.f.get("psk").cloned().unwrap_or_default(), fv(w, "dpd"));
            if on && (gw.is_empty() || !ln.contains('/') || !rn.contains('/')) { app.say("Fill in the gateway and the subnets (a.b.c.0/24)", false); return; }
            if on && s(&r["pre_shared_key"]).is_empty() && pk.len() < 8 { app.say("The PSK needs at least 8 characters", false); return; }
            app.job("w:IPSec", move |c| {
                let m = get(c, "ipsec");
                if !m.contains_key("globals") { add(c, "ipsec", "ipsec", json!({ "debug": "0" }), Some("globals"))?; }
                upsert(c, &m, "ipsec", "kbprop", "crypto_proposal", json!({ "encryption_algorithm": "aes256", "hash_algorithm": "sha256", "dh_group": "modp2048" }))?;
                upsert(c, &m, "ipsec", "kbnet", "tunnel", json!({ "local_subnet": [ln], "remote_subnet": [rn], "crypto_proposal": ["kbprop"], "mode": "start" }))?;
                let mut rv = json!({ "enabled": if on { "1" } else { "0" }, "gateway": gw, "authentication_method": "psk", "tunnel": ["kbnet"], "crypto_proposal": ["kbprop"], "keyexchange": "ikev2", "dpdaction": dpd, "dpddelay": "30s" });
                if !pk.is_empty() { rv["pre_shared_key"] = json!(pk); }
                upsert(c, &m, "ipsec", "kbsite", "remote", rv)?;
                fw_rule(c, "KB-IPSec-IKE", &["udp"], "500 4500", on)?;
                fw_rule(c, "KB-IPSec-ESP", &["esp"], "", on)?;
                uci_apply(c)
            });
        }
    });
}

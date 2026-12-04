//! Advanced Settings > Network pages: VLAN and Ports, LAN/WAN switch, LAN, IPv6, IGMP, IPTV/VLAN, QoS, Internet
//! Check and TTL. The same uci changes as the web page; the risky ones (they can cut the way to the router) are
//! applied with rollback and confirmed, so a mistake undoes itself after 90 s, as on the web.
use crate::pages::{ip4, load_configs, sections_of, uci_apply};
use crate::ui::*;
use crate::{api, App, Win};
use eframe::egui::{self, CornerRadius, RichText};
use serde_json::{json, Map, Value};

fn get(c: &mut api::Client, cfg: &str) -> Map<String, Value> {
    c.call("uci", "get", json!({ "config": cfg })).ok().and_then(|v| v["values"].as_object().cloned()).unwrap_or_default()
}
fn by_type(m: &Map<String, Value>, t: &str) -> Vec<(String, Value)> { sections_of(m, t).into_iter().map(|(n, v)| (n.clone(), v.clone())).collect() }
fn set(c: &mut api::Client, cfg: &str, sec: &str, vals: Value) -> Result<(), String> { c.call("uci", "set", json!({ "config": cfg, "section": sec, "values": vals })).map(|_| ()) }
fn del(c: &mut api::Client, cfg: &str, sec: &str) -> Result<(), String> { c.call("uci", "delete", json!({ "config": cfg, "section": sec })).map(|_| ()) }
fn add(c: &mut api::Client, cfg: &str, typ: &str, vals: Value, name: Option<&str>) -> Result<(), String> {
    match name {
        Some(n) => { c.call("uci", "add", json!({ "config": cfg, "type": typ, "name": n }))?; set(c, cfg, n, vals) }
        None => c.call("uci", "add", json!({ "config": cfg, "type": typ, "values": vals })).map(|_| ()),
    }
}
fn as_list(v: &Value) -> Vec<String> { match v { Value::Array(a) => a.iter().map(s).collect(), Value::String(x) if !x.is_empty() => x.split_whitespace().map(str::to_string).collect(), _ => vec![] } }
/// apply with rollback, then confirm once the router answers again; if it never does, the change undoes itself
pub fn apply_safe(c: &mut api::Client) -> Result<Value, String> {
    match c.call("uci", "apply", json!({ "rollback": true, "timeout": 90 })) { Ok(_) => {} Err(e) => return Err(e) }
    for _ in 0..20 {
        std::thread::sleep(std::time::Duration::from_secs(3));
        if c.call("uci", "confirm", json!({})).is_ok() { return Ok(json!({ "ok": true })); }
    }
    Err("The router did not answer; the change undoes itself".into())
}
/// a kullabox section (made the first time)
fn kb_set(c: &mut api::Client, name: &str, vals: Value) -> Result<(), String> {
    if get(c, "kullabox").contains_key(name) { set(c, "kullabox", name, vals) } else { add(c, "kullabox", "kullabox", vals, Some(name)) }
}

fn row_text(ui: &mut egui::Ui, w: &mut Win, k: &str, l: &str, hint: &str) { label(ui, l); text_in(ui, w.f.entry(k.into()).or_default(), hint, false); ui.end_row(); }
fn row_switch(ui: &mut egui::Ui, w: &mut Win, k: &str, l: &str) { label(ui, l); switch(ui, w.b.entry(k.into()).or_insert(false)); ui.end_row(); }
fn row_combo(ui: &mut egui::Ui, w: &mut Win, k: &str, l: &str, o: &[(&str, &str)]) {
    let o: Vec<(String, String)> = o.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    label(ui, l); combo(ui, (w.id, k), w.f.entry(k.into()).or_default(), &o); ui.end_row();
}
fn note(ui: &mut egui::Ui, t: &str) { ui.label(RichText::new(t).size(12.5).color(muted())); }
fn save_row(ui: &mut egui::Ui, t: &str) -> bool { let mut r = false; ui.horizontal(|ui| { ui.add_space(188.0); r = primary_btn(ui, t).clicked(); }); r }
fn fv(w: &Win, k: &str) -> String { w.f.get(k).cloned().unwrap_or_default().trim().to_string() }
fn bv(w: &Win, k: &str) -> bool { w.b.get(k).copied().unwrap_or(false) }
fn loaded(app: &App, key: &str) -> Option<Value> { app.get(key).and_then(|r| r.as_ref().ok()).cloned() }
const RT: [&str; 2] = ["router", "wisp"];

// ---------------------------------------------------------------------------------------- VLAN and Ports -------
const ETH: [(&str, &str); 4] = [("wan", "WAN"), ("lan1", "LAN 1"), ("lan2", "LAN 2"), ("lan3", "LAN 3")];
const WIFI: [(&str, &str); 2] = [("default_radio0", "Wi-Fi 2.4"), ("default_radio1", "Wi-Fi 5")];

pub fn vlan(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:vlan", vec!["network".into(), "wireless".into()]);
    app.want("vlanports", std::time::Duration::from_secs(5), |c| Ok(c.call("network.device", "status", json!({})).unwrap_or(Value::Null)));
    let Some(v) = loaded(app, "cfg:vlan") else { ui.spinner(); return };
    let net = v["network"]["values"].as_object().cloned().unwrap_or_default();
    let wl = v["wireless"]["values"].clone();
    let wan_locked = RT.contains(&app.mode.as_str());
    // the VLAN table lives in w.f as "v:<vid>" = name and "p:<vid>:<port>" = "u" | "t" | ""
    if !w.loaded {
        w.f.clear();
        let ifof = |dev: &str| sections_of(&net, "interface").into_iter().find(|(_, x)| s(&x["device"]) == dev).map(|(n, _)| n.clone());
        let mut vids = vec![];
        for (_, bv) in by_type(&net, "bridge-vlan").into_iter().filter(|(_, x)| s(&x["device"]) == "br-lan") {
            let vid = s(&bv["vlan"]);
            for p in as_list(&bv["ports"]) { let (n, f) = p.split_once(':').unwrap_or((&p, "")); w.f.insert(format!("p:{vid}:{n}"), if f.contains('t') { "t".into() } else { "u".into() }); }
            let itf = ifof(&format!("br-lan.{vid}"));
            for (sec, _) in WIFI { if let Some(i) = &itf { if as_list(&wl[sec]["network"]).contains(i) { w.f.insert(format!("p:{vid}:{sec}"), "u".into()); } } }
            w.f.insert(format!("v:{vid}"), itf.unwrap_or_default());
            vids.push(vid);
        }
        if vids.is_empty() {
            let br = by_type(&net, "device").into_iter().find(|(_, d)| s(&d["name"]) == "br-lan").map(|(_, d)| d).unwrap_or(Value::Null);
            for p in as_list(&br["ports"]) { w.f.insert(format!("p:1:{p}"), "u".into()); }
            for (sec, _) in WIFI { if as_list(&wl[sec]["network"]).iter().any(|x| x == "lan") { w.f.insert(format!("p:1:{sec}"), "u".into()); } }
            w.f.insert("v:1".into(), "lan".into());
        }
        w.loaded = true;
    }
    let mut vids: Vec<u32> = w.f.keys().filter_map(|k| k.strip_prefix("v:")?.parse().ok()).collect();
    vids.sort();
    let st = loaded(app, "vlanports").unwrap_or(Value::Null);
    card(ui, "Ports", |ui| {
        ui.horizontal(|ui| {
            for (p, l) in ETH {
                let up = st[p]["carrier"].as_bool().unwrap_or(false);
                egui::Frame::new().fill(if up { good_tint() } else { surface() }).corner_radius(CornerRadius::same(12))
                    .stroke(egui::Stroke::new(1.0_f32, if up { GOOD } else { line() })).inner_margin(egui::Margin::symmetric(14, 8)).show(ui, |ui| {
                        ui.set_width(80.0);
                        ui.label(RichText::new(l).strong());
                        ui.label(RichText::new(if up { s(&st[p]["speed"]).replace('F', " Mbps") } else { "–".into() }).size(12.0).color(muted()));
                    });
            }
        });
    });
    card(ui, "VLANs", |ui| {
        let all: Vec<(&str, &str)> = ETH.iter().chain(WIFI.iter()).cloned().collect();
        egui::Grid::new(("vg", w.id)).striped(true).spacing([10.0, 8.0]).show(ui, |ui| {
            ui.label(RichText::new("VLAN").strong().color(muted()));
            for (_, l) in &all { ui.label(RichText::new(*l).strong().color(muted())); }
            ui.end_row();
            for vid in &vids {
                ui.label(RichText::new(format!("{vid} · {}", w.f.get(&format!("v:{vid}")).cloned().unwrap_or_default())).strong());
                for (p, _) in &all {
                    if *p == "wan" && wan_locked { ui.label(RichText::new("internet").size(12.0).color(muted())); continue; }
                    let k = format!("p:{vid}:{p}");
                    let cur = w.f.get(&k).cloned().unwrap_or_default();
                    let (t, col) = match cur.as_str() { "u" => ("untagged", ORANGE_DK), "t" => ("tagged", BLUE), _ => ("–", muted()) };
                    if ui.add(egui::Button::new(RichText::new(t).color(col)).min_size(egui::vec2(86.0, 26.0))).clicked() {
                        let wifi = p.starts_with("default_radio");
                        let next = match cur.as_str() { "" => "u", "u" if !wifi => "t", _ => "" };
                        if next == "u" { for o in &vids { if o != vid { let ok = format!("p:{o}:{p}"); if w.f.get(&ok).map(|x| x == "u").unwrap_or(false) { w.f.insert(ok, String::new()); } } } }
                        w.f.insert(k, next.into());
                    }
                }
                ui.end_row();
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(w.f.entry("nid".into()).or_default()).hint_text("ID e.g. 30").desired_width(90.0));
            ui.add(egui::TextEdit::singleline(w.f.entry("nname".into()).or_default()).hint_text("Name").desired_width(160.0));
            if ghost_btn(ui, "Add VLAN").clicked() {
                let id: u32 = fv(w, "nid").parse().unwrap_or(0);
                if !(2..=4094).contains(&id) || vids.contains(&id) { app.say("Give an ID 2 to 4094 that does not exist", false); }
                else { w.f.insert(format!("v:{id}"), fv(w, "nname")); w.f.insert("nid".into(), String::new()); w.f.insert("nname".into(), String::new()); }
            }
        });
        note(ui, &format!("Click a cell: – > untagged > tagged. Wi-Fi can't be tagged.{} Applied with automatic undo after 90 s if the router can't be reached.",
            if wan_locked { " In router mode the WAN port is for the Internet and is not in a VLAN." } else { "" }));
        if primary_btn(ui, "Save & Apply").clicked() {
            let mut vl: Vec<(u32, String, Map<String, Value>)> = vec![];
            for vid in &vids {
                let mut p = Map::new();
                for (n, _) in ETH.iter().chain(WIFI.iter()) {
                    let x = w.f.get(&format!("p:{vid}:{n}")).cloned().unwrap_or_default();
                    if !x.is_empty() && !(wan_locked && *n == "wan") { p.insert(n.to_string(), json!(x)); }
                }
                if p.is_empty() { app.say(format!("VLAN {vid} has no port"), false); return; }
                vl.push((*vid, w.f.get(&format!("v:{vid}")).cloned().unwrap_or_default(), p));
            }
            for (n, _) in ETH { if vl.iter().filter(|v| v.2.get(n).map(|x| x == "u").unwrap_or(false)).count() > 1 { app.say(format!("{n} is untagged in more than one VLAN"), false); return; } }
            app.job("w:VLAN", move |c| {
                let net = get(c, "network");
                let used: Vec<&str> = ETH.iter().map(|e| e.0).filter(|n| vl.iter().any(|v| v.2.contains_key(*n))).collect();
                if let Some((bn, _)) = by_type(&net, "device").into_iter().find(|(_, d)| s(&d["name"]) == "br-lan") { set(c, "network", &bn, json!({ "ports": used, "vlan_filtering": "1" }))?; }
                for (n, _) in by_type(&net, "bridge-vlan").into_iter().filter(|(_, x)| s(&x["device"]) == "br-lan") { del(c, "network", &n)?; }
                let lan_vid = vl.iter().find(|v| v.1 == "lan").map(|v| v.0).unwrap_or(vl[0].0);
                for (vid, name, p) in &vl {
                    let ports: Vec<String> = ETH.iter().filter_map(|(n, _)| p.get(*n).map(|x| if s(x) == "u" { format!("{n}:u*") } else { format!("{n}:t") })).collect();
                    add(c, "network", "bridge-vlan", json!({ "device": "br-lan", "vlan": vid.to_string(), "ports": ports }), None)?;
                    let itf = if *vid == lan_vid { "lan".to_string() } else if !name.is_empty() && name != "lan" { name.chars().map(|ch| if ch.is_ascii_alphanumeric() || ch == '_' { ch.to_ascii_lowercase() } else { '_' }).collect() } else { format!("vlan{vid}") };
                    if net.contains_key(&itf) { set(c, "network", &itf, json!({ "device": format!("br-lan.{vid}") }))?; }
                    else { add(c, "network", "interface", json!({ "device": format!("br-lan.{vid}"), "proto": "none" }), Some(&itf))?; }
                    for (sec, _) in WIFI { if p.get(sec).map(|x| x == "u").unwrap_or(false) { set(c, "wireless", sec, json!({ "network": itf }))?; } }
                }
                apply_safe(c)
            });
        }
    });
}

// ---------------------------------------------------------------------------------------- LAN/WAN switch -------
pub fn lanwan(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:lanwan", vec!["network".into()]);
    let Some(v) = loaded(app, "cfg:lanwan") else { ui.spinner(); return };
    let net = v["network"]["values"].as_object().cloned().unwrap_or_default();
    let br = by_type(&net, "device").into_iter().find(|(_, d)| s(&d["name"]) == "br-lan");
    if !w.loaded { w.b.insert("lw".into(), br.as_ref().map(|(_, d)| as_list(&d["ports"]).iter().any(|p| p == "wan")).unwrap_or(false)); w.loaded = true; }
    card(ui, "", |ui| {
        form_grid(ui, ("lw", w.id), |ui| { row_switch(ui, w, "lw", "WAN port as LAN"); });
        note(ui, "E.g. in WISP, or when the Internet comes over Wi-Fi: the WAN port becomes a fourth LAN port.");
        if save_row(ui, "Save & Apply") {
            let Some((bn, d)) = br.clone() else { app.say("No LAN bridge found", false); return };
            let on = bv(w, "lw");
            let mut p: Vec<String> = as_list(&d["ports"]).into_iter().filter(|x| x != "wan").collect();
            if on { p.push("wan".into()); }
            app.job("w:LAN/WAN switch", move |c| { set(c, "network", &bn, json!({ "ports": p }))?; set(c, "network", "wan", json!({ "disabled": if on { "1" } else { "0" } }))?; apply_safe(c) });
        }
    });
}

// ---------------------------------------------------------------------------------------- LAN ------------------
fn pfx_to_mask(n: u32) -> String { let m: u32 = if n == 0 { 0 } else { u32::MAX << (32 - n.min(32)) }; format!("{}.{}.{}.{}", m >> 24, (m >> 16) & 255, (m >> 8) & 255, m & 255) }
fn mask_to_pfx(m: &str) -> u32 { m.split('.').filter_map(|o| o.parse::<u8>().ok()).map(|o| o.count_ones()).sum() }
pub fn lan(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:lan", vec!["network".into()]);
    let Some(v) = loaded(app, "cfg:lan") else { ui.spinner(); return };
    let l = v["network"]["values"]["lan"].clone();
    if !w.loaded {
        let a = as_list(&l["ipaddr"]).first().cloned().unwrap_or_default();
        let (ip, mask) = match a.split_once('/') { Some((i, n)) => (i.to_string(), pfx_to_mask(n.parse().unwrap_or(24))), None => (a, if s(&l["netmask"]).is_empty() { "255.255.255.0".into() } else { s(&l["netmask"]) }) };
        w.f.insert("ip".into(), ip); w.f.insert("mask".into(), mask);
        w.loaded = true;
    }
    let dhcp = s(&l["proto"]) == "dhcp";
    card(ui, "", |ui| {
        if dhcp { pill(ui, "In this mode the LAN address comes from the main router (DHCP)", WARN); }
        form_grid(ui, ("ln", w.id), |ui| { row_text(ui, w, "ip", "IP address", "192.168.10.1"); row_text(ui, w, "mask", "Netmask", "255.255.255.0"); });
        note(ui, "After the change, connect again to the new address; the change undoes itself after 90 s if it is not confirmed.");
        if save_row(ui, "Save & Apply") {
            let (ip, m) = (fv(w, "ip"), fv(w, "mask"));
            if !ip4(&ip) || !ip4(&m) { app.say("Invalid address or netmask", false); return; }
            let pfx = mask_to_pfx(&m);
            app.job("w:LAN", move |c| { set(c, "network", "lan", json!({ "ipaddr": [format!("{ip}/{pfx}")] }))?; let _ = c.call("uci", "delete", json!({ "config": "network", "section": "lan", "option": "netmask" })); apply_safe(c) });
        }
    });
}

// ---------------------------------------------------------------------------------------- IPv6 -----------------
pub fn ipv6(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:ipv6", vec!["network".into(), "dhcp".into()]);
    let Some(v) = loaded(app, "cfg:ipv6") else { ui.spinner(); return };
    let net = v["network"]["values"].clone();
    let (w6, l, k46) = (net["wan6"].clone(), v["dhcp"]["values"]["lan"].clone(), net["kb46"].clone());
    if !w.loaded {
        let mode = if s(&w6["disabled"]) == "1" { "off" } else if s(&w6["proto"]) == "static" { "static" } else if s(&l["ra"]) == "relay" { if s(&w6["kb_pass"]) == "1" { "pass" } else { "relay" } } else { "dynamic" };
        let m = match s(&k46["proto"]).as_str() { "464xlat" => "464xlat", "dslite" => "dslite", "map" => "map", _ => mode };
        w.f.insert("m".into(), m.into());
        w.f.insert("t".into(), s(&k46["peeraddr"]));
        w.f.insert("map".into(), if s(&k46["ipaddr"]).is_empty() { String::new() } else { format!("{}/{} {}/{}", s(&k46["ipaddr"]), s(&k46["ip4prefixlen"]), s(&k46["ip6prefix"]), s(&k46["ip6prefixlen"])) });
        w.f.insert("a".into(), as_list(&w6["ip6addr"]).first().cloned().unwrap_or_default());
        w.f.insert("g".into(), s(&w6["ip6gw"])); w.f.insert("p".into(), s(&w6["ip6prefix"]));
        w.loaded = true;
    }
    let has46 = !k46.is_null();
    let has_dh_wan6 = !v["dhcp"]["values"]["wan6"].is_null();
    card(ui, "", |ui| {
        form_grid(ui, ("v6", w.id), |ui| {
            row_combo(ui, w, "m", "Type", &[("dynamic", "Dynamic (SLAAC/DHCPv6)"), ("relay", "Relay"), ("pass", "Passthrough"), ("static", "Static"), ("464xlat", "464XLAT"), ("dslite", "DS-Lite"), ("map", "MAP-E"), ("off", "Off")]);
            row_text(ui, w, "t", "AFTR (DS-Lite) / BR (MAP-E)", "from the provider");
            row_text(ui, w, "map", "MAP-E: IPv4 / IPv6 prefix", "203.0.113.0/24 2001:db8::/32");
            row_text(ui, w, "a", "Address (static)", "2001:db8::2/64"); row_text(ui, w, "g", "Gateway (static)", "2001:db8::1"); row_text(ui, w, "p", "Prefix for the LAN (static)", "2001:db8:1::/56");
        });
        note(ui, "Dynamic: the router gets a prefix from the provider and shares it. Relay/Passthrough: the provider's IPv6 goes to the LAN. 464XLAT, DS-Lite, MAP-E: IPv4 over the provider's IPv6.");
        if save_row(ui, "Save & Apply") {
            let (m0, t, mp, a, g, p) = (fv(w, "m"), fv(w, "t"), fv(w, "map"), fv(w, "a"), fv(w, "g"), fv(w, "p"));
            if (m0 == "dslite" || m0 == "map") && t.is_empty() { app.say("Write the AFTR/BR address from the provider", false); return; }
            if m0 == "static" && (!a.contains('/') || g.is_empty()) { app.say("The IPv6 address and gateway are needed", false); return; }
            app.job("w:IPv6", move |c| {
                let mut m = m0.clone();
                let pass = m == "pass"; if pass { m = "relay".into(); }
                if ["464xlat", "dslite", "map"].contains(&m.as_str()) {
                    let v = match m.as_str() {
                        "464xlat" => json!({ "proto": "464xlat", "tunlink": "wan6" }),
                        "dslite" => json!({ "proto": "dslite", "tunlink": "wan6", "peeraddr": t }),
                        _ => { let mut it = mp.split_whitespace(); let (a4, b6) = (it.next().unwrap_or(""), it.next().unwrap_or("")); let (i4, l4) = a4.split_once('/').unwrap_or((a4, "")); let (i6, l6) = b6.split_once('/').unwrap_or((b6, ""));
                            json!({ "proto": "map", "type": "map-e", "tunlink": "wan6", "peeraddr": t, "ipaddr": i4, "ip4prefixlen": l4, "ip6prefix": i6, "ip6prefixlen": l6 }) }
                    };
                    if has46 { set(c, "network", "kb46", v)?; } else { add(c, "network", "interface", v, Some("kb46"))?; }
                    let fw = get(c, "firewall");
                    if let Some((n, z)) = by_type(&fw, "zone").into_iter().find(|(_, z)| s(&z["name"]) == "wan") { let mut l = as_list(&z["network"]); if !l.iter().any(|x| x == "kb46") { l.push("kb46".into()); set(c, "firewall", &n, json!({ "network": l }))?; } }
                    m = "dynamic".into();
                } else if has46 { del(c, "network", "kb46")?; }
                if m == "static" {
                    set(c, "network", "wan6", json!({ "disabled": "0", "proto": "static", "ip6addr": [a], "ip6gw": g }))?;
                    c.set_list("network", "wan6", "ip6prefix", &if p.is_empty() { vec![] } else { vec![p] })?;
                }
                else { set(c, "network", "wan6", json!({ "disabled": if m == "off" { "1" } else { "0" }, "proto": "dhcpv6", "kb_pass": if pass { "1" } else { "0" } }))?; }
                set(c, "dhcp", "lan", match m.as_str() { "relay" => json!({ "ra": "relay", "dhcpv6": "relay", "ndp": "relay" }), "off" => json!({ "ra": "disabled", "dhcpv6": "disabled" }), _ => json!({ "ra": "server", "dhcpv6": "server" }) })?;
                let rel = json!({ "interface": "wan6", "master": "1", "ra": "relay", "dhcpv6": "relay", "ndp": "relay" });
                if m == "relay" { if has_dh_wan6 { set(c, "dhcp", "wan6", rel)?; } else { add(c, "dhcp", "dhcp", rel, Some("wan6"))?; } } else if has_dh_wan6 { del(c, "dhcp", "wan6")?; }
                apply_safe(c)
            });
        }
    });
}

// ---------------------------------------------------------------------------------------- IGMP -----------------
pub fn igmp(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:igmp", vec!["network".into(), "igmpproxy".into()]);
    let Some(v) = loaded(app, "cfg:igmp") else { ui.spinner(); return };
    let net = v["network"]["values"].as_object().cloned().unwrap_or_default();
    let ip = v["igmpproxy"]["values"].as_object().cloned().unwrap_or_default();
    let br = by_type(&net, "device").into_iter().find(|(_, d)| s(&d["name"]) == "br-lan");
    if !w.loaded {
        let d = br.as_ref().map(|x| x.1.clone()).unwrap_or(Value::Null);
        w.b.insert("is".into(), s(&d["igmp_snooping"]) == "1");
        let px = by_type(&ip, "igmpproxy").into_iter().next();
        w.b.insert("ip".into(), px.as_ref().map(|(_, p)| s(&p["kb_on"]) != "0").unwrap_or(false) && !by_type(&ip, "phyint").is_empty());
        w.f.insert("iv".into(), s(&d["multicast_igmp_version"]));
        w.loaded = true;
    }
    card(ui, "", |ui| {
        form_grid(ui, ("ig", w.id), |ui| {
            row_switch(ui, w, "is", "IGMP snooping"); row_switch(ui, w, "ip", "IGMP proxy");
            row_combo(ui, w, "iv", "Version", &[("", "No limit"), ("2", "v2"), ("3", "v3")]);
        });
        note(ui, "Snooping: multicast (e.g. IPTV) goes only to the ports that ask for it. Proxy: the provider's multicast goes from the Internet to the LAN.");
        if save_row(ui, "Save & Apply") {
            let Some((bn, _)) = br.clone() else { app.say("No LAN bridge found", false); return };
            let (sn, px, ver) = (bv(w, "is"), bv(w, "ip"), fv(w, "iv"));
            let old: Vec<String> = ip.iter().filter(|(_, x)| ["phyint", "igmpproxy"].contains(&s(&x[".type"]).as_str())).map(|(n, _)| n.clone()).collect();
            app.job("w:IGMP", move |c| {
                let mut v = json!({ "igmp_snooping": if sn { "1" } else { "0" } });
                if !ver.is_empty() { v["multicast_igmp_version"] = json!(ver); }
                set(c, "network", &bn, v)?;
                for n in old { del(c, "igmpproxy", &n)?; }
                if px {
                    add(c, "igmpproxy", "igmpproxy", json!({ "quickleave": "1", "kb_on": "1" }), None)?;
                    add(c, "igmpproxy", "phyint", json!({ "network": "wan", "zone": "wan", "direction": "upstream", "altnet": ["0.0.0.0/0"] }), None)?;
                    add(c, "igmpproxy", "phyint", json!({ "network": "lan", "zone": "lan", "direction": "downstream" }), None)?;
                }
                uci_apply(c)
            });
        }
    });
}

// ---------------------------------------------------------------------------------------- IPTV/VLAN ------------
pub fn iptv(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:iptv", vec!["network".into()]);
    let Some(v) = loaded(app, "cfg:iptv") else { ui.spinner(); return };
    if !w.loaded {
        let dev = s(&v["network"]["values"]["wan"]["device"]);
        let vid = dev.strip_prefix("wan.").map(str::to_string);
        w.b.insert("ie".into(), vid.is_some()); w.f.insert("iv".into(), vid.unwrap_or_default());
        w.loaded = true;
    }
    card(ui, "", |ui| {
        form_grid(ui, ("it", w.id), |ui| { row_switch(ui, w, "ie", "Internet VLAN"); row_text(ui, w, "iv", "VLAN ID", "10"); });
        note(ui, "Some providers send the Internet with a VLAN (e.g. 10, 35). For IPTV ports use \"VLAN and Ports\".");
        if save_row(ui, "Save & Apply") {
            let on = bv(w, "ie");
            let vid: u32 = fv(w, "iv").parse().unwrap_or(0);
            if on && !(1..=4094).contains(&vid) { app.say("VLAN ID 1 to 4094", false); return; }
            let d = if on { format!("wan.{vid}") } else { "wan".into() };
            app.job("w:IPTV/VLAN", move |c| { set(c, "network", "wan", json!({ "device": d }))?; set(c, "network", "wan6", json!({ "device": d }))?; apply_safe(c) });
        }
    });
}

// ---------------------------------------------------------------------------------------- QoS ------------------
pub fn qos(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:qos", vec!["kullabox".into()]);
    let Some(v) = loaded(app, "cfg:qos") else { ui.spinner(); return };
    let list: Vec<Vec<String>> = as_list(&v["kullabox"]["values"]["qos"]["rules"]).into_iter().map(|x| x.split('|').map(str::to_string).collect()).collect();
    let save = |app: &mut App, l: Vec<Vec<String>>| {
        app.job("w:QoS", move |c| {
            let body: Vec<String> = l.iter().map(|x| { let (d, u) = (x[1].parse::<f64>().unwrap_or(0.0), x[2].parse::<f64>().unwrap_or(0.0));
                format!("\tip daddr {} limit rate over {} kbytes/second drop\n\tip saddr {} limit rate over {} kbytes/second drop", x[0], (d * 125.0).round(), x[0], (u * 125.0).round()) }).collect();
            let rules = if l.is_empty() { String::new() } else { format!("chain kb_qos {{\n\ttype filter hook forward priority filter - 5; policy accept;\n{}\n}}", body.join("\n")) };
            let r = c.call("kullabox", "nftSet", json!({ "name": "qos", "rules": rules }))?;
            if r["result"].as_bool() != Some(true) { return Err(s(&r["error"])); }
            if !get(c, "kullabox").contains_key("qos") { add(c, "kullabox", "kullabox", json!({}), Some("qos"))?; }
            let encoded: Vec<String> = l.iter().map(|x| x.join("|")).collect();
            c.set_list("kullabox", "qos", "rules", &encoded)?;
            uci_apply(c)
        });
    };
    card(ui, "Limits", |ui| {
        let rows: Vec<(String, Vec<RichText>)> = list.iter().enumerate().map(|(i, x)| (i.to_string(), vec![RichText::new(x[0].clone()).strong(),
            RichText::new(format!("{} Mbps", x.get(1).cloned().unwrap_or_default())), RichText::new(format!("{} Mbps", x.get(2).cloned().unwrap_or_default())), RichText::new(x.get(3).cloned().unwrap_or_default())])).collect();
        if rows.is_empty() { note(ui, "No limit yet."); }
        if let Some(k) = table(ui, "qos", &["Device IP", "Download", "Upload", "Comment"], &rows, &w.sel) { w.sel = Some(k); }
        if let Some(sel) = w.sel.clone() {
            if danger_btn(ui, "Remove").clicked() { let i: usize = sel.parse().unwrap_or(usize::MAX); save(app, list.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, x)| x.clone()).collect()); w.sel = None; }
        }
    });
    card(ui, "Add limit", |ui| {
        form_grid(ui, ("qa", w.id), |ui| {
            row_text(ui, w, "qi", "Device IP", "192.168.10.50"); row_text(ui, w, "qd", "Download (Mbps)", "20"); row_text(ui, w, "qu", "Upload (Mbps)", "5"); row_text(ui, w, "qc", "Comment", "TV");
        });
        note(ui, "Give the device a fixed IP in IP/MAC Binding.");
        if save_row(ui, "Add & Apply") {
            let (ip, d, u) = (fv(w, "qi"), fv(w, "qd").parse::<f64>().unwrap_or(0.0), fv(w, "qu").parse::<f64>().unwrap_or(0.0));
            if !ip4(&ip) { app.say("Invalid IP", false); return; }
            if !(d > 0.0 && u > 0.0) { app.say("The speeds must be above 0", false); return; }
            let mut l = list.clone();
            l.push(vec![ip, fv(w, "qd"), fv(w, "qu"), fv(w, "qc").replace('|', "")]);
            save(app, l);
        }
    });
}

// ---------------------------------------------------------------------------------------- Internet Check -------
pub fn online(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:online", vec!["kullabox".into()]);
    app.want("onlinelog", std::time::Duration::from_secs(30), |c| c.call("kullabox", "online", json!({})));
    let Some(v) = loaded(app, "cfg:online") else { ui.spinner(); return };
    let kb = v["kullabox"]["values"]["online"].clone();
    if !w.loaded {
        w.b.insert("on".into(), s(&kb["enabled"]) == "1");
        w.f.insert("h".into(), if s(&kb["host"]).is_empty() { "1.1.1.1".into() } else { s(&kb["host"]) });
        w.f.insert("p".into(), if s(&kb["period"]).is_empty() { "5".into() } else { s(&kb["period"]) });
        w.loaded = true;
    }
    card(ui, "", |ui| {
        form_grid(ui, ("on", w.id), |ui| { row_switch(ui, w, "on", "Enabled"); row_text(ui, w, "h", "Host", "1.1.1.1"); row_text(ui, w, "p", "Every (minutes)", "5"); });
        if save_row(ui, "Save & Apply") {
            let (on, h) = (bv(w, "on"), fv(w, "h"));
            let p = fv(w, "p").parse::<u32>().unwrap_or(5).clamp(1, 59);
            if h.is_empty() || !h.chars().all(|c| c.is_ascii_alphanumeric() || ".:-".contains(c)) { app.say("Invalid host", false); return; }
            app.job("w:Internet check", move |c| {
                kb_set(c, "online", json!({ "enabled": if on { "1" } else { "0" }, "host": h, "period": p.to_string() }))?;
                uci_apply(c)?;
                let r = c.call("kullabox", "cronSet", json!({ "name": "online", "lines": if on { vec![format!("*/{p} * * * * /usr/libexec/kullabox-online")] } else { vec![] } }))?;
                if r["result"].as_bool() == Some(false) { return Err(s(&r["error"])); }
                Ok(r)
            });
        }
        ui.add_space(6.0);
        ui.label(RichText::new("Latest results").strong());
        let log = loaded(app, "onlinelog").map(|l| s(&l["log"])).unwrap_or_default();
        let last: Vec<&str> = log.trim().lines().rev().take(10).collect::<Vec<_>>().into_iter().rev().collect();
        ui.label(RichText::new(if last.is_empty() { "None yet.".into() } else { last.join("\n") }).monospace().size(12.5));
    });
}

// ---------------------------------------------------------------------------------------- TTL ------------------
pub fn ttl(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:ttl", vec!["kullabox".into()]);
    let Some(v) = loaded(app, "cfg:ttl") else { ui.spinner(); return };
    let kb = v["kullabox"]["values"]["ttl"].clone();
    if !w.loaded {
        w.f.insert("m".into(), if s(&kb["mode"]).is_empty() { "off".into() } else { s(&kb["mode"]) });
        w.f.insert("v".into(), if s(&kb["value"]).is_empty() { "65".into() } else { s(&kb["value"]) });
        w.loaded = true;
    }
    card(ui, "", |ui| {
        form_grid(ui, ("tt", w.id), |ui| {
            row_combo(ui, w, "m", "TTL", &[("off", "Off"), ("extend", "Extend (+1)"), ("spoof", "Spoof LAN (64)"), ("custom", "Custom")]);
            row_text(ui, w, "v", "Value (Custom)", "65");
        });
        note(ui, "Sets the TTL of the packets going to the Internet (some providers count devices by TTL).");
        if save_row(ui, "Save & Apply") {
            let m = fv(w, "m");
            let val = fv(w, "v").parse::<u32>().unwrap_or(65).clamp(1, 255);
            let setx = match m.as_str() { "extend" => "ip ttl set ip ttl + 1".to_string(), "spoof" => "ip ttl set 64".into(), _ => format!("ip ttl set {val}") };
            let rules = if m == "off" { String::new() } else { format!("chain kb_ttl {{\n\ttype filter hook postrouting priority mangle; policy accept;\n\toifname \"wan\" {setx}\n}}") };
            app.job("w:TTL", move |c| {
                let r = c.call("kullabox", "nftSet", json!({ "name": "ttl", "rules": rules }))?;
                if r["result"].as_bool() != Some(true) { return Err(s(&r["error"])); }
                kb_set(c, "ttl", json!({ "mode": m, "value": val.to_string() }))?;
                uci_apply(c)
            });
        }
    });
}

//! Advanced Settings > Security and System pages: Firewall, Domain Filter, ALG, Backup / Restore,
//! Admin Account, Administration, System Time, Wake on LAN, Scheduled Reboot.
use crate::net::apply_safe;
use crate::pages::{ip4, is_mac, load_configs, sections_of, uci_apply};
use crate::ui::*;
use crate::{api, App, Win};
use eframe::egui::{self, CornerRadius, RichText, Stroke};
use serde_json::{json, Map, Value};

fn get(c: &mut api::Client, cfg: &str) -> Map<String, Value> {
    c.call("uci", "get", json!({ "config": cfg })).ok().and_then(|v| v["values"].as_object().cloned()).unwrap_or_default()
}
fn by_type(m: &Map<String, Value>, t: &str) -> Vec<(String, Value)> { sections_of(m, t).into_iter().map(|(n, v)| (n.clone(), v.clone())).collect() }
fn set(c: &mut api::Client, cfg: &str, sec: &str, vals: Value) -> Result<(), String> { c.call("uci", "set", json!({ "config": cfg, "section": sec, "values": vals })).map(|_| ()) }
fn del(c: &mut api::Client, cfg: &str, sec: &str) -> Result<(), String> { c.call("uci", "delete", json!({ "config": cfg, "section": sec })).map(|_| ()) }
fn kb_set(c: &mut api::Client, name: &str, vals: Value) -> Result<(), String> {
    if get(c, "kullabox").contains_key(name) { set(c, "kullabox", name, vals) }
    else { c.call("uci", "add", json!({ "config": "kullabox", "type": "kullabox", "name": name }))?; set(c, "kullabox", name, vals) }
}
fn as_list(v: &Value) -> Vec<String> { match v { Value::Array(a) => a.iter().map(s).collect(), Value::String(x) if !x.is_empty() => x.split_whitespace().map(str::to_string).collect(), _ => vec![] } }
fn row_switch(ui: &mut egui::Ui, w: &mut Win, k: &str, l: &str) { label(ui, l); switch(ui, w.b.entry(k.into()).or_insert(false)); ui.end_row(); }
fn row_text(ui: &mut egui::Ui, w: &mut Win, k: &str, l: &str, hint: &str) { label(ui, l); text_in(ui, w.f.entry(k.into()).or_default(), hint, false); ui.end_row(); }
fn note(ui: &mut egui::Ui, t: &str) { ui.label(RichText::new(t).size(12.5).color(muted())); }
fn save_row(ui: &mut egui::Ui, t: &str) -> bool { let mut r = false; ui.horizontal(|ui| { ui.add_space(188.0); r = primary_btn(ui, t).clicked(); }); r }
fn fv(w: &Win, k: &str) -> String { w.f.get(k).cloned().unwrap_or_default().trim().to_string() }
fn bv(w: &Win, k: &str) -> bool { w.b.get(k).copied().unwrap_or(false) }
fn loaded(app: &App, key: &str) -> Option<Value> { app.get(key).and_then(|r| r.as_ref().ok()).cloned() }

// ---------------------------------------------------------------------------------------- Firewall -------------
pub fn fw(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:fw", vec!["firewall".into()]);
    let Some(v) = loaded(app, "cfg:fw") else { ui.spinner(); return };
    let f = v["firewall"]["values"].as_object().cloned().unwrap_or_default();
    let d = by_type(&f, "defaults").into_iter().next();
    let ping = by_type(&f, "rule").into_iter().find(|(_, r)| s(&r["name"]) == "Allow-Ping");
    let wz = by_type(&f, "zone").into_iter().find(|(_, z)| s(&z["name"]) == "wan");
    if !w.loaded {
        w.b.insert("spi".into(), wz.as_ref().map(|(_, z)| s(&z["input"]) != "ACCEPT").unwrap_or(true));
        w.b.insert("syn".into(), d.as_ref().map(|(_, x)| s(&x["synflood_protect"]) != "0").unwrap_or(true));
        w.b.insert("ping".into(), ping.as_ref().map(|(_, r)| s(&r["enabled"]) != "0").unwrap_or(false));
        w.loaded = true;
    }
    card(ui, "", |ui| {
        form_grid(ui, ("fw", w.id), |ui| { row_switch(ui, w, "spi", "Firewall (SPI)"); row_switch(ui, w, "syn", "SYN flood protection"); row_switch(ui, w, "ping", "Answer ping from the Internet"); });
        note(ui, "SPI blocks connections from the Internet that nobody asked for.");
        if save_row(ui, "Save & Apply") {
            let (spi, syn, pg) = (bv(w, "spi"), bv(w, "syn"), bv(w, "ping"));
            let (dn, zn, pn) = (d.clone().map(|x| x.0), wz.clone().map(|x| x.0), ping.clone().map(|x| x.0));
            app.job("w:Firewall", move |c| {
                if let Some(n) = dn { set(c, "firewall", &n, json!({ "synflood_protect": if syn { "1" } else { "0" } }))?; }
                if let Some(n) = zn { let x = if spi { "REJECT" } else { "ACCEPT" }; set(c, "firewall", &n, json!({ "input": x, "forward": x }))?; }
                match pn {
                    Some(n) => set(c, "firewall", &n, json!({ "enabled": if pg { "1" } else { "0" } }))?,
                    None if pg => { c.call("uci", "add", json!({ "config": "firewall", "type": "rule", "values": { "name": "Allow-Ping", "src": "wan", "proto": ["icmp"], "icmp_type": ["echo-request"], "family": "ipv4", "target": "ACCEPT" } }))?; }
                    None => {}
                }
                uci_apply(c)
            });
        }
    });
}

// ---------------------------------------------------------------------------------------- Domain filter --------
/// the blocked domains (this filter and Parental Control's words) as dnsmasq addresses (OpenWrt 25 safe)
pub fn domains_apply(c: &mut api::Client) -> Result<(), String> {
    let kb = get(c, "kullabox");
    let (d, p) = (kb.get("domains").cloned().unwrap_or(Value::Null), kb.get("parental").cloned().unwrap_or(Value::Null));
    let mut list: Vec<String> = if s(&d["enabled"]) == "1" { as_list(&d["list"]) } else { vec![] };
    for x in as_list(&p["words"]) { if !list.contains(&x) { list.push(x); } }
    let dh = get(c, "dhcp");
    let Some((dn, dm)) = by_type(&dh, "dnsmasq").into_iter().next() else { return Ok(()) };
    let mut addr: Vec<String> = as_list(&dm["address"]).into_iter().filter(|a| !(a.starts_with('/') && (a.ends_with("/0.0.0.0") || a.ends_with("/::")))).collect();
    for x in list { addr.push(format!("/{x}/0.0.0.0")); addr.push(format!("/{x}/::")); }
    c.set_list("dhcp", &dn, "address", &addr)
}
pub fn domf(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:domf", vec!["kullabox".into()]);
    let Some(v) = loaded(app, "cfg:domf") else { ui.spinner(); return };
    let kb = v["kullabox"]["values"]["domains"].clone();
    if !w.loaded { w.b.insert("on".into(), s(&kb["enabled"]) == "1"); w.f.insert("list".into(), as_list(&kb["list"]).join("\n")); w.loaded = true; }
    card(ui, "", |ui| {
        form_grid(ui, ("df", w.id), |ui| {
            row_switch(ui, w, "on", "Enabled");
            label(ui, "Blocked domains");
            egui::Frame::new().fill(card_bg()).stroke(Stroke::new(1.0_f32, input_border())).corner_radius(CornerRadius::same(8)).inner_margin(8).show(ui, |ui| {
                ui.add(egui::TextEdit::multiline(w.f.entry("list".into()).or_default()).frame(false).desired_rows(8).desired_width(300.0).hint_text("example.com"));
            });
            ui.end_row();
        });
        note(ui, "One per line. Subdomains are blocked too (example.com blocks www.example.com).");
        if save_row(ui, "Save & Apply") {
            let on = bv(w, "on");
            let l: Vec<String> = w.f["list"].split(|c: char| c.is_whitespace() || c == ',').map(|x| x.trim().to_lowercase())
                .filter(|x| !x.is_empty() && x.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')).collect();
            app.job("w:Domain filter", move |c| {
                kb_set(c, "domains", json!({ "enabled": if on { "1" } else { "0" } }))?;
                c.set_list("kullabox", "domains", "list", &l)?;
                domains_apply(c)?;
                uci_apply(c)
            });
        }
    });
}

// ---------------------------------------------------------------------------------------- ALG ------------------
pub fn alg(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:alg", vec!["firewall".into()]);
    let Some(v) = loaded(app, "cfg:alg") else { ui.spinner(); return };
    let f = v["firewall"]["values"].as_object().cloned().unwrap_or_default();
    let d = by_type(&f, "defaults").into_iter().next();
    if !w.loaded { w.b.insert("ah".into(), d.as_ref().map(|(_, x)| s(&x["auto_helper"]) != "0").unwrap_or(true)); w.loaded = true; }
    card(ui, "", |ui| {
        form_grid(ui, ("alg", w.id), |ui| { row_switch(ui, w, "ah", "Protocol helpers (SIP, FTP, PPTP, …)"); });
        note(ui, "Lets protocols that open extra connections pass the NAT.");
        if save_row(ui, "Save & Apply") {
            let Some((n, _)) = d.clone() else { app.say("No firewall defaults found", false); return };
            let on = bv(w, "ah");
            app.job("w:ALG", move |c| { set(c, "firewall", &n, json!({ "auto_helper": if on { "1" } else { "0" } }))?; uci_apply(c) });
        }
    });
}

// ---------------------------------------------------------------------------------------- Backup / Restore -----
fn urlenc(x: &str) -> String { x.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }
pub fn backup(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    ui.columns(2, |cols| {
        card(&mut cols[0], "Backup", |ui| {
            note(ui, "Saves all settings in a file on this computer (it holds the Wi-Fi passwords too: keep it somewhere safe).");
            if primary_btn(ui, "Download backup").clicked() {
                app.data.remove("bk");
                app.job("bk", |c| {
                    let body = format!("sessionid={}", urlenc(&c.sid));
                    let b = c.cgi("/cgi-bin/cgi-backup", "application/x-www-form-urlencoded", body.as_bytes())?;
                    if b.len() < 100 { return Err("The router gave no backup".into()); }
                    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
                    let dir = std::env::var("USERPROFILE").map(|p| std::path::PathBuf::from(p).join("Downloads")).unwrap_or_else(|_| std::env::temp_dir());
                    let p = dir.join(format!("kullaos-backup-{secs}.tar.gz"));
                    std::fs::write(&p, b).map_err(|e| e.to_string())?;
                    Ok(json!(p.display().to_string()))
                });
            }
            if app.pending.contains("bk") { ui.spinner(); }
            match app.get("bk") { Some(Ok(p)) => { ui.colored_label(GOOD, format!("Saved: {}", s(p))); } Some(Err(e)) => err(ui, e), None => {} }
        });
        card(&mut cols[1], "Restore", |ui| {
            note(ui, "Pick a KullaOS backup; the router takes its settings and restarts.");
            ui.horizontal(|ui| {
                if ghost_btn(ui, "Choose file…").clicked() { if let Some(p) = api::pick_file("KullaOS backup (*.tar.gz)|*.tar.gz;*.tgz|All files|*.*") { w.f.insert("file".into(), p); } }
                ui.label(RichText::new(w.f.get("file").cloned().unwrap_or_else(|| "no file chosen".into())).color(muted()));
            });
            ui.add_space(4.0);
            if danger_btn(ui, "Restore and restart").clicked() {
                let Some(p) = w.f.get("file").cloned() else { app.say("Choose the backup file", false); return };
                let Ok(data) = std::fs::read(&p) else { app.say("The file can't be read", false); return };
                app.job("w:Restore", move |c| {
                    c.upload("/tmp/backup.tar.gz", "backup.tar.gz", &data)?;
                    let r = c.call("kullabox", "restore", json!({}))?;
                    if r["result"].as_bool() != Some(true) { return Err(format!("The backup was not accepted: {}", s(&r["error"]))); }
                    Ok(r)
                });
            }
        });
    });
}

// ---------------------------------------------------------------------------------------- Admin account --------
pub fn acct(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    card(ui, "", |ui| {
        form_grid(ui, ("ac", w.id), |ui| {
            label(ui, "New password (8–64)"); text_in(ui, w.f.entry("p1".into()).or_default(), "", true); ui.end_row();
            label(ui, "Confirm"); text_in(ui, w.f.entry("p2".into()).or_default(), "", true); ui.end_row();
        });
        note(ui, "The password of root, for KullaOS, the web page and the app.");
        if save_row(ui, "Change") {
            let (a, b) = (w.f.get("p1").cloned().unwrap_or_default(), w.f.get("p2").cloned().unwrap_or_default());
            if a.len() < 8 || a.len() > 64 { app.say("The password needs 8 to 64 characters", false); return; }
            if a != b { app.say("The passwords don't match", false); return; }
            w.f.insert("p1".into(), String::new()); w.f.insert("p2".into(), String::new());
            app.job("w:Admin password", move |c| {
                let r = c.call("kullabox", "setPassword", json!({ "password": a }))?;
                if r["result"].as_bool() != Some(true) { return Err("The password was not changed".into()); }
                Ok(r)
            });
        }
    });
}

// ---------------------------------------------------------------------------------------- Administration -------
pub fn admin(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:admin", vec!["uhttpd".into(), "firewall".into()]);
    let Some(v) = loaded(app, "cfg:admin") else { ui.spinner(); return };
    let uh = &v["uhttpd"]["values"]["main"];
    let fw = v["firewall"]["values"].as_object().cloned().unwrap_or_default();
    let remote = by_type(&fw, "rule").into_iter().find(|(_, x)| s(&x["name"]) == "KB-Remote-Admin");
    let mac_rules: Vec<String> = by_type(&fw, "rule").into_iter().filter(|(_, x)| s(&x["name"]) == "KB-Admin-MAC").map(|(_, x)| s(&x["src_mac"])).collect();
    if !w.loaded {
        w.b.insert("ah".into(), s(&uh["redirect_https"]) == "1");
        w.f.insert("am".into(), mac_rules.join("\n"));
        w.b.insert("ar".into(), remote.as_ref().map(|(_, r)| s(&r["enabled"]) != "0").unwrap_or(false));
        w.f.insert("ap".into(), remote.as_ref().map(|(_, r)| s(&r["src_dport"])).filter(|x| !x.is_empty()).unwrap_or_else(|| "8443".into()));
        w.f.insert("ai".into(), remote.as_ref().map(|(_, r)| s(&r["src_ip"])).unwrap_or_default());
        w.loaded = true;
    }
    card(ui, "", |ui| {
        form_grid(ui, ("adm", w.id), |ui| {
            row_switch(ui, w, "ah", "HTTPS only");
            label(ui, "Local managers (MAC)");
            egui::Frame::new().fill(card_bg()).stroke(Stroke::new(1.0_f32, input_border())).corner_radius(CornerRadius::same(8)).inner_margin(8).show(ui, |ui| {
                ui.add(egui::TextEdit::multiline(w.f.entry("am".into()).or_default()).frame(false).desired_rows(3).desired_width(280.0).hint_text("empty = all devices"));
            });
            ui.end_row();
            row_switch(ui, w, "ar", "Remote access");
            row_text(ui, w, "ap", "External port", "8443");
            row_text(ui, w, "ai", "Only from IP", "empty = anywhere");
        });
        note(ui, "Local managers: only listed MACs can open KullaOS and SSH. Be sure to add this PC's MAC. Applied with 90s rollback when MACs are set.");
        if save_row(ui, "Save & Apply") {
            let (https_only, rem_on, port_s, src_ip) = (bv(w, "ah"), bv(w, "ar"), fv(w, "ap"), fv(w, "ai"));
            let port: u16 = port_s.parse().unwrap_or(0);
            if !(1024..=65535).contains(&(port as u32)) { app.say("Port must be 1024 to 65535", false); return; }
            if !src_ip.is_empty() && !ip4(&src_ip) { app.say("Invalid source IP", false); return; }
            let macs: Vec<String> = w.f.get("am").cloned().unwrap_or_default()
                .split(|c: char| c.is_whitespace() || c == ',')
                .map(|x| x.trim().to_lowercase())
                .filter(|x| !x.is_empty())
                .collect();
            for m in &macs {
                if !is_mac(m) { app.say(format!("Invalid MAC: {m}"), false); return; }
            }
            app.job("w:Administration", move |c| {
                set(c, "uhttpd", "main", json!({ "redirect_https": if https_only { "1" } else { "0" } }))?;
                let fw = get(c, "firewall");
                for (n, x) in by_type(&fw, "redirect") { if s(&x["name"]) == "KB-Remote-Admin" { del(c, "firewall", &n)?; } }
                for (n, x) in by_type(&fw, "rule") {
                    let nm = s(&x["name"]);
                    if nm == "KB-Remote-Admin" || nm == "KB-Admin-MAC" || nm == "KB-Admin-Other" { del(c, "firewall", &n)?; }
                }
                if rem_on {
                    let mut rv = json!({ "name": "KB-Remote-Admin", "src": "wan", "proto": ["tcp"], "src_dport": port.to_string(), "dest_port": "443", "target": "DNAT" });
                    let mut av = json!({ "name": "KB-Remote-Admin", "src": "wan", "proto": ["tcp"], "dest_port": "443", "target": "ACCEPT" });
                    if !src_ip.is_empty() { rv["src_ip"] = json!(src_ip); av["src_ip"] = json!(src_ip); }
                    c.call("uci", "add", json!({ "config": "firewall", "type": "redirect", "values": rv }))?;
                    c.call("uci", "add", json!({ "config": "firewall", "type": "rule", "values": av }))?;
                }
                if !macs.is_empty() {
                    for m in &macs {
                        c.call("uci", "add", json!({ "config": "firewall", "type": "rule", "values": { "name": "KB-Admin-MAC", "src": "lan", "src_mac": m, "proto": ["tcp"], "dest_port": ["22", "80", "443"], "target": "ACCEPT" } }))?;
                    }
                    c.call("uci", "add", json!({ "config": "firewall", "type": "rule", "values": { "name": "KB-Admin-Other", "src": "lan", "proto": ["tcp"], "dest_port": ["22", "80", "443"], "target": "REJECT" } }))?;
                    apply_safe(c)
                } else {
                    uci_apply(c)
                }
            });
        }
    });
}

// ---------------------------------------------------------------------------------------- System Time ----------
const ZONES: &[(&str, &str, &str)] = &[
    ("Europe/Belgrade", "Europe/Belgrade (UTC+1)", "CET-1CEST,M3.5.0,M10.5.0/3"),
    ("Europe/Tirane", "Europe/Tirane (UTC+1)", "CET-1CEST,M3.5.0,M10.5.0/3"),
    ("Europe/Berlin", "Europe/Berlin (UTC+1)", "CET-1CEST,M3.5.0,M10.5.0/3"),
    ("Europe/London", "Europe/London", "GMT0BST,M3.5.0/1,M10.5.0"),
    ("UTC", "UTC", "UTC"),
];
fn pc_local_time() -> Option<String> {
    let mut cmd = std::process::Command::new("powershell");
    cmd.args(["-NoProfile", "-Command", "Get-Date -Format 'yyyy-MM-dd HH:mm:ss'"]);
    #[cfg(windows)] { use std::os::windows::process::CommandExt; cmd.creation_flags(0x0800_0000); }
    let o = cmd.output().ok()?;
    let t = String::from_utf8_lossy(&o.stdout).trim().to_string();
    (!t.is_empty()).then_some(t)
}
pub fn time(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:time", vec!["system".into()]);
    let Some(v) = loaded(app, "cfg:time") else { ui.spinner(); return };
    let sys = v["system"]["values"].as_object().cloned().unwrap_or_default();
    let s0 = by_type(&sys, "system").into_iter().next();
    let ntp = sys.get("ntp").cloned().unwrap_or(Value::Null);
    if !w.loaded {
        let zn = s0.as_ref().map(|(_, x)| s(&x["zonename"])).filter(|x| !x.is_empty()).unwrap_or_else(|| "UTC".into());
        w.f.insert("tz".into(), zn);
        w.b.insert("ntp".into(), s(&ntp["enabled"]) != "0");
        w.f.insert("tm".into(), String::new());
        w.loaded = true;
    }
    let zopts: Vec<(String, String)> = ZONES.iter().map(|(a, b, _)| ((*a).into(), (*b).into())).collect();
    card(ui, "", |ui| {
        form_grid(ui, ("tm", w.id), |ui| {
            label(ui, "Time zone"); combo(ui, ("tz", w.id), w.f.entry("tz".into()).or_default(), &zopts); ui.end_row();
            row_switch(ui, w, "ntp", "Time from Internet (NTP)");
            row_text(ui, w, "tm", "Set manually", "YYYY-MM-DD HH:MM (empty = keep)");
        });
        note(ui, "Updates both the timezone name and POSIX offset so logs and schedules match local time.");
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add_space(188.0);
            if primary_btn(ui, "Save & Apply").clicked() {
                let tz = fv(w, "tz");
                let posix = ZONES.iter().find(|z| z.0 == tz).map(|z| z.2).unwrap_or("UTC").to_string();
                let ntp_on = bv(w, "ntp");
                let man = fv(w, "tm");
                let sec = s0.as_ref().map(|x| x.0.clone());
                app.job("w:System time", move |c| {
                    if let Some(sn) = sec { set(c, "system", &sn, json!({ "zonename": tz, "timezone": posix }))?; }
                    set(c, "system", "ntp", json!({ "enabled": if ntp_on { "1" } else { "0" } }))?;
                    if !man.is_empty() {
                        let r = c.call("kullabox", "setTime", json!({ "time": man }))?;
                        if r["result"].as_bool() != Some(true) { return Err("Time must be YYYY-MM-DD HH:MM".into()); }
                    }
                    uci_apply(c)
                });
            }
            if ghost_btn(ui, "Sync from this PC").clicked() {
                if let Some(now) = pc_local_time() {
                    app.job("w:Sync time", move |c| {
                        let r = c.call("kullabox", "setTime", json!({ "time": now }))?;
                        if r["result"].as_bool() != Some(true) { return Err("Could not set router clock".into()); }
                        Ok(r)
                    });
                } else {
                    app.say("Could not read local PC clock", false);
                }
            }
        });
    });
}

// ---------------------------------------------------------------------------------------- Wake on LAN ----------
pub fn wol(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:wol", vec!["etherwake".into()]);
    app.want("cron", std::time::Duration::from_secs(3600), |c| c.call("kullabox", "cronGet", json!({})));
    let Some(v) = loaded(app, "cfg:wol") else { ui.spinner(); return };
    let ew = v["etherwake"]["values"].as_object().cloned().unwrap_or_default();
    let targets = by_type(&ew, "target");
    let jobs = app.get("cron").and_then(|r| r.as_ref().ok()).and_then(|j| j["jobs"].as_object()).cloned().unwrap_or_default();
    if !w.loaded {
        for (k, _, _) in DAYS { w.b.insert(format!("wd_{k}"), ["mon", "tue", "wed", "thu", "fri"].contains(&k)); }
        w.loaded = true;
    }
    card(ui, "Targets", |ui| {
        let rows: Vec<(String, Vec<RichText>)> = targets.iter().map(|(n, x)| {
            let sched = jobs.get(&format!("wol_{n}")).map(s).map(|l| l.split_whitespace().take(5).collect::<Vec<_>>().join(" ")).unwrap_or_else(|| "–".into());
            (n.clone(), vec![RichText::new(s(&x["name"])).strong(), RichText::new(s(&x["mac"])).monospace(), RichText::new(sched).color(muted())])
        }).collect();
        if rows.is_empty() { note(ui, "No device yet."); }
        if let Some(k) = table(ui, "wl", &["Name", "MAC", "Schedule"], &rows, &w.sel) { w.sel = Some(k); }
        if let Some(sel) = w.sel.clone() {
            if let Some((_, x)) = targets.iter().find(|(n, _)| n == &sel) {
                let mac = s(&x["mac"]);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if primary_btn(ui, "Wake now").clicked() {
                        let m2 = mac.clone();
                        app.job("w:Wake on LAN", move |c| c.call("file", "exec", json!({ "command": "/usr/bin/etherwake", "params": ["-b", "-i", "br-lan", m2] })));
                    }
                    if danger_btn(ui, "Remove").clicked() {
                        let s2 = sel.clone();
                        app.job("w:Remove WoL", move |c| {
                            let _ = c.call("kullabox", "cronSet", json!({ "name": format!("wol_{s2}"), "lines": [] }));
                            del(c, "etherwake", &s2)?;
                            uci_apply(c)
                        });
                        w.sel = None;
                    }
                });
            }
        }
    });
    card(ui, "Add device", |ui| {
        form_grid(ui, ("wa", w.id), |ui| {
            row_text(ui, w, "wn", "Name", "Office PC");
            row_text(ui, w, "wm", "MAC", "aa:bb:cc:dd:ee:ff");
            row_text(ui, w, "wt", "Wake at (optional)", "HH:MM e.g. 07:30");
            label(ui, "Days"); ui.horizontal_wrapped(|ui| { for (k, l, _) in DAYS { ui.checkbox(w.b.entry(format!("wd_{k}")).or_insert(false), l); } }); ui.end_row();
        });
        if save_row(ui, "Add") {
            let (name, mac, tm) = (fv(w, "wn"), fv(w, "wm").to_lowercase(), fv(w, "wt"));
            if !is_mac(&mac) { app.say("Invalid MAC address", false); return; }
            let hm = if tm.is_empty() { None } else {
                let p = tm.split_once(':').and_then(|(h, m)| Some((h.parse::<u32>().ok()?, m.parse::<u32>().ok()?))).filter(|(h, m)| *h < 24 && *m < 60 && tm.len() == 5);
                if p.is_none() { app.say("Time must be HH:MM", false); return; }
                p
            };
            let ds: Vec<String> = DAYS.iter().filter(|(k, _, _)| bv(w, &format!("wd_{k}"))).map(|(k, _, _)| k.to_string()).collect();
            let dow = if ds.is_empty() || ds.len() == 7 { "*".to_string() } else { DAYS.iter().filter(|d| ds.iter().any(|x| x == d.0)).map(|d| d.2.to_string()).collect::<Vec<_>>().join(",") };
            let sec = format!("kbwol{:x}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0));
            let label_n = if name.is_empty() { mac.clone() } else { name };
            w.f.remove("wn"); w.f.remove("wm"); w.f.remove("wt");
            app.job("w:Add WoL", move |c| {
                c.call("uci", "add", json!({ "config": "etherwake", "type": "target", "name": sec }))?;
                set(c, "etherwake", &sec, json!({ "name": label_n, "mac": mac, "enabled": "1" }))?;
                uci_apply(c)?;
                if let Some((h, m)) = hm {
                    let r = c.call("kullabox", "cronSet", json!({ "name": format!("wol_{sec}"), "lines": [format!("{m} {h} * * {dow} etherwake -b -i br-lan {mac}")] }))?;
                    if r["result"].as_bool() == Some(false) { return Err(s(&r["error"])); }
                }
                Ok(json!({ "ok": true }))
            });
        }
    });
}

// ---------------------------------------------------------------------------------------- Scheduled reboot -----
const DAYS: [(&str, &str, u8); 7] = [("mon", "Mon", 1), ("tue", "Tue", 2), ("wed", "Wed", 3), ("thu", "Thu", 4), ("fri", "Fri", 5), ("sat", "Sat", 6), ("sun", "Sun", 0)];
pub fn treboot(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:treboot", vec!["kullabox".into()]);
    let Some(v) = loaded(app, "cfg:treboot") else { ui.spinner(); return };
    let kb = v["kullabox"]["values"]["treboot"].clone();
    if !w.loaded {
        w.b.insert("on".into(), s(&kb["enabled"]) == "1");
        w.f.insert("t".into(), if s(&kb["time"]).is_empty() { "04:00".into() } else { s(&kb["time"]) });
        let ds = as_list(&kb["days"]);
        for (k, _, _) in DAYS { w.b.insert(format!("d_{k}"), if ds.is_empty() { k == "sun" } else { ds.iter().any(|x| x == k) }); }
        w.loaded = true;
    }
    card(ui, "", |ui| {
        form_grid(ui, ("tr", w.id), |ui| {
            row_switch(ui, w, "on", "Enabled");
            label(ui, "Time"); text_in(ui, w.f.entry("t".into()).or_default(), "HH:MM", false); ui.end_row();
            label(ui, "Days"); ui.horizontal_wrapped(|ui| { for (k, l, _) in DAYS { ui.checkbox(w.b.entry(format!("d_{k}")).or_insert(false), l); } }); ui.end_row();
        });
        if save_row(ui, "Save & Apply") {
            let t = w.f["t"].trim().to_string();
            let hm = t.split_once(':').and_then(|(h, m)| Some((h.parse::<u32>().ok()?, m.parse::<u32>().ok()?))).filter(|(h, m)| *h < 24 && *m < 60 && t.len() == 5);
            let Some((h, m)) = hm else { app.say("Time must be HH:MM", false); return };
            let ds: Vec<String> = DAYS.iter().filter(|(k, _, _)| bv(w, &format!("d_{k}"))).map(|(k, _, _)| k.to_string()).collect();
            if ds.is_empty() { app.say("Pick the days", false); return; }
            let dow = if ds.len() == 7 { "*".to_string() } else { DAYS.iter().filter(|d| ds.iter().any(|x| x == d.0)).map(|d| d.2.to_string()).collect::<Vec<_>>().join(",") };
            let on = bv(w, "on");
            app.job("w:Scheduled reboot", move |c| {
                kb_set(c, "treboot", json!({ "enabled": if on { "1" } else { "0" }, "time": t, "days": ds }))?;
                uci_apply(c)?;
                let r = c.call("kullabox", "cronSet", json!({ "name": "treboot", "lines": if on { vec![format!("{m} {h} * * {dow} reboot")] } else { vec![] } }))?;
                if r["result"].as_bool() == Some(false) { return Err(s(&r["error"])); }
                Ok(r)
            });
        }
    });
}

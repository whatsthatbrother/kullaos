//! Every KullaBox page: the menu tree (as the web's sections), and each page's window. Most settings pages are
//! drawn from the same definitions the web page uses (a list of uci fields, or a list of uci sections), so both
//! stay alike. Pages not drawn here yet open on the router's web page (#s=key) from their window.
use crate::oui;
use crate::ui::*;
use crate::{api, App, TermState, Win};
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::time::{Duration, Instant};

const RT: &[&str] = &["router", "wisp"];
const ALL: &[&str] = &[];
const ROUTER: &[&str] = &["router"];

pub fn mode_name(m: &str) -> &'static str {
    match m { "ap" => "Access Point", "ext" => "Extender", "wisp" => "WISP", "client" => "Client", _ => "Wireless Router" }
}

// ------------------------------------------------------------------------------------------------ menu ---------
#[allow(dead_code)]
enum Node { Leaf(&'static str, &'static str, &'static [&'static str]), Group(&'static str, &'static str, Vec<Node>) }
use Node::{Group, Leaf};

fn tree() -> Vec<Node> {
    vec![
        Leaf("home", "Overview", ALL),
        Leaf("status", "System Status", ALL),
        Leaf("mode", "Quick Setup", ALL),
        Group("General Settings", "⚙", vec![
            Leaf("wanmode", "WAN Mode", ROUTER), Leaf("wisp", "WISP", &["wisp"]), Leaf("uplink", "Uplink network", &["ext", "client"]),
            Group("Wi-Fi", "📶", vec![Leaf("wireless", "Wi-Fi Settings", ALL), Leaf("clients", "Wi-Fi Clients", ALL), Leaf("ssids", "Extra SSIDs with VLAN", ALL),
                Leaf("guest", "Guest Network", RT), Leaf("wsch", "Wi-Fi Schedule", ALL), Leaf("wps", "WPS", ALL)]),
            Group("VPN", "🔒", vec![Leaf("vpn", "WireGuard", RT), Leaf("vpnsrv", "VPN Servers", RT), Leaf("vpn2", "VPN Clients", RT), Leaf("zerotier", "ZeroTier", RT), Leaf("ipsec", "IPSec", RT)]),
            Leaf("devices", "Devices", ALL), Leaf("parental", "Parental Control", ROUTER), Leaf("portal", "Captive Portal", RT), Leaf("firmware", "Firmware", ALL),
        ]),
        Group("Advanced Settings", "🛠", vec![
            Group("Network", "🌐", vec![Leaf("vlan", "VLAN and Ports", ALL), Leaf("lanwan", "LAN/WAN Switch", RT), Leaf("lan", "LAN", ALL), Leaf("dhcp", "DHCP Server", ALL),
                Leaf("ipv6", "IPv6", RT), Leaf("igmp", "IGMP", ALL), Leaf("iptv", "IPTV/VLAN", ROUTER), Leaf("qos", "QoS", RT), Leaf("dns", "Custom DNS", RT), Leaf("ddns", "DDNS", RT),
                Leaf("route", "Static Routes", RT), Leaf("fwd", "Port Forwards", RT), Leaf("dmz", "DMZ", RT), Leaf("online", "Internet Check", RT), Leaf("ttl", "TTL", RT),
                Leaf("wol", "Wake on LAN", ALL), Leaf("upnp", "UPnP", RT)]),
            Group("Security", "🛡", vec![Leaf("fw", "Firewall", RT), Leaf("macf", "MAC Filter", RT), Leaf("ipf", "IP Filter", RT), Leaf("domf", "Domain Filter", RT),
                Leaf("bind", "IP/MAC Binding", RT), Leaf("alg", "ALG", RT)]),
            Group("System", "🖥", vec![Leaf("time", "System Time", ALL), Leaf("firmware", "Firmware", ALL), Leaf("backup", "Backup / Restore", ALL), Leaf("admin", "Administration", ALL),
                Leaf("acct", "Admin Account", ALL), Leaf("hostname", "Device Name", ALL), Leaf("treboot", "Scheduled Reboot", ALL), Leaf("reboot", "Reboot", ALL),
                Leaf("reset", "Factory Reset", ALL), Leaf("led", "LED", ALL)]),
        ]),
        Group("Diagnostic Tools", "🩺", vec![Leaf("diagnosis", "Diagnosis", ALL), Leaf("ping", "Ping", ALL), Leaf("traceroute", "Traceroute", ALL),
            Leaf("nslookup", "Nslookup", ALL), Leaf("syslog", "System Log", ALL)]),
        Leaf("terminal", "New Terminal", ALL),
    ]
}

fn find(n: &[Node], key: &str) -> Option<(&'static str, &'static [&'static str])> {
    for x in n {
        match x {
            Leaf(k, t, m) if *k == key => return Some((t, m)),
            Group(_, _, c) => if let Some(r) = find(c, key) { return Some(r); },
            _ => {}
        }
    }
    None
}
pub fn title(key: &str) -> &'static str { find(&tree(), key).map(|x| x.0).unwrap_or("Page") }
pub fn size(key: &str) -> [f32; 2] {
    match key {
        "home" => [1080.0, 700.0], "status" => [900.0, 640.0], "terminal" => [800.0, 460.0], "clients" => [980.0, 560.0], "wireless" => [960.0, 640.0],
        "syslog" => [900.0, 460.0], "devices" | "fwd" | "route" | "bind" | "macf" | "ipf" | "wol" => [760.0, 440.0], "mode" => [1000.0, 420.0], "wisp" | "uplink" => [820.0, 520.0], "parental" => [1000.0, 560.0], "backup" => [760.0, 360.0], "domf" => [600.0, 480.0], "vlan" => [940.0, 560.0], "ipv6" | "qos" => [680.0, 560.0], "vpn" | "vpnsrv" => [1000.0, 680.0], "vpn2" => [940.0, 460.0], "ssids" | "guest" => [700.0, 600.0], "ipsec" | "zerotier" | "wsch" => [620.0, 460.0],
        "firmware" => [680.0, 560.0], "wanmode" | "ddns" | "dhcp" => [620.0, 520.0], _ => [560.0, 360.0],
    }
}

fn favs_file() -> std::path::PathBuf { api::data_dir().join("favorites.txt") }
pub fn load_favs() -> Vec<String> {
    std::fs::read_to_string(favs_file()).map(|t| t.lines().filter(|l| !l.trim().is_empty()).map(str::to_string).collect())
        .unwrap_or_else(|_| vec!["wireless".into(), "clients".into(), "firmware".into()])
}
fn save_favs(f: &[String]) { let _ = std::fs::write(favs_file(), f.join("\n")); }
fn leaves(n: &[Node], out: &mut Vec<(&'static str, &'static str)>) {
    for x in n { match x { Leaf(k, t, _) => { if !out.iter().any(|o| o.0 == *k) { out.push((k, t)); } } Group(_, _, c) => leaves(c, out) } }
}
pub fn mode_short(m: &str) -> &'static str {
    match m { "ap" => "AP", "ext" => "EXT", "wisp" => "WISP", "client" => "CLIENT", _ => "ROUTER" }
}
/// the window's name in the head and the bottom bar: "SYSTEM_STATUS", "WI-FI_SETTINGS", "TERMINAL_3"
pub fn win_name(key: &str, id: u64) -> String {
    if key == "terminal" { return format!("TERMINAL_{id}"); }
    title(key).to_uppercase().replace(" / ", "_").replace(' ', "_")
}
/// the tag of a saved router in the login window
pub fn profile_tag(a: &str, u: &str, t: &str) -> String {
    if a.contains("127.0.0.1") || a.contains("localhost") { "LOCAL".into() } else if !t.is_empty() { t.to_string() } else if u != "root" { "ADMIN".into() } else { "LAN".into() }
}

fn section(ui: &mut egui::Ui, t: &str, sign: Option<&str>) -> bool {
    ui.add_space(10.0);
    let mut clicked = false;
    ui.horizontal(|ui| {
        ui.add_space(4.0);
        ui.label(caps(t));
        if let Some(sg) = sign {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(4.0);
                if ui.add(egui::Label::new(RichText::new(sg).font(bold(11.0)).color(muted())).sense(egui::Sense::click())).clicked() { clicked = true; }
            });
        }
    });
    ui.add_space(2.0);
    clicked
}
/// one menu row: black/white when it is the page in front, tinted with a green dot and OPEN when its window is open,
/// a count on the right (clients, devices), or the required mode badge when unavailable; right-click pins it
fn row(app: &mut App, ui: &mut egui::Ui, k: &str, text: &str, indent: f32, color: Option<Color32>, req_mode: Option<&str>) {
    let front = app.active_key().as_deref() == Some(k);
    let open = app.open_keys().iter().any(|x| x == k);
    let off = req_mode.is_some();
    let w = ui.available_width();
    let h = 28.0_f32;
    let (r, resp) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::click());
    let p = ui.painter();
    let box_r = egui::Rect::from_min_max(egui::pos2(r.left() + indent, r.top() + 1.0_f32), egui::pos2(r.right(), r.bottom() - 1.0_f32));
    let (bg, fg) = if front {
        if is_dark() { (ORANGE_DK, Color32::WHITE) } else { (ink(), Color32::WHITE) }
    } else if open || resp.hovered() {
        (sel_bg(), ink())
    } else {
        (Color32::TRANSPARENT, color.unwrap_or(if off { dim_ink() } else { sub_ink() }))
    };
    if bg != Color32::TRANSPARENT { p.rect_filled(box_r, CornerRadius::same(6), bg); }
    let mut x = box_r.left() + 10.0_f32;
    if open && !front { p.circle_filled(egui::pos2(x + 2.0_f32, box_r.center().y), 3.5, GOOD); x += 12.0_f32; }
    let font = if front || open { bold(13.0) } else { mono(13.0) };
    p.text(egui::pos2(x, box_r.center().y), egui::Align2::LEFT_CENTER, text, font, fg);
    // right side: the dot of the page in front, OPEN, a count, or the required mode badge
    let right = egui::pos2(box_r.right() - 10.0_f32, box_r.center().y);
    if front { p.circle_filled(right - egui::vec2(2.0_f32, 0.0_f32), 3.5, if is_dark() { Color32::WHITE } else { ORANGE_DK }); }
    else if open { p.text(right, egui::Align2::RIGHT_CENTER, "OPEN", bold(10.5), muted()); }
    else {
        let n = match k { "clients" => app.counts.0, "devices" => app.counts.1, _ => 0 };
        if n > 0 { p.text(right, egui::Align2::RIGHT_CENTER, n.to_string(), mono(12.0), muted()); }
        if let Some(rm) = req_mode {
            let t = mode_short(rm);
            let g = p.layout_no_wrap(t.to_string(), bold(10.0), sub_ink());
            let tr = egui::Rect::from_min_size(right - egui::vec2(g.size().x + 10.0_f32, 9.0_f32), g.size() + egui::vec2(10.0_f32, 4.0_f32));
            p.rect_filled(tr, CornerRadius::same(4), sub_bg());
            p.rect_stroke(tr, CornerRadius::same(4), Stroke::new(1.0_f32, input_border()), egui::StrokeKind::Inside);
            p.galley(tr.min + egui::vec2(5.0_f32, 2.0_f32), g, ink());
        }
    }
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    if resp.clicked() { app.to_open.push(k.to_string()); }
    let fav = app.favs.iter().any(|f| f == k);
    resp.context_menu(|ui| {
        if ui.button(if fav { "Unpin  ★" } else { "Pin  ★" }).clicked() {
            if fav { app.favs.retain(|f| f != k); } else { app.favs.push(k.to_string()); }
            save_favs(&app.favs);
            ui.close_menu();
        }
    });
}
/// a group row: opens its sub-menu to the right (orange while that sub-menu is open)
fn group_row(app: &mut App, ui: &mut egui::Ui, t: &str, indent: f32) {
    let is = app.flyout.as_ref().map(|f| f.0 == t).unwrap_or(false);
    let w = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(egui::vec2(w, 30.0), egui::Sense::click());
    let p = ui.painter();
    let box_r = egui::Rect::from_min_max(egui::pos2(r.left() + indent, r.top() + 1.0_f32), egui::pos2(r.right(), r.bottom() - 1.0_f32));
    if is { p.rect_filled(box_r, CornerRadius::same(6), ghost_bg()); } else if resp.hovered() { p.rect_filled(box_r, CornerRadius::same(6), sel_bg()); }
    if resp.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    let col = if is { ORANGE_DK } else { sub_ink() };
    p.text(egui::pos2(box_r.left() + 10.0_f32, box_r.center().y), egui::Align2::LEFT_CENTER, t, if is { bold(13.0) } else { mono(13.0) }, col);
    p.text(egui::pos2(box_r.right() - 10.0_f32, box_r.center().y), egui::Align2::RIGHT_CENTER, "›", bold(15.0), col);
    if resp.clicked() || (resp.hovered() && app.flyout.is_some() && !is) {
        app.flyout = if is && resp.clicked() { None } else { Some((t.to_string(), box_r)) };
    }
}
/// a closed top section (Advanced Settings ›): a click unfolds it in the menu
fn top_row(app: &mut App, ui: &mut egui::Ui, t: &str) {
    let (r, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 30.0), egui::Sense::click());
    let p = ui.painter();
    if resp.hovered() { p.rect_filled(r, CornerRadius::same(6), sel_bg()); ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    let c = sub_ink();
    p.text(egui::pos2(r.left() + 10.0_f32, r.center().y), egui::Align2::LEFT_CENTER, t, mono(13.0), c);
    p.text(egui::pos2(r.right() - 10.0_f32, r.center().y), egui::Align2::RIGHT_CENTER, "›", bold(15.0), c);
    if resp.clicked() { app.open_groups.insert(t.to_string()); }
}
fn find_group<'a>(n: &'a [Node], name: &str) -> Option<&'a [Node]> {
    for x in n {
        if let Group(g, _, c) = x { if *g == name { return Some(c); } if let Some(r) = find_group(c, name) { return Some(r); } }
    }
    None
}
/// the sub-menu to the right of the menu (clamped inside screen height)
pub fn flyout(app: &mut App, ctx: &egui::Context) {
    let Some((g, row_r)) = app.flyout.clone() else { return };
    let t = tree();
    let Some(children) = find_group(&t, &g) else { app.flyout = None; return };
    let est_h = (children.len() as f32 * 32.0 + 56.0).max(120.0);
    let max_y = (ctx.screen_rect().bottom() - est_h - 14.0).max(56.0);
    let pos = egui::pos2(row_r.right() + 18.0_f32, (row_r.top() - 10.0_f32).min(max_y));
    let sh = if is_dark() { rgba(0, 0, 0, 140) } else { rgba(30, 30, 45, 46) };
    let area = egui::Area::new(egui::Id::new("flyout")).order(egui::Order::Foreground).fixed_pos(pos).show(ctx, |ui| {
        egui::Frame::new().fill(card_bg()).stroke(Stroke::new(1.0_f32, line())).corner_radius(CornerRadius::same(12))
            .shadow(egui::epaint::Shadow { offset: [0, 14], blur: 36, spread: 0, color: sh })
            .inner_margin(egui::Margin::symmetric(8, 10)).show(ui, |ui| {
                ui.set_width(244.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.horizontal(|ui| {
                    ui.add_space(6.0);
                    let (r, _) = ui.allocate_exact_size(egui::vec2(3.0, 12.0), egui::Sense::hover());
                    ui.painter().rect_filled(r, CornerRadius::same(1), ORANGE_DK);
                    ui.label(caps(&g));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(RichText::new(format!("{}", children.len())).font(mono(11.0)).color(muted())));
                });
                let y = ui.cursor().top() + 3.0_f32;
                ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(1.0_f32, line_soft()));
                ui.add_space(8.0);
                for c in children {
                    if let Leaf(k, tt, m) = c {
                        let req = (!m.is_empty() && !m.contains(&app.mode.as_str())).then(|| m[0]);
                        let before = app.to_open.len();
                        row(app, ui, k, tt, 0.0, None, req);
                        if app.to_open.len() > before { app.flyout = None; }
                    }
                }
            });
    });
    // a click anywhere else closes it
    let click = ctx.input(|i| if i.pointer.any_click() { i.pointer.interact_pos() } else { None });
    if let Some(p) = click { if !area.response.rect.contains(p) && !row_r.contains(p) { app.flyout = None; } }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) { app.flyout = None; }
    // the little arrow joining the row and the panel
    let pnt = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("flyarrow")));
    let tip = egui::pos2(row_r.right() + 10.0_f32, row_r.center().y);
    pnt.add(egui::Shape::convex_polygon(vec![tip, tip + egui::vec2(9.0, -7.0), tip + egui::vec2(9.0, 7.0)], card_bg(), Stroke::NONE));
}

pub fn menu(app: &mut App, ui: &mut egui::Ui) {
    ui.spacing_mut().item_spacing.y = 2.0;
    let t = tree();
    let mut all = vec![];
    leaves(&t, &mut all);
    all.retain(|(k, _)| *k != "terminal");
    // search, ^K
    let sr = egui::Frame::new().fill(surface()).stroke(Stroke::new(1.0_f32, input_border())).corner_radius(CornerRadius::same(8)).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
            ui.painter().circle_stroke(r.center() - egui::vec2(1.5, 1.5), 5.0, Stroke::new(1.6_f32, ink()));
            ui.painter().line_segment([r.center() + egui::vec2(2.2, 2.2), r.center() + egui::vec2(6.0, 6.0)], Stroke::new(1.8_f32, ink()));
            let r = ui.add(egui::TextEdit::singleline(&mut app.search).hint_text(RichText::new("SEARCH...").font(bold(12.0)).color(muted())).frame(false).font(mono(13.0)).desired_width(ui.available_width() - 34.0));
            if app.search_focus { r.request_focus(); app.search_focus = false; }
            tag(ui, "^K");
            r
        }).inner
    }).inner;
    ui.add_space(8.0);
    // ALL / PINNED
    egui::Frame::new().fill(sub_bg()).stroke(Stroke::new(1.0_f32, line())).corner_radius(CornerRadius::same(8)).inner_margin(egui::Margin::same(3)).show(ui, |ui| {
        ui.columns(2, |c| {
            for (i, (lbl, pinned)) in [(format!("ALL ({})", all.len()), false), (format!("★ PINNED ({})", app.favs.len()), true)].into_iter().enumerate() {
                let on = app.pinned_tab == pinned;
                let (r, resp) = c[i].allocate_exact_size(egui::vec2(c[i].available_width(), 28.0), egui::Sense::click());
                if on { c[i].painter().rect_filled(r, CornerRadius::same(6), if is_dark() { ORANGE_DK } else { ink() }); }
                let tc = if on { Color32::WHITE } else { sub_ink() };
                c[i].painter().text(r.center(), egui::Align2::CENTER_CENTER, lbl, bold(12.0), tc);
                if resp.hovered() { c[i].ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
                if resp.clicked() { app.pinned_tab = pinned; }
            }
        });
    });
    let q = app.search.trim().to_lowercase();
    if !q.is_empty() {
        let hits: Vec<(&str, &str)> = all.iter().cloned().filter(|(k, n)| n.to_lowercase().contains(&q) || k.contains(&q)).collect();
        if sr.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { if let Some((k, _)) = hits.first() { app.to_open.push(k.to_string()); app.search.clear(); } }
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) { app.search.clear(); }
        section(ui, "Results", None);
        if hits.is_empty() { ui.label(RichText::new("Nothing found").color(muted())); }
        for (k, n) in hits { row(app, ui, k, n, 0.0, None, None); }
        return;
    }
    if app.pinned_tab {
        section(ui, "Pinned", None);
        if app.favs.is_empty() { ui.label(RichText::new("Right-click a page to pin it.").font(mono(12.0)).color(muted())); }
        for k in app.favs.clone() { row(app, ui, &k, title(&k), 0.0, None, None); }
        return;
    }
    // the top pages under SYSTEM, then each top group: a header when open ([-]), a row when closed
    section(ui, "System", None);
    for n in &t { if let Leaf(k, tt, m) = n { if *k != "terminal" { let req = (!m.is_empty() && !m.contains(&app.mode.as_str())).then(|| m[0]); row(app, ui, k, tt, 0.0, None, req); } } }
    for n in &t {
        if let Group(g, _, c) = n {
            if app.open_groups.contains(*g) {
                if section(ui, g, Some("[-]")) { app.open_groups.remove(*g); }
                menu_nodes(app, ui, c, 1);
            } else {
                top_row(app, ui, g);
            }
        }
    }
}
fn menu_nodes(app: &mut App, ui: &mut egui::Ui, nodes: &[Node], depth: usize) {
    let indent = (depth.saturating_sub(1)) as f32 * 14.0;
    for n in nodes {
        match n {
            Leaf(k, t, modes) => {
                let req = (!modes.is_empty() && !modes.contains(&app.mode.as_str())).then(|| modes[0]);
                if depth >= 2 {
                    let top = ui.cursor().top();
                    row(app, ui, k, t, indent + 10.0, None, req);
                    let x = ui.min_rect().left() + indent + 4.0_f32;
                    ui.painter().vline(x, top..=ui.cursor().top(), Stroke::new(1.0_f32, tree_line()));
                } else {
                    row(app, ui, k, t, indent, None, req);
                }
            }
            Group(t, _, _) => { group_row(app, ui, t, indent); }
        }
    }
}

// ------------------------------------------------------------------------------------------------ dispatch -----
pub fn page(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    if let Some((_, modes)) = find(&tree(), &w.key) {
        if !modes.is_empty() && !modes.contains(&app.mode.as_str()) {
            pill(ui, &format!("Only in {} mode", modes.iter().map(|m| mode_name(m)).collect::<Vec<_>>().join(" / ")), WARN);
            ui.add_space(6.0);
        }
    }
    match w.key.as_str() {
        "home" => crate::home::home(app, ui, w),
        "status" => status(app, ui),
        "terminal" => terminal(app, ui, w),
        "wireless" => wireless(app, ui, w),
        "clients" => clients(app, ui, w),
        "devices" => devices(app, ui, w),
        "firmware" => firmware(app, ui, w),
        "led" => led(app, ui, w),
        "dmz" => dmz(app, ui, w),
        "admin" => crate::sys::admin(app, ui, w),
        "time" => crate::sys::time(app, ui, w),
        "wol" => crate::sys::wol(app, ui, w),
        "reboot" => reboot(app, ui, w, false),
        "reset" => reboot(app, ui, w, true),
        "ping" | "traceroute" | "nslookup" => tool(app, ui, w),
        "syslog" => text_page(app, ui, "syslog", "logread | tail -n 500"),
        "mode" => crate::last::mode(app, ui, w),
        "wisp" | "uplink" => crate::last::scan(app, ui, w),
        "parental" => crate::last::parental(app, ui, w),
        "portal" => crate::last::portal(app, ui, w),
        "diagnosis" => crate::last::diagnosis(app, ui, w),
        "fw" => crate::sys::fw(app, ui, w),
        "domf" => crate::sys::domf(app, ui, w),
        "alg" => crate::sys::alg(app, ui, w),
        "backup" => crate::sys::backup(app, ui, w),
        "acct" => crate::sys::acct(app, ui, w),
        "treboot" => crate::sys::treboot(app, ui, w),
        "vlan" => crate::net::vlan(app, ui, w),
        "lanwan" => crate::net::lanwan(app, ui, w),
        "lan" => crate::net::lan(app, ui, w),
        "ipv6" => crate::net::ipv6(app, ui, w),
        "igmp" => crate::net::igmp(app, ui, w),
        "iptv" => crate::net::iptv(app, ui, w),
        "qos" => crate::net::qos(app, ui, w),
        "online" => crate::net::online(app, ui, w),
        "ttl" => crate::net::ttl(app, ui, w),
        "guest" => crate::more::guest(app, ui, w),
        "ssids" => crate::more::ssids(app, ui, w),
        "wsch" => crate::more::wsch(app, ui, w),
        "wps" => crate::more::wps(app, ui, w),
        "vpn" => crate::more::wireguard(app, ui, w),
        "vpnsrv" => crate::more::vpnsrv(app, ui, w),
        "vpn2" => crate::more::vpn2(app, ui, w),
        "zerotier" => crate::more::zerotier(app, ui, w),
        "ipsec" => crate::more::ipsec(app, ui, w),
        k if form_def(k).is_some() => { let f = form_def(k).unwrap(); form_page(app, ui, w, &f); }
        k if list_def(k).is_some() => { let l = list_def(k).unwrap(); list_page(app, ui, w, &l); }
        _ => web_page(app, ui, w),
    }
}

/// pages the app does not draw yet: open the router's own page for this key
fn web_page(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    card(ui, title(&w.key), |ui| {
        ui.label("This page opens on the router's KullaBox web page for now; it is being moved into the app.");
        ui.add_space(8.0);
        if primary_btn(ui, "Open this page").clicked() {
            let url = format!("{}/#s={}", app.base_url(), w.key);
            let _ = std::process::Command::new("explorer").arg(url).spawn();
        }
    });
}

// ------------------------------------------------------------------------------------------------ helpers ------
pub fn uci_apply(c: &mut api::Client) -> Result<Value, String> { c.call("uci", "apply", json!({ "rollback": false })) }
fn term(c: &mut api::Client, cmd: &str) -> Result<String, String> {
    let r = c.call("kullabox", "term", json!({ "cmd": cmd, "cwd": "/root" }))?;
    Ok(s(&r["output"]))
}
pub fn ip4(v: &str) -> bool { let p: Vec<&str> = v.split('.').collect(); p.len() == 4 && p.iter().all(|x| x.parse::<u8>().is_ok()) }
pub fn sections_of<'a>(vals: &'a Map<String, Value>, typ: &str) -> Vec<(&'a String, &'a Value)> {
    let mut v: Vec<(&String, &Value)> = vals.iter().filter(|(_, x)| s(&x[".type"]) == typ).collect();
    v.sort_by_key(|(_, x)| x[".index"].as_i64().unwrap_or(0));
    v
}
/// "dhcp.@dnsmasq[0].server" -> (config, section name, option), with the section looked up in the loaded config
fn resolve(path: &str, cfgs: &Value) -> Option<(String, String, String)> {
    let mut p = path.splitn(2, '.');
    let cfg = p.next()?.to_string();
    let rest = p.next()?;
    let (sec, opt) = rest.rsplit_once('.')?;
    let name = if let Some(x) = sec.strip_prefix('@') {
        let (typ, idx) = x.split_once('[')?;
        let i: usize = idx.trim_end_matches(']').parse().ok()?;
        let vals = cfgs[&cfg]["values"].as_object()?;
        sections_of(vals, typ).get(i)?.0.clone()
    } else { sec.to_string() };
    Some((cfg, name, opt.to_string()))
}

// ------------------------------------------------------------------------------------------------ forms --------
#[derive(Clone)]
pub struct F { l: &'static str, p: String, t: char, o: Vec<(String, String)>, inv: bool, def: &'static str, list: bool, ph: &'static str }
fn f(l: &'static str, p: &str, t: char) -> F { F { l, p: p.to_string(), t, o: vec![], inv: false, def: "", list: false, ph: "" } }
impl F {
    fn o(mut self, o: &[(&str, &str)]) -> F { self.o = o.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(); self }
    fn inv(mut self) -> F { self.inv = true; self }
    fn def(mut self, d: &'static str) -> F { self.def = d; self }
    fn list(mut self) -> F { self.list = true; self }
    fn ph(mut self, p: &'static str) -> F { self.ph = p; self }
}
// t: 't' text, 'p' password, 'n' number, 's' select, 'b' switch
fn form_def(key: &str) -> Option<Vec<F>> {
    Some(match key {
        "wanmode" => vec![
            f("Protocol", "network.wan.proto", 's').o(&[("dhcp", "DHCP"), ("pppoe", "PPPoE"), ("static", "Static IP"), ("l2tp", "L2TP"), ("pptp", "PPTP")]),
            f("User (PPPoE/L2TP/PPTP)", "network.wan.username", 't'), f("Password", "network.wan.password", 'p'), f("Server (L2TP/PPTP)", "network.wan.server", 't'),
            f("IP (static)", "network.wan.ipaddr", 't').ph("203.0.113.10"), f("Netmask", "network.wan.netmask", 't').ph("255.255.255.0"), f("Gateway", "network.wan.gateway", 't'),
            f("DNS", "network.wan.dns", 't').list().ph("1.1.1.1 9.9.9.9"), f("MTU", "network.wan.mtu", 'n').ph("1500"), f("Host name", "network.wan.hostname", 't').ph("optional"),
            f("MAC clone", "network.wan.macaddr", 't').ph("aa:bb:cc:dd:ee:ff")],
        "dhcp" => vec![
            f("DHCP server", "dhcp.lan.ignore", 'b').inv().def("0"), f("Start (number)", "dhcp.lan.start", 'n').def("100"), f("How many addresses", "dhcp.lan.limit", 'n').def("150"),
            f("Lease time", "dhcp.lan.leasetime", 's').o(&[("12h", "12 hours"), ("1d", "1 day"), ("1h", "1 hour")]).def("12h"),
            f("DNS for clients", "dhcp.lan.dhcp_option", 't').list().ph("6,1.1.1.3")],
        "dns" => vec![
            f("Rebind protection", "dhcp.@dnsmasq[0].rebind_protection", 'b').def("1"), f("DNS servers", "dhcp.@dnsmasq[0].server", 't').list().ph("1.1.1.3 1.0.0.3"),
            f("Don't use the provider's DNS", "network.wan.peerdns", 'b').inv().def("1")],
        "upnp" => vec![f("UPnP", "upnpd.config.enabled", 'b').def("0")],
        "igmp" => vec![f("IGMP snooping", "network.@device[0].igmp_snooping", 'b').def("0")],
        "time" | "admin" | "wol" => return None,
        "ddns" => vec![
            f("Enabled", "ddns.myddns_ipv4.enabled", 'b').def("0"), f("Provider", "ddns.myddns_ipv4.service_name", 's').o(&[("no-ip.com", "no-ip.com"), ("dyn.com", "dyn.com"), ("duckdns.org", "duckdns.org")]),
            f("Domain", "ddns.myddns_ipv4.lookup_host", 't').ph("home.ddns.net"), f("User", "ddns.myddns_ipv4.username", 't'), f("Password", "ddns.myddns_ipv4.password", 'p'),
            f("Check every (min)", "ddns.myddns_ipv4.check_interval", 'n').def("10")],
        "hostname" => vec![f("Device name", "system.@system[0].hostname", 't')],
        _ => return None,
    })
}
fn wifi_fields(r: u8, band: &str, smart: bool) -> Vec<F> {
    let ch: Vec<(&str, &str)> = if band == "2.4G" { vec![("auto", "Auto"), ("1", "1"), ("6", "6"), ("11", "11")] }
        else { vec![("auto", "Auto"), ("36", "36"), ("40", "40"), ("44", "44"), ("48", "48"), ("149", "149"), ("153", "153"), ("157", "157"), ("161", "161")] };
    let hm: Vec<(&str, &str)> = if band == "2.4G" { vec![("HE20", "802.11ax · 20 MHz"), ("HE40", "802.11ax · 40 MHz"), ("HT20", "802.11n · 20 MHz"), ("HT40", "802.11n · 40 MHz")] }
        else { vec![("HE80", "802.11ax · 80 MHz"), ("HE160", "802.11ax · 160 MHz"), ("HE40", "802.11ax · 40 MHz"), ("HE20", "802.11ax · 20 MHz"), ("VHT80", "802.11ac · 80 MHz"), ("VHT40", "802.11ac · 40 MHz"), ("HT40", "802.11n · 40 MHz")] };
    let enc = [("sae-mixed", "WPA2/WPA3-PSK"), ("psk2", "WPA2-PSK"), ("sae", "WPA3-SAE"), ("none", "No password")];
    let i = format!("wireless.default_radio{r}");
    let d = format!("wireless.radio{r}");
    let v = vec![
        f("Band on", &format!("{d}.disabled"), 'b').inv().def("0"), f("Wi-Fi network on", &format!("{i}.disabled"), 'b').inv().def("0"),
        f("SSID", &format!("{i}.ssid"), 't'), f("Encryption", &format!("{i}.encryption"), 's').o(&enc), f("Password", &format!("{i}.key"), 'p'),
        f("Channel", &format!("{d}.channel"), 's').o(&ch), f("Mode and width", &format!("{d}.htmode"), 's').o(&hm), f("TX power (dBm, empty = max)", &format!("{d}.txpower"), 'n'),
        f("Country", &format!("{d}.country"), 's').o(&[("XK", "Kosovo"), ("AL", "Albania"), ("DE", "Germany"), ("US", "USA")]).def("XK"),
        f("Max stations", &format!("{i}.maxassoc"), 'n'), f("Hidden network", &format!("{i}.hidden"), 'b').def("0"),
        f("Client isolation", &format!("{i}.isolate"), 'b').def("0"), f("802.11r (fast roaming)", &format!("{i}.ieee80211r"), 'b').def("0")];
    let shared = ["disabled", "ssid", "encryption", "key", "hidden", "isolate", "ieee80211r"];
    v.into_iter().filter(|x| !(smart && r == 1 && x.p.starts_with("wireless.default_radio") && shared.contains(&x.p.rsplit('.').next().unwrap_or("")))).collect()
}

pub fn load_configs(app: &mut App, key: &str, cfgs: Vec<String>) {
    app.want(key, Duration::from_secs(3600), move |c| {
        let mut m = Map::new();
        for cfg in cfgs { m.insert(cfg.clone(), c.call("uci", "get", json!({ "config": cfg })).unwrap_or(json!({ "values": {} }))); }
        Ok(Value::Object(m))
    });
}
fn fill(w: &mut Win, fields: &[F], cfgs: &Value) {
    for x in fields {
        let v = resolve(&x.p, cfgs).map(|(c, sname, o)| cfgs[&c]["values"][&sname][&o].clone()).unwrap_or(Value::Null);
        if x.t == 'b' {
            let raw = if v.is_null() { x.def.to_string() } else { s(&v) };
            w.b.insert(x.p.clone(), (raw == "1") != x.inv);
        } else {
            let raw = if v.is_null() { x.def.to_string() } else { s(&v) };
            w.f.insert(x.p.clone(), raw);
        }
    }
}
fn draw_fields(ui: &mut egui::Ui, w: &mut Win, fields: &[F], id: &str) {
    form_grid(ui, id, |ui| {
        for x in fields {
            label(ui, x.l);
            match x.t {
                'b' => { switch(ui, w.b.entry(x.p.clone()).or_insert(false)); }
                's' => { let mut o = x.o.clone(); let v = w.f.entry(x.p.clone()).or_default(); if !v.is_empty() && !o.iter().any(|a| &a.0 == v) { o.insert(0, (v.clone(), v.clone())); } combo(ui, (id, &x.p), v, &o); }
                c => { text_in(ui, w.f.entry(x.p.clone()).or_default(), x.ph, c == 'p'); }
            }
            ui.end_row();
        }
    });
}
/// the uci changes of a form: ((config, section) -> values, list of (config, section, option) to delete when empty)
fn form_values(w: &Win, fields: &[F], cfgs: &Value) -> Result<(Vec<(String, String, Map<String, Value>)>, Vec<(String, String, String)>), String> {
    let mut out: Vec<(String, String, Map<String, Value>)> = Vec::new();
    let mut dels: Vec<(String, String, String)> = Vec::new();
    for x in fields {
        let (c, sname, o) = resolve(&x.p, cfgs).ok_or(format!("{}: not found on the router", x.l))?;
        if x.t == 'b' {
            let v = json!(if w.b.get(&x.p).copied().unwrap_or(false) != x.inv { "1" } else { "0" });
            match out.iter_mut().find(|e| e.0 == c && e.1 == sname) { Some(e) => { e.2.insert(o, v); } None => { let mut m = Map::new(); m.insert(o, v); out.push((c, sname, m)); } }
        } else {
            let t = w.f.get(&x.p).cloned().unwrap_or_default();
            if x.list {
                let items: Vec<&str> = t.split_whitespace().collect();
                if items.is_empty() { dels.push((c, sname, o)); }
                else {
                    let v = json!(items);
                    match out.iter_mut().find(|e| e.0 == c && e.1 == sname) { Some(e) => { e.2.insert(o, v); } None => { let mut m = Map::new(); m.insert(o, v); out.push((c, sname, m)); } }
                }
            } else {
                let v = json!(t.trim());
                match out.iter_mut().find(|e| e.0 == c && e.1 == sname) { Some(e) => { e.2.insert(o, v); } None => { let mut m = Map::new(); m.insert(o, v); out.push((c, sname, m)); } }
            }
        }
    }
    Ok((out, dels))
}
fn form_save(app: &mut App, name: &str, changes: (Vec<(String, String, Map<String, Value>)>, Vec<(String, String, String)>), cfgs: Value, extra: Option<Box<dyn FnOnce(&mut api::Client) -> Result<(), String> + Send>>) {
    let (sets, dels) = changes;
    app.job(&format!("w:{name}"), move |c| {
        for (cfg, sec, vals) in sets {
            if cfgs[&cfg]["values"].get(&sec).is_none() {
                let typ = if cfg == "ddns" { "service" } else { "kullabox" };
                c.call("uci", "add", json!({ "config": cfg, "type": typ, "name": sec }))?;
            }
            c.call("uci", "set", json!({ "config": cfg, "section": sec, "values": vals }))?;
        }
        for (cfg, sec, opt) in dels {
            let _ = c.call("uci", "delete", json!({ "config": cfg, "section": sec, "option": opt }));
        }
        if let Some(x) = extra { x(c)?; }
        uci_apply(c)
    });
}

fn form_page(app: &mut App, ui: &mut egui::Ui, w: &mut Win, fields: &[F]) {
    let mut cfgs: Vec<String> = fields.iter().map(|x| x.p.split('.').next().unwrap_or("").to_string()).collect();
    cfgs.dedup();
    let key = format!("cfg:{}", w.key);
    load_configs(app, &key, cfgs);
    let Some(r) = app.get(&key).cloned() else { ui.spinner(); return };
    let v = match r { Ok(v) => v, Err(e) => { err(ui, &e); return } };
    if !w.loaded { fill(w, fields, &v); w.loaded = true; }
    let t = title(&w.key);
    card(ui, "", |ui| {
        draw_fields(ui, w, fields, &w.key.clone());
        ui.add_space(6.0);
        ui.horizontal(|ui| { ui.add_space(188.0); if primary_btn(ui, "Save & Apply").clicked() {
            match form_values(w, fields, &v) { Ok(ch) => form_save(app, t, ch, v.clone(), None), Err(e) => app.say(e, false) }
        } });
    });
}

// ------------------------------------------------------------------------------------------------ lists --------
pub struct L { config: &'static str, typ: &'static str, cols: Vec<(&'static str, &'static str)>, fields: Vec<(&'static str, &'static str, Vec<(String, String)>, bool)>,
    defaults: Vec<(&'static str, Value)>, prefix: &'static str, filter: fn(&Value) -> bool }
fn o(v: &[(&str, &str)]) -> Vec<(String, String)> { v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() }
fn list_def(key: &str) -> Option<L> {
    let any: fn(&Value) -> bool = |_| true;
    Some(match key {
        "fwd" => L { config: "firewall", typ: "redirect", filter: |r| s(&r["target"]) != "SNAT" && s(&r["name"]) != "KullaBox-DMZ",
            cols: vec![("name", "Name"), ("proto", "Protocol"), ("src_dport", "External port"), ("dest_ip", "Internal IP"), ("dest_port", "Internal port")],
            fields: vec![("name", "Name", vec![], false), ("proto", "Protocol", o(&[("tcp", "TCP"), ("udp", "UDP"), ("tcp udp", "TCP+UDP")]), false), ("src_dport", "External port", vec![], false),
                ("dest_ip", "Internal IP", vec![], true), ("dest_port", "Internal port", vec![], false)],
            defaults: vec![("src", json!("wan")), ("dest", json!("lan")), ("target", json!("DNAT"))], prefix: "" },
        "route" => L { config: "network", typ: "route", filter: any, cols: vec![("interface", "Interface"), ("target", "Destination"), ("netmask", "Netmask"), ("gateway", "Gateway")],
            fields: vec![("interface", "Interface", o(&[("lan", "LAN"), ("wan", "WAN")]), false), ("target", "Destination", vec![], true), ("netmask", "Netmask", vec![], true), ("gateway", "Gateway", vec![], true)],
            defaults: vec![], prefix: "" },
        "bind" => L { config: "dhcp", typ: "host", filter: any, cols: vec![("name", "Name"), ("mac", "MAC"), ("ip", "IP")],
            fields: vec![("name", "Name", vec![], false), ("mac", "MAC", vec![], false), ("ip", "IP", vec![], true)], defaults: vec![], prefix: "" },
        "macf" => L { config: "firewall", typ: "rule", filter: |r| s(&r["name"]).starts_with("KB-MAC"), cols: vec![("src_mac", "MAC"), ("name", "Name")],
            fields: vec![("name", "Name", vec![], false), ("src_mac", "MAC", vec![], false)], defaults: vec![("src", json!("lan")), ("dest", json!("wan")), ("target", json!("REJECT"))], prefix: "KB-MAC " },
        "ipf" => L { config: "firewall", typ: "rule", filter: |r| s(&r["name"]).starts_with("KB-IP"), cols: vec![("src_ip", "IP"), ("dest_port", "Port"), ("name", "Name")],
            fields: vec![("name", "Name", vec![], false), ("src_ip", "IP", vec![], true), ("dest_port", "Port (optional)", vec![], false)],
            defaults: vec![("src", json!("lan")), ("dest", json!("wan")), ("target", json!("REJECT"))], prefix: "KB-IP " },
        _ => return None,
    })
}
fn list_page(app: &mut App, ui: &mut egui::Ui, w: &mut Win, l: &L) {
    let key = format!("cfg:{}", w.key);
    load_configs(app, &key, vec![l.config.to_string()]);
    let Some(r) = app.get(&key).cloned() else { ui.spinner(); return };
    let v = match r { Ok(v) => v, Err(e) => { err(ui, &e); return } };
    let vals = v[l.config]["values"].as_object().cloned().unwrap_or_default();
    let rows: Vec<(String, Vec<RichText>)> = sections_of(&vals, l.typ).into_iter().filter(|(_, x)| (l.filter)(x))
        .map(|(n, x)| (n.clone(), l.cols.iter().map(|(c, _)| RichText::new(s(&x[*c]))).collect())).collect();
    let t = title(&w.key);
    card(ui, "", |ui| {
        ui.horizontal(|ui| {
            if primary_btn(ui, "+ Add").clicked() { w.editing = Some("+".into()); w.f.clear(); for (k, _, op, _) in &l.fields { w.f.insert(k.to_string(), op.first().map(|x| x.0.clone()).unwrap_or_default()); } }
            if let Some(sel) = w.sel.clone() {
                if ghost_btn(ui, "Edit").clicked() {
                    w.editing = Some(sel.clone()); w.f.clear();
                    for (k, _, _, _) in &l.fields { w.f.insert(k.to_string(), s(&vals[&sel][*k])); }
                }
                if danger_btn(ui, "Remove").clicked() {
                    let (cfg, sec) = (l.config.to_string(), sel.clone());
                    app.job(&format!("w:{t}"), move |c| { c.call("uci", "delete", json!({ "config": cfg, "section": sec }))?; uci_apply(c) });
                    w.sel = None;
                }
            }
        });
        ui.add_space(4.0);
        if rows.is_empty() { ui.label(RichText::new("Nothing here yet.").color(muted())); }
        let head: Vec<&str> = l.cols.iter().map(|c| c.1).collect();
        if let Some(k) = table(ui, &format!("lt{}", w.id), &head, &rows, &w.sel) { w.sel = Some(k); }
    });
    if let Some(ed) = w.editing.clone() {
        card(ui, if ed == "+" { "New" } else { "Edit" }, |ui| {
            form_grid(ui, ("le", w.id), |ui| {
                for (k, lab, op, _) in &l.fields {
                    label(ui, lab);
                    let v = w.f.entry(k.to_string()).or_default();
                    if op.is_empty() { text_in(ui, v, "", false); } else { combo(ui, (w.id, *k), v, op); }
                    ui.end_row();
                }
            });
            ui.horizontal(|ui| {
                ui.add_space(188.0);
                if primary_btn(ui, "Save & Apply").clicked() {
                    let mut m = Map::new();
                    for (k, lab, _, check) in &l.fields {
                        let mut x = w.f.get(*k).cloned().unwrap_or_default().trim().to_string();
                        if *check && !x.is_empty() && !ip4(&x) { app.say(format!("{lab}: invalid address"), false); return; }
                        if *k == "name" && !l.prefix.is_empty() && !x.starts_with(l.prefix.trim()) { x = format!("{}{}", l.prefix, x); }
                        let val = if *k == "proto" && x.contains(' ') { json!(x.split(' ').collect::<Vec<_>>()) } else { json!(x) };
                        m.insert(k.to_string(), val);
                    }
                    let (cfg, typ, new) = (l.config.to_string(), l.typ.to_string(), ed == "+");
                    if new { for (k, d) in &l.defaults { m.entry(k.to_string()).or_insert(d.clone()); } }
                    let sec = ed.clone();
                    app.job(&format!("w:{t}"), move |c| {
                        if new { c.call("uci", "add", json!({ "config": cfg, "type": typ, "values": m }))?; }
                        else { c.call("uci", "set", json!({ "config": cfg, "section": sec, "values": m }))?; }
                        uci_apply(c)
                    });
                }
                if ghost_btn(ui, "Cancel").clicked() { w.editing = None; }
            });
        });
    }
}

// ------------------------------------------------------------------------------------------------ status -------
fn status(app: &mut App, ui: &mut egui::Ui) {
    app.want("status", Duration::from_secs(4), |c| {
        let info = c.call("system", "info", json!({}))?;
        let about = c.call("kullabox", "about", json!({})).unwrap_or(Value::Null);
        let health = c.call("kullabox", "health", json!({})).unwrap_or(Value::Null);
        let dev = c.call("network.device", "status", json!({})).unwrap_or(Value::Null);
        let ifs = c.call("network.interface", "dump", json!({})).unwrap_or(Value::Null);
        let wl = c.call("uci", "get", json!({ "config": "wireless" })).unwrap_or(Value::Null);
        let mut ncl = 0;
        for d in c.list("hostapd.*").unwrap_or_default() { ncl += c.call(&d, "get_clients", json!({})).ok().and_then(|v| v["clients"].as_object().map(|o| o.len())).unwrap_or(0); }
        Ok(json!({ "info": info, "about": about, "health": health, "dev": dev, "if": ifs["interface"], "wl": wl["values"], "ncl": ncl }))
    });
    let Some(r) = app.get("status").cloned() else { ui.spinner(); return };
    let v = match r { Ok(v) => v, Err(e) => { err(ui, &e); return } };
    // back panel: the ports and their lights
    card(ui, "Back panel ports", |ui| {
        ui.columns(4, |c| {
            for (i, p) in ["wan", "lan1", "lan2", "lan3"].into_iter().enumerate() {
                let d = &v["dev"][p];
                let up = d["carrier"].as_bool().unwrap_or(false);
                egui::Frame::new().fill(if up { good_tint() } else { card_bg() }).corner_radius(CornerRadius::same(8))
                    .stroke(Stroke::new(1.0_f32, if up { GOOD } else { line() })).inner_margin(egui::Margin::symmetric(10, 8)).show(&mut c[i], |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                            if up { ui.painter().circle_filled(r.center(), 4.0, GOOD); } else { ui.painter().circle_stroke(r.center(), 3.6, Stroke::new(1.2_f32, muted())); }
                            ui.label(RichText::new(p.to_uppercase()).font(bold(13.0)).color(if up { ink() } else { muted() }));
                        });
                        ui.label(RichText::new(if up { s(&d["speed"]).replace('F', " Mbps") } else { "NO CABLE".into() }).font(mono(11.0)).color(muted()));
                    });
            }
        });
    });
    let i = &v["info"];
    let mem = &i["memory"];
    let (tot, avail) = (mem["total"].as_f64().unwrap_or(1.0), mem["available"].as_f64().or(mem["free"].as_f64()).unwrap_or(0.0));
    let mem_pct = ((1.0 - avail / tot.max(1.0)) * 100.0) as f32;
    let h = &v["health"];
    ui.columns(2, |cols| {
        card(&mut cols[0], "System & Health", |ui| {
            let cpu = (i["load"][0].as_f64().unwrap_or(0.0) / 65536.0 * 50.0).min(100.0) as f32;
            let cpu_col = if cpu >= 80.0 { BAD } else if cpu >= 60.0 { WARN } else { GOOD };
            let temp_pill = |ui: &mut egui::Ui, label_txt: &str, t: f64| {
                let col = if t >= 85.0 { BAD } else if t >= 70.0 { WARN } else { GOOD };
                ui.horizontal(|ui| {
                    ui.label(RichText::new(label_txt.to_uppercase()).font(mono(12.5)).color(sub_ink()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { pill(ui, &format!("{t:.0} °C"), col); });
                });
            };
            kv(ui, "Version", b(s(&v["about"]["version"])));
            kv(ui, "Uptime", b(dur(i["uptime"].as_u64().unwrap_or(0))));
            ui.horizontal(|ui| {
                ui.label(RichText::new("CPU LOAD").font(mono(12.5)).color(sub_ink()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("{cpu:.0}%")).font(bold(13.0)).color(cpu_col));
                    bar(ui, cpu, cpu_col);
                });
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new("MEMORY").font(mono(12.5)).color(sub_ink()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(b(format!("{mem_pct:.0}% / {:.0} MB", tot / 1048576.0)));
                    bar(ui, mem_pct, if mem_pct >= 85.0 { WARN } else { BLUE });
                });
            });
            if let Some(t) = h["cpu"].as_f64() { temp_pill(ui, "CPU temp", t); }
            if let Some(arr) = h["wifi"].as_array() {
                for w in arr {
                    if let Some(t) = w["temp"].as_f64() {
                        temp_pill(ui, &format!("Wi-Fi {} temp", s(&w["band"])), t);
                    }
                }
            }
            if let (Some(u), Some(t)) = (h["storage"]["used"].as_f64(), h["storage"]["total"].as_f64()) {
                let st_pct = (u / t.max(1.0) * 100.0) as f32;
                ui.horizontal(|ui| {
                    ui.label(RichText::new("STORAGE").font(mono(12.5)).color(sub_ink()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(b(format!("{st_pct:.0}% / {}", bytes(t * 1024.0))));
                        bar(ui, st_pct, if st_pct >= 85.0 { WARN } else { ORANGE_DK });
                    });
                });
            }
            if let (Some(cnt), Some(max)) = (h["conntrack"]["count"].as_u64(), h["conntrack"]["max"].as_u64()) {
                let ct_pct = if max > 0 { (cnt as f32 / max as f32 * 100.0).min(100.0) } else { 0.0 };
                ui.horizontal(|ui| {
                    ui.label(RichText::new("CONNECTIONS").font(mono(12.5)).color(sub_ink()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(b(format!("{cnt} / {max}")));
                        bar(ui, ct_pct, if ct_pct >= 80.0 { WARN } else { GOOD });
                    });
                });
            }
            ui.add_space(6.0);
            if ghost_btn(ui, "Export Report").clicked() {
                app.job("w:Report", |c| {
                    let b = c.call("system", "board", json!({})).unwrap_or(Value::Null);
                    let i = c.call("system", "info", json!({})).unwrap_or(Value::Null);
                    let ab = c.call("kullabox", "about", json!({})).unwrap_or(Value::Null);
                    let log = c.call("kullabox", "term", json!({ "cmd": "logread | tail -n 500", "cwd": "/root" })).map(|r| s(&r["output"])).unwrap_or_default();
                    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
                    let txt = format!("KullaOS Status Report\nModel: {}\nVersion: {}\nUptime: {}s\n\nLog:\n{log}", s(&b["model"]), s(&ab["version"]), s(&i["uptime"]));
                    let p = api::save_download(&format!("kullaos-report-{secs}.txt"), &txt);
                    Ok(json!({ "path": p }))
                });
            }
        });
        let ui = &mut cols[1];
        card(ui, "Wi-Fi radios", |ui| {
            for (r, bd) in [("default_radio0", "2.4G"), ("default_radio1", "5.0G")] {
                let x = &v["wl"][r];
                let on = s(&x["disabled"]) != "1";
                ui.horizontal(|ui| {
                    ui.label(RichText::new(bd).font(mono(12.5)).color(sub_ink()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { pill(ui, if on { "On" } else { "Off" }, if on { GOOD } else { muted() }); ui.label(b(s(&x["ssid"]))); });
                });
            }
            kv(ui, "Clients", b(v["ncl"].as_u64().unwrap_or(0).to_string()));
            ui.add_space(6.0);
            if ghost_btn(ui, "Wi-Fi Clients →").clicked() { app.to_open.push("clients".into()); }
        });
        card(ui, "Networks", |ui| {
            form_grid(ui, "nets", |ui| {
                for n in v["if"].as_array().cloned().unwrap_or_default() {
                    let name = s(&n["interface"]);
                    if name == "loopback" { continue; }
                    let ip = n["ipv4-address"].as_array().and_then(|a| a.first().cloned()).map(|x| format!("{}/{}", s(&x["address"]), s(&x["mask"]))).unwrap_or_else(|| "–".into());
                    label(ui, &name.to_uppercase());
                    ui.horizontal(|ui| { pill(ui, if n["up"].as_bool().unwrap_or(false) { "up" } else { "down" }, if n["up"].as_bool().unwrap_or(false) { GOOD } else { muted() }); ui.label(ip); });
                    ui.end_row();
                }
            });
        });
    });
}

// ------------------------------------------------------------------------------------------------ Wi-Fi --------
fn wireless(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:wireless", vec!["wireless".into(), "kullabox".into()]);
    let Some(r) = app.get("cfg:wireless").cloned() else { ui.spinner(); return };
    let v = match r { Ok(v) => v, Err(e) => { err(ui, &e); return } };
    let smart = s(&v["kullabox"]["values"]["wifi"]["smart"]) == "1";
    let (a, b) = (wifi_fields(0, "2.4G", smart), wifi_fields(1, "5G", smart));
    if !w.loaded { fill(w, &a, &v); fill(w, &b, &v); w.b.insert("smart".into(), smart); w.loaded = true; }
    card(ui, "", |ui| {
        form_grid(ui, "sc", |ui| {
            label(ui, "Smart Connect");
            ui.vertical(|ui| {
                switch(ui, w.b.get_mut("smart").unwrap());
                ui.label(RichText::new("One name and password for both bands; devices pick the band themselves (802.11k/v). The name and password are taken from 2.4G.").size(12.5).color(muted()));
            });
            ui.end_row();
            ui.label("");
            if primary_btn(ui, "Apply").clicked() {
                let on = w.b["smart"];
                let has = v["kullabox"]["values"].get("wifi").is_some();
                app.job("w:Smart Connect", move |c| {
                    let x = if on { "1" } else { "0" };
                    if !has { c.call("uci", "add", json!({ "config": "kullabox", "type": "kullabox", "name": "wifi" }))?; }
                    c.call("uci", "set", json!({ "config": "kullabox", "section": "wifi", "values": { "smart": x } }))?;
                    for sec in ["default_radio0", "default_radio1"] { c.call("uci", "set", json!({ "config": "wireless", "section": sec, "values": { "ieee80211k": x, "bss_transition": x } }))?; }
                    if on { copy_shared(c)?; }
                    uci_apply(c)
                });
            }
            ui.end_row();
        });
    });
    ui.columns(2, |cols| {
        for (i, (fs, t)) in [(&a, if smart { "Wi-Fi network (2.4G + 5G) · 2.4G radio" } else { "Wi-Fi 2.4G" }), (&b, if smart { "5G radio" } else { "Wi-Fi 5G" })].into_iter().enumerate() {
            card(&mut cols[i], t, |ui| {
                if smart && i == 1 { ui.label(RichText::new("Smart Connect is on: the name, password and network settings come from 2.4G.").size(12.5).color(muted())); }
                draw_fields(ui, w, fs, &format!("wf{i}"));
                ui.add_space(4.0);
                if primary_btn(ui, "Save & Apply").clicked() {
                    for x in fs.iter().filter(|x| x.p.ends_with(".key")) {
                        let k = w.f.get(&x.p).cloned().unwrap_or_default();
                        let enc = w.f.get(&x.p.replace(".key", ".encryption")).cloned().unwrap_or_default();
                        if enc != "none" && (k.len() < 8 || k.len() > 63) { app.say("The password needs 8 to 63 characters", false); return; }
                    }
                    match form_values(w, fs, &v) {
                        Ok(ch) => form_save(app, if i == 0 { "Wi-Fi 2.4G" } else { "Wi-Fi 5G" }, ch, v.clone(), if smart && i == 0 { Some(Box::new(|c: &mut api::Client| copy_shared(c).map(|_| ()))) } else { None }),
                        Err(e) => app.say(e, false),
                    }
                }
            });
        }
    });
}
/// Smart Connect: the 5G network takes the 2.4G network's name, password and settings
fn copy_shared(c: &mut api::Client) -> Result<Value, String> {
    let w = c.call("uci", "get", json!({ "config": "wireless", "section": "default_radio0" }))?;
    let s0 = &w["values"];
    let mut m = Map::new();
    for k in ["disabled", "ssid", "encryption", "key", "hidden", "isolate", "ieee80211r"] {
        if k == "key" && s(&s0["encryption"]) == "none" { continue; }
        m.insert(k.into(), json!(if s(&s0[k]).is_empty() && k != "key" { "0".to_string() } else { s(&s0[k]) }));
    }
    if s(&s0["encryption"]) == "none" { let _ = c.call("uci", "delete", json!({ "config": "wireless", "section": "default_radio1", "option": "key" })); }
    c.call("uci", "set", json!({ "config": "wireless", "section": "default_radio1", "values": m }))
}

pub fn is_mac(s: &str) -> bool {
    let parts: Vec<&str> = s.split(':').collect();
    parts.len() == 6 && parts.iter().all(|p| p.len() == 2 && p.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn uci_list(v: &Value) -> Vec<String> {
    match v {
        Value::Array(a) => a.iter().map(|x| s(x).trim().to_lowercase()).filter(|x| !x.is_empty()).collect(),
        Value::String(t) => t.split_whitespace().map(|x| x.to_lowercase()).filter(|x| !x.is_empty()).collect(),
        _ => vec![],
    }
}

fn save_nickname(c: &mut api::Client, mac: &str, name: &str) -> Result<Value, String> {
    let kb = c.call("uci", "get", json!({ "config": "kullabox" })).map(|v| v["values"].clone()).unwrap_or(Value::Null);
    if kb.get("names").is_none() {
        c.call("uci", "add", json!({ "config": "kullabox", "type": "kullabox", "name": "names" }))?;
    }
    let key = oui::mac_key(mac);
    let clean = name.trim();
    if clean.is_empty() {
        let _ = c.call("uci", "delete", json!({ "config": "kullabox", "section": "names", "option": key }));
    } else {
        c.call("uci", "set", json!({ "config": "kullabox", "section": "names", "values": { key: clean } }))?;
    }
    uci_apply(c)
}

fn pin_static_ip(c: &mut api::Client, mac: &str, ip: &str, name: &str) -> Result<Value, String> {
    let m = mac.trim().to_lowercase();
    let dh = c.call("uci", "get", json!({ "config": "dhcp" }))?;
    for (k, x) in dh["values"].as_object().cloned().unwrap_or_default() {
        if s(&x[".type"]) == "host" && uci_list(&x["mac"]).contains(&m) {
            c.call("uci", "set", json!({ "config": "dhcp", "section": k, "values": { "ip": ip, "name": name } }))?;
            return uci_apply(c);
        }
    }
    let label_n = if name.trim().is_empty() { m.replace(':', "") } else { name.trim().to_string() };
    c.call("uci", "add", json!({ "config": "dhcp", "type": "host", "values": { "name": label_n, "mac": m, "ip": ip } }))?;
    uci_apply(c)
}

fn set_wifi_block(c: &mut api::Client, mac: &str, block: bool) -> Result<Value, String> {
    let m = mac.trim().to_lowercase();
    let wl = c.call("uci", "get", json!({ "config": "wireless" }))?;
    for (k, x) in wl["values"].as_object().cloned().unwrap_or_default() {
        if s(&x[".type"]) != "wifi-iface" || s(&x["mode"]) != "ap" || s(&x["macfilter"]) == "allow" { continue; }
        let mut l: Vec<String> = uci_list(&x["maclist"]).into_iter().filter(|a| a != &m).collect();
        if block { l.push(m.clone()); }
        if !l.is_empty() {
            c.call("uci", "set", json!({ "config": "wireless", "section": k, "values": { "macfilter": "deny", "maclist": l } }))?;
        } else {
            let _ = c.call("uci", "delete", json!({ "config": "wireless", "section": k, "option": "macfilter" }));
            let _ = c.call("uci", "delete", json!({ "config": "wireless", "section": k, "option": "maclist" }));
        }
    }
    let res = uci_apply(c)?;
    if block {
        for d in c.list("hostapd.*").unwrap_or_default() {
            let _ = c.call(&d, "del_client", json!({ "addr": m, "reason": 5, "deauth": true, "ban_time": 0 }));
        }
    }
    Ok(res)
}

fn forget_client(c: &mut api::Client, dev: &str, mac: &str) -> Result<Value, String> {
    let m = mac.trim().to_lowercase();
    let mut ch = false;
    let wl = c.call("uci", "get", json!({ "config": "wireless" }))?;
    for (k, x) in wl["values"].as_object().cloned().unwrap_or_default() {
        if s(&x[".type"]) != "wifi-iface" { continue; }
        let l = uci_list(&x["maclist"]);
        if !l.contains(&m) { continue; }
        let n: Vec<String> = l.into_iter().filter(|a| a != &m).collect();
        ch = true;
        if !n.is_empty() {
            c.call("uci", "set", json!({ "config": "wireless", "section": k, "values": { "maclist": n } }))?;
        } else {
            let _ = c.call("uci", "delete", json!({ "config": "wireless", "section": k, "option": "macfilter" }));
            let _ = c.call("uci", "delete", json!({ "config": "wireless", "section": k, "option": "maclist" }));
        }
    }
    if let Ok(dh) = c.call("uci", "get", json!({ "config": "dhcp" })) {
        for (k, x) in dh["values"].as_object().cloned().unwrap_or_default() {
            if s(&x[".type"]) == "host" && uci_list(&x["mac"]).contains(&m) {
                c.call("uci", "delete", json!({ "config": "dhcp", "section": k }))?;
                ch = true;
            }
        }
    }
    if ch { uci_apply(c)?; }
    let _ = c.call("kullabox", "forget", json!({ "mac": m }));
    let _ = c.call(dev, "del_client", json!({ "addr": m, "reason": 5, "deauth": true, "ban_time": 0 }));
    Ok(Value::Null)
}

fn clients(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    app.want("clients", Duration::from_secs(3), |c| {
        let mut out = Map::new();
        let mut ssids = Map::new();
        let mut times = Map::new();
        for d in c.list("hostapd.*")? {
            let v = c.call(&d, "get_clients", json!({})).unwrap_or(Value::Null);
            let iface = d.strip_prefix("hostapd.").unwrap_or(&d);
            if let Ok(info) = c.call("iwinfo", "info", json!({ "device": iface })) { ssids.insert(d.clone(), info["ssid"].clone()); }
            if let Ok(al) = c.call("iwinfo", "assoclist", json!({ "device": iface })) {
                if let Some(arr) = al["results"].as_array() {
                    for st in arr {
                        let m = s(&st["mac"]).to_lowercase();
                        let ct = st["connected_time"].as_u64().or(st["connected"].as_u64()).unwrap_or(0);
                        if !m.is_empty() && ct > 0 { times.insert(m, json!(ct)); }
                    }
                }
            }
            out.insert(d, v["clients"].clone());
        }
        let hosts = c.call("kullabox", "hosts", json!({})).unwrap_or(Value::Null);
        let wl = c.call("uci", "get", json!({ "config": "wireless" })).map(|v| v["values"].clone()).unwrap_or(Value::Null);
        let kb = c.call("uci", "get", json!({ "config": "kullabox" })).map(|v| v["values"].clone()).unwrap_or(Value::Null);
        Ok(json!({ "ap": out, "ssids": ssids, "times": times, "hosts": hosts["hosts"], "wl": wl, "names": kb["names"] }))
    });
    let Some(r) = app.get("clients").cloned() else { ui.spinner(); return };
    let v = match r { Ok(v) => v, Err(e) => { err(ui, &e); return } };
    let names = &v["names"];

    let mut rows = Vec::new();
    let mut devof: HashMap<String, (String, String, String)> = HashMap::new();
    let now_inst = Instant::now();
    for (d, cl) in v["ap"].as_object().cloned().unwrap_or_default() {
        let band = if d.contains("phy0") { "2.4G" } else { "5G" };
        let ssid = s(&v["ssids"][&d]);
        for (mac, c) in cl.as_object().cloned().unwrap_or_default() {
            let m = mac.to_lowercase();
            let ip = s(&v["hosts"][m.as_str()]["ip"]);
            let name = oui::display_name(names, &v["hosts"], &m);
            devof.insert(m.clone(), (d.clone(), ip.clone(), name.clone()));

            let sig = c["signal"].as_i64().unwrap_or(0);
            let exp = ((sig + 90) as f64 * 2.5).clamp(0.0, 100.0) as i64;
            let (rx_b, tx_b) = (c["bytes"]["rx"].as_f64().unwrap_or(0.0), c["bytes"]["tx"].as_f64().unwrap_or(0.0));
            let use_ = rx_b + tx_b;

            let rate_str = {
                let entry = app.client_rates.entry(m.clone()).or_insert((now_inst, rx_b, tx_b, 0.0, 0.0));
                if (rx_b != entry.1 || tx_b != entry.2) && now_inst.duration_since(entry.0).as_secs_f64() >= 0.5 {
                    let dt = now_inst.duration_since(entry.0).as_secs_f64();
                    entry.3 = ((tx_b - entry.2).max(0.0) * 8.0 / dt / 1e6).max(0.0);
                    entry.4 = ((rx_b - entry.1).max(0.0) * 8.0 / dt / 1e6).max(0.0);
                    entry.0 = now_inst;
                    entry.1 = rx_b;
                    entry.2 = tx_b;
                }
                if entry.3 > 0.0 || entry.4 > 0.0 {
                    format!("{:.2} / {:.2}", entry.3, entry.4)
                } else {
                    let lr = |x: &Value| x.as_f64().map(|r| format!("{:.0}", r / 1000.0)).unwrap_or_else(|| "–".into());
                    format!("{} / {}", lr(&c["rate"]["tx"]), lr(&c["rate"]["rx"]))
                }
            };

            let std = if c["he"].as_bool().unwrap_or(false) { "Wi-Fi 6" } else if c["vht"].as_bool().unwrap_or(false) { "Wi-Fi 5" } else if c["ht"].as_bool().unwrap_or(false) { "Wi-Fi 4" } else { "Wi-Fi" };
            let ct = c["connected_time"].as_u64().or_else(|| v["times"][m.as_str()].as_u64()).unwrap_or(0);
            let vend = oui::vendor(&m);

            rows.push((m.clone(), vec![
                RichText::new(if name.is_empty() { "Unknown".into() } else { name }).strong(),
                RichText::new(vend).color(muted()),
                RichText::new(&m).monospace().size(12.0),
                RichText::new(if ip.is_empty() { "–".into() } else { ip }),
                RichText::new(format!("{band} · {std}")),
                RichText::new(if ssid.is_empty() { "–".into() } else { ssid.clone() }),
                RichText::new(format!("{exp}%")).strong().color(if exp >= 70 { GOOD } else if exp >= 40 { WARN } else { BAD }),
                RichText::new(format!("{sig} dBm")).color(muted()),
                RichText::new(rate_str).color(BLUE),
                RichText::new(bytes(use_)),
                RichText::new(if ct > 0 { dur(ct) } else { "–".into() }).color(muted()),
            ]));
        }
    }
    rows.sort_by(|a, b| a.0.cmp(&b.0));

    let mut blocked: Vec<String> = Vec::new();
    if let Some(wl) = v["wl"].as_object() {
        for (_, x) in wl {
            if s(&x[".type"]) == "wifi-iface" && s(&x["mode"]) == "ap" && s(&x["macfilter"]) == "deny" {
                for m in uci_list(&x["maclist"]) {
                    if !blocked.contains(&m) { blocked.push(m); }
                }
            }
        }
    }
    blocked.sort();

    card(ui, "Connected clients", |ui| {
        ui.horizontal_wrapped(|ui| {
            pill(ui, &format!("{} connected", rows.len()), GOOD);
            if !blocked.is_empty() { pill(ui, &format!("{} blocked", blocked.len()), BAD); }
            if let Some(m) = w.sel.clone() {
                if let Some((d, ip, dname)) = devof.get(&m).cloned() {
                    ui.add_space(6.0);
                    if white_btn(ui, "Rename", 28.0).clicked() {
                        w.editing = Some(m.clone());
                        w.f.insert("rename".into(), dname.clone());
                    }
                    if !ip.is_empty() && white_btn(ui, "Pin IP", 28.0).clicked() {
                        let (m2, ip2, n2) = (m.clone(), ip, dname);
                        app.job("w:Pin IP", move |c| pin_static_ip(c, &m2, &ip2, &n2));
                    }
                    if ghost_btn(ui, "Reconnect").clicked() {
                        let (d2, m2) = (d, m.clone());
                        app.job("w:Reconnect", move |c| c.call(&d2, "del_client", json!({ "addr": m2, "reason": 5, "deauth": true, "ban_time": 0 })));
                    }
                    if danger_btn(ui, "Block").clicked() {
                        let m2 = m.clone();
                        app.job("w:Block", move |c| set_wifi_block(c, &m2, true));
                        w.sel = None;
                    }
                    if ghost_btn(ui, "Forget").clicked() {
                        let (d2, m2) = (devof[&m].0.clone(), m.clone());
                        app.job("w:Forget", move |c| forget_client(c, &d2, &m2));
                        w.sel = None;
                    }
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if white_btn(ui, "Refresh", 28.0).clicked() { app.data.remove("clients"); }
            });
        });
        if let Some(mac_ed) = w.editing.clone() {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(caps(&format!("Rename {mac_ed}")));
                text_in(ui, w.f.entry("rename".into()).or_default(), "Nickname (empty = clear)", false);
                if primary_btn(ui, "Save").clicked() {
                    let nn = w.f.get("rename").cloned().unwrap_or_default();
                    w.editing = None;
                    app.job("w:Rename", move |c| save_nickname(c, &mac_ed, &nn));
                }
                if ghost_btn(ui, "Cancel").clicked() { w.editing = None; }
            });
        }
        ui.add_space(6.0);
        if rows.is_empty() {
            ui.label(RichText::new("No Wi-Fi clients connected.").color(muted()));
        } else {
            if let Some(k) = table(ui, "cl", &["Name", "Vendor", "MAC", "IP", "Band", "SSID", "Exp", "Signal", "Down / Up (Mbps)", "Usage", "Time"], &rows, &w.sel) { w.sel = Some(k); }
            ui.label(RichText::new("Select a client to Rename, Pin IP, Reconnect, Block or Forget.").size(12.0).color(muted()));
        }
    });

    card(ui, "Blocked", |ui| {
        if blocked.is_empty() {
            ui.label(RichText::new("No blocked devices.").color(muted()));
        } else {
            egui::Grid::new("bl").striped(true).num_columns(3).spacing([24.0, 8.0]).show(ui, |ui| {
                ui.label(caps("MAC"));
                ui.label(caps("Device"));
                ui.label(caps("Action"));
                ui.end_row();
                for m in &blocked {
                    ui.label(RichText::new(m).font(bold(12.5)).color(ink()));
                    let name = oui::display_name(names, &v["hosts"], m);
                    ui.label(if name.is_empty() { RichText::new("–").color(muted()) } else { RichText::new(name).color(ink()) });
                    if ghost_btn(ui, "Unblock").clicked() {
                        let m2 = m.clone();
                        app.job("w:Unblock", move |c| set_wifi_block(c, &m2, false));
                    }
                    ui.end_row();
                }
            });
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            text_in(ui, w.f.entry("block_mac".into()).or_default(), "aa:bb:cc:dd:ee:ff", false);
            if danger_btn(ui, "Block MAC").clicked() {
                let m = w.f.get("block_mac").cloned().unwrap_or_default().trim().to_lowercase();
                if !is_mac(&m) {
                    app.say("Invalid MAC address", false);
                } else {
                    w.f.remove("block_mac");
                    app.job("w:Block", move |c| set_wifi_block(c, &m, true));
                }
            }
        });
    });
}

fn devices(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    app.want("hosts", Duration::from_secs(10), |c| {
        let h = c.call("kullabox", "hosts", json!({}))?;
        let kb = c.call("uci", "get", json!({ "config": "kullabox" })).map(|v| v["values"].clone()).unwrap_or(Value::Null);
        let dh = c.call("uci", "get", json!({ "config": "dhcp" })).map(|v| v["values"].clone()).unwrap_or(Value::Null);
        Ok(json!({ "hosts": h["hosts"], "names": kb["names"], "dhcp": dh }))
    });
    let Some(r) = app.get("hosts").cloned() else { ui.spinner(); return };
    let v = match r { Ok(v) => v, Err(e) => { err(ui, &e); return } };
    let names = &v["names"];
    let pinned: Vec<String> = v["dhcp"].as_object().map(|m| m.values().filter(|x| s(&x[".type"]) == "host").flat_map(|x| uci_list(&x["mac"])).collect()).unwrap_or_default();

    let mut info_map: HashMap<String, (String, String)> = HashMap::new();
    let mut rows: Vec<(String, Vec<RichText>)> = v["hosts"].as_object().cloned().unwrap_or_default().into_iter()
        .map(|(m, h)| {
            let dn = oui::display_name(names, &v["hosts"], &m);
            let ip = s(&h["ip"]);
            let is_pin = pinned.contains(&m);
            info_map.insert(m.clone(), (ip.clone(), dn.clone()));
            (m.clone(), vec![
                RichText::new(if dn.is_empty() { "–".into() } else { dn }).strong(),
                RichText::new(oui::vendor(&m)).color(muted()),
                RichText::new(if ip.is_empty() { "–".into() } else { ip }),
                RichText::new(m).monospace(),
                RichText::new(s(&h["dev"])),
                RichText::new(if is_pin { "Static" } else { "Dynamic" }).color(if is_pin { GOOD } else { muted() }),
            ])
        }).collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));

    card(ui, "Connected devices", |ui| {
        ui.horizontal(|ui| {
            pill(ui, &format!("{} devices", rows.len()), GOOD);
            if let Some(m) = w.sel.clone() {
                if let Some((ip, dname)) = info_map.get(&m).cloned() {
                    ui.add_space(6.0);
                    if white_btn(ui, "Rename", 28.0).clicked() {
                        w.editing = Some(m.clone());
                        w.f.insert("rename".into(), dname.clone());
                    }
                    if !ip.is_empty() && ghost_btn(ui, "Pin Static IP").clicked() {
                        let (m2, ip2, n2) = (m.clone(), ip, dname);
                        app.job("w:Pin IP", move |c| pin_static_ip(c, &m2, &ip2, &n2));
                    }
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if white_btn(ui, "Refresh", 28.0).clicked() { app.data.remove("hosts"); }
            });
        });
        if let Some(mac_ed) = w.editing.clone() {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(caps(&format!("Rename {mac_ed}")));
                text_in(ui, w.f.entry("rename".into()).or_default(), "Nickname (empty = clear)", false);
                if primary_btn(ui, "Save").clicked() {
                    let nn = w.f.get("rename").cloned().unwrap_or_default();
                    w.editing = None;
                    app.job("w:Rename", move |c| save_nickname(c, &mac_ed, &nn));
                }
                if ghost_btn(ui, "Cancel").clicked() { w.editing = None; }
            });
        }
        ui.add_space(6.0);
        if let Some(k) = table(ui, "dev", &["Name", "Vendor", "IP", "MAC", "Interface", "Lease"], &rows, &w.sel) { w.sel = Some(k); }
    });
}

// ------------------------------------------------------------------------------------------------ system -------
pub fn ver_newer(latest: &str, current: &str) -> bool {
    let parse = |s: &str| -> Vec<u64> {
        s.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).filter_map(|x| x.parse().ok()).collect()
    };
    let (a, b) = (parse(latest), parse(current));
    if a.is_empty() { return false; }
    for i in 0..a.len().max(b.len()) {
        let av = a.get(i).copied().unwrap_or(0);
        let bv = b.get(i).copied().unwrap_or(0);
        if av != bv { return av > bv; }
    }
    false
}
fn firmware(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    app.want("about", Duration::from_secs(300), |c| c.call("kullabox", "about", json!({})));

    card(ui, "Online update", |ui| {
        if let Some(Ok(v)) = app.get("about") { ui.label(RichText::new(format!("Installed: {}", s(&v["version"]))).strong()); }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if primary_btn(ui, "Check online").clicked() {
                app.data.remove("upd");
                let want_cl = app.get("changelog").is_none();
                app.job("upd", |c| {
                    let r = c.call("kullabox", "updateCheck", json!({}))?;
                    if r.get("error").is_some() || s(&r["latest"]).is_empty() {
                        let d = c.call("kullabox", "updateDiag", json!({})).unwrap_or(Value::Null);
                        return Ok(json!({ "error": r["error"], "diag": d }));
                    }
                    Ok(r)
                });
                if want_cl { app.job("changelog", |c| c.call("kullabox", "changelog", json!({}))); }
            }
            if let Some(Ok(v)) = app.get("upd").cloned() {
                if v.get("error").is_none() && ver_newer(&s(&v["latest"]), &s(&v["current"])) && ghost_btn(ui, "Download update").clicked() {
                    app.data.remove("dl");
                    app.job("dl", |c| c.call("kullabox", "updateDownload", json!({})));
                }
            }
            if app.pending.contains("upd") { ui.spinner(); }
        });
        match app.get("upd") {
            Some(Err(e)) => err(ui, e),
            Some(Ok(v)) => {
                if v.get("error").is_some() {
                    err(ui, &s(&v["error"]));
                    if let Some(d) = v["diag"].as_object() {
                        for (k, val) in d { ui.label(RichText::new(format!("  {k}: {}", s(val))).font(mono(11.5)).color(muted())); }
                    }
                } else if !ver_newer(&s(&v["latest"]), &s(&v["current"])) {
                    ui.colored_label(GOOD, format!("You have the latest version ({}).", s(&v["current"])));
                } else {
                    ui.colored_label(ORANGE_DK, RichText::new(format!("A new version is available: {}", s(&v["latest"]))).strong());
                    if !s(&v["notes"]).is_empty() { ui.label(s(&v["notes"])); }
                }
            }
            None => {}
        }
    });

    card(ui, "From file (.bin)", |ui| {
        ui.horizontal(|ui| {
            if ghost_btn(ui, "Choose .bin…").clicked() {
                if let Some(p) = api::pick_file("Firmware image (*.bin)|*.bin|All files|*.*") {
                    w.f.insert("fw_file".into(), p);
                    app.data.remove("dl");
                    app.data.remove("w:Install");
                }
            }
            let shown = w.f.get("fw_file").map(|p| {
                let name = std::path::Path::new(p).file_name().and_then(|n| n.to_str()).unwrap_or(p);
                match std::fs::metadata(p).map(|m| m.len()) {
                    Ok(sz) => format!("{name} ({:.1} MB)", sz as f64 / 1_048_576.0),
                    Err(_) => name.to_string(),
                }
            }).unwrap_or_else(|| "no file chosen".into());
            ui.label(RichText::new(shown).color(if w.f.contains_key("fw_file") { ink() } else { muted() }));
        });
        if let Some(p) = w.f.get("fw_file").cloned() {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if primary_btn(ui, "Upload & verify").clicked() && !app.pending.contains("dl") {
                    match std::fs::read(&p) {
                        Ok(data) => {
                            app.data.remove("dl");
                            app.data.remove("w:Install");
                            app.job("dl", move |c| {
                                c.upload("/tmp/firmware.bin", "firmware.bin", &data)?;
                                c.call("kullabox", "firmwareCheck", json!({}))
                            });
                        }
                        Err(e) => app.say(format!("Cannot read file: {e}"), false),
                    }
                }
                if app.pending.contains("dl") {
                    ui.spinner();
                    ui.label(RichText::new("Uploading & verifying image…").color(muted()));
                }
            });
        }
        match app.get("dl").cloned() {
            Some(Err(e)) => { ui.add_space(6.0); err(ui, &e); }
            Some(Ok(v)) => {
                ui.add_space(6.0);
                if v["valid"].as_bool().unwrap_or(false) {
                    ui.colored_label(GOOD, format!("Verified ({:.1} MB). Ready to install.", v["size"].as_f64().unwrap_or(0.0) / 1048576.0));
                    let mut k_val = *w.b.entry("keep".into()).or_insert(true);
                    ui.horizontal(|ui| {
                        if toggle(ui, &mut k_val).changed() {
                            if !k_val && !w.b.get("keep_ok").copied().unwrap_or(false) {
                                w.b.insert("keep_prompt".into(), true);
                            } else {
                                w.b.insert("keep".into(), k_val);
                            }
                        }
                        ui.label("Keep settings");
                    });
                    if w.b.get("keep_prompt").copied().unwrap_or(false) && *w.b.get("keep").unwrap_or(&true) {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Root password to erase settings:").font(mono(12.0)).color(WARN));
                            text_in(ui, w.f.entry("keep_pw".into()).or_default(), "password", true);
                            if ghost_btn(ui, "Confirm").clicked() {
                                let pw = std::mem::take(w.f.entry("keep_pw".into()).or_default());
                                let addr = app.addr.clone();
                                app.job("keep_chk", move |_| {
                                    let mut c2 = api::Client::new(&addr);
                                    c2.login("root", &pw).map(|_| json!({ "ok": true }))
                                });
                            }
                        });
                        if let Some(res) = app.data.remove("keep_chk").map(|x| x.1) {
                            match res {
                                Ok(_) => { w.b.insert("keep".into(), false); w.b.insert("keep_ok".into(), true); w.b.insert("keep_prompt".into(), false); }
                                Err(e) => err(ui, &e),
                            }
                        }
                    }
                    ui.add_space(4.0);
                    if primary_btn(ui, "Install").clicked() {
                        let keep_final = w.b.get("keep").copied().unwrap_or(true);
                        app.job("w:Install", move |c| {
                            let r = c.call("kullabox", "upgrade", json!({ "keep": keep_final }))?;
                            if r["result"].as_bool() != Some(true) {
                                return Err(format!("Install rejected: {}", s(&r["error"])));
                            }
                            Ok(r)
                        });
                        app.say("Installing: the router restarts by itself in about 3 minutes", true);
                    }
                    if let Some(Err(e)) = app.get("w:Install") { err(ui, e); }
                } else {
                    err(ui, &format!("Image check failed: {} {}", s(&v["error"]), s(&v["output"])));
                }
            }
            None => {}
        }
    });

    card(ui, "Changelog", |ui| {
        if app.pending.contains("changelog") {
            ui.horizontal(|ui| { ui.spinner(); ui.label(RichText::new("Loading releases…").color(muted())); });
            return;
        }
        match app.get("changelog").cloned() {
            None => {
                ui.horizontal(|ui| {
                    if ghost_btn(ui, "Load changelog").clicked() {
                        app.job("changelog", |c| c.call("kullabox", "changelog", json!({})));
                    }
                    ui.label(RichText::new("On-demand (loaded from GitHub when clicked).").color(muted()));
                });
            }
            Some(Err(ref e)) => {
                ui.horizontal(|ui| {
                    err(ui, e);
                    if ghost_btn(ui, "Retry").clicked() { app.data.remove("changelog"); app.job("changelog", |c| c.call("kullabox", "changelog", json!({}))); }
                });
            }
            Some(Ok(v)) => {
                if let Some(arr) = v["releases"].as_array() {
                    for rel in arr.iter().take(5) {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(s(&rel["name"])).strong().color(ink()));
                            ui.label(RichText::new(s(&rel["date"])).font(mono(11.5)).color(muted()));
                        });
                        if !s(&rel["notes"]).is_empty() { ui.label(RichText::new(s(&rel["notes"])).font(mono(12.0)).color(sub_ink())); }
                        ui.add_space(4.0);
                    }
                } else {
                    ui.label(RichText::new(s(&v["error"])).color(muted()));
                }
            }
        }
    });
}

fn led(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:led", vec!["kullabox".into()]);
    let Some(Ok(v)) = app.get("cfg:led").cloned() else { ui.spinner(); return };
    if !w.loaded { w.b.insert("on".into(), s(&v["kullabox"]["values"]["led"]["off"]) != "1"); w.loaded = true; }
    card(ui, "", |ui| {
        form_grid(ui, "led", |ui| { label(ui, "Device lights"); switch(ui, w.b.get_mut("on").unwrap()); ui.end_row(); });
        ui.label(RichText::new("Off: every light on the router stays dark, also after a reboot.").size(12.5).color(muted()));
        if primary_btn(ui, "Save & Apply").clicked() { let on = w.b["on"]; app.job("w:LED", move |c| c.call("kullabox", "ledSet", json!({ "on": on }))); }
    });
}

fn dmz(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    load_configs(app, "cfg:dmz", vec!["firewall".into()]);
    let Some(Ok(v)) = app.get("cfg:dmz").cloned() else { ui.spinner(); return };
    let vals = v["firewall"]["values"].as_object().cloned().unwrap_or_default();
    let cur: Vec<String> = sections_of(&vals, "redirect").into_iter().filter(|(_, x)| s(&x["name"]) == "KullaBox-DMZ").map(|(n, _)| n.clone()).collect();
    if !w.loaded { w.f.insert("ip".into(), cur.first().map(|n| s(&vals[n]["dest_ip"])).unwrap_or_default()); w.loaded = true; }
    card(ui, "", |ui| {
        form_grid(ui, "dmz", |ui| { label(ui, "DMZ host IP"); text_in(ui, w.f.get_mut("ip").unwrap(), "empty = off", false); ui.end_row(); });
        ui.label(RichText::new("All ports from the Internet go to this device.").size(12.5).color(muted()));
        if primary_btn(ui, "Save & Apply").clicked() {
            let ip = w.f["ip"].trim().to_string();
            if !ip.is_empty() && !ip4(&ip) { app.say("Invalid address", false); return; }
            app.job("w:DMZ", move |c| {
                for n in cur { c.call("uci", "delete", json!({ "config": "firewall", "section": n }))?; }
                if !ip.is_empty() { c.call("uci", "add", json!({ "config": "firewall", "type": "redirect", "values": { "name": "KullaBox-DMZ", "src": "wan", "dest": "lan", "dest_ip": ip, "target": "DNAT", "proto": ["tcp", "udp", "icmp"] } }))?; }
                uci_apply(c)
            });
        }
    });
}

fn reboot(app: &mut App, ui: &mut egui::Ui, w: &mut Win, reset: bool) {
    card(ui, "", |ui| {
        ui.label(if reset { "Erase all settings and return to the factory state." } else { "Restart the device now. Wi-Fi and the network are down for about a minute." });
        if reset { ui.horizontal(|ui| { toggle(ui, &mut w.sure); ui.label("I understand that all settings are erased"); }); }
        ui.add_space(6.0);
        if danger_btn(ui, if reset { "Reset" } else { "Reboot" }).clicked() {
            if reset && !w.sure { app.say("Confirm first", false); return; }
            if reset { app.job("w:Factory reset", |c| term(c, "(sleep 1; jffs2reset -y -r) >/dev/null 2>&1 &").map(Value::String)); }
            else { app.job("w:Reboot", |c| c.call("system", "reboot", json!({}))); }
        }
    });
}

// ------------------------------------------------------------------------------------------------ tools --------
fn tool(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    let key = format!("tool{}", w.id);
    if !w.loaded { w.f.insert("h".into(), if w.key == "nslookup" { "google.com" } else { "8.8.8.8" }.into()); w.loaded = true; }
    card(ui, "", |ui| {
        ui.horizontal(|ui| {
            text_in(ui, w.f.get_mut("h").unwrap(), "", false);
            if app.pending.contains(&key) { ui.spinner(); }
            else if primary_btn(ui, "Start").clicked() {
                let h = w.f["h"].trim().to_string();
                if h.is_empty() || !h.chars().all(|c| c.is_ascii_alphanumeric() || ".:-".contains(c)) { app.say("Invalid address", false); return; }
                let cmd = match w.key.as_str() { "ping" => format!("ping -c 4 -W 2 {h}"), "traceroute" => format!("traceroute -w 2 -q 1 -m 15 {h}"), _ => format!("nslookup {h}") };
                app.data.remove(&key);
                app.job(&key, move |c| term(c, &cmd).map(Value::String));
            }
        });
        if let Some(r) = app.get(&key) {
            ui.add_space(6.0);
            match r { Err(e) => err(ui, e), Ok(v) => { for l in s(v).lines() { ui.label(RichText::new(l).monospace().size(12.5)); } } }
        }
    });
}
fn text_page(app: &mut App, ui: &mut egui::Ui, key: &str, cmd: &'static str) {
    app.want(key, Duration::from_secs(5), move |c| term(c, cmd).map(Value::String));
    card(ui, "", |ui| {
        match app.get(key) {
            None => { ui.spinner(); }
            Some(Err(e)) => err(ui, e),
            Some(Ok(v)) => { for l in s(v).lines() { ui.add(egui::Label::new(RichText::new(l).monospace().size(12.5)).wrap_mode(egui::TextWrapMode::Extend)); } }
        }
    });
}

// ------------------------------------------------------------------------------------------------ terminal -----
pub fn term_result(ts: &mut TermState, r: &Result<Value, String>) {
    ts.busy = false; ts.scroll = true;
    let list = |x: &Value| x.as_array().map(|a| a.iter().map(s).collect::<Vec<_>>()).unwrap_or_default();
    match r {
        Ok(v) if v.get("help").is_some() => {
            let (bb, other) = (list(&v["help"]["busybox"]), list(&v["help"]["other"]));
            ts.names = bb.iter().chain(other.iter()).cloned().collect();
            ts.lines.push((3, format!("System commands ({}):", bb.len())));
            for ch in bb.chunks(8) { ts.lines.push((0, ch.iter().map(|x| format!("{x:<15}")).collect::<String>())); }
            ts.lines.push((3, format!("Other programs ({}):", other.len())));
            for ch in other.chunks(8) { ts.lines.push((0, ch.iter().map(|x| format!("{x:<15}")).collect::<String>())); }
            ts.lines.push((2, "Help for one command: name --help   (e.g. ip --help, uci --help)".into()));
        }
        Ok(v) => {
            let code = v["code"].as_i64().unwrap_or(0);
            for l in s(&v["output"]).trim_end_matches('\n').lines() { ts.lines.push((if code != 0 { 1 } else { 0 }, l.to_string())); }
            if let Some(c) = v["cwd"].as_str() { ts.cwd = c.to_string(); }
        }
        Err(e) => ts.lines.push((1, e.clone())),
    }
    if ts.lines.len() > 5000 { let n = ts.lines.len() - 5000; ts.lines.drain(..n); }
}

fn terminal(app: &mut App, ui: &mut egui::Ui, w: &mut Win) {
    let id = w.id;
    let t = &mut w.term;
    let mut run: Option<String> = None;
    egui::Frame::new().fill(TERM_BG).inner_margin(egui::Margin::same(10)).corner_radius(12).show(ui, |ui| {
        ui.set_min_size(ui.available_size());
        let h = ui.available_height() - 30.0;
        egui::ScrollArea::both().id_salt(("t", id)).max_height(h.max(60.0)).auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
            let text: String = t.lines.iter().map(|(_, l)| l.as_str()).collect::<Vec<_>>().join("\n");
            let kinds: Vec<u8> = t.lines.iter().map(|(k, _)| *k).collect();
            let mut layouter = |ui: &egui::Ui, s: &str, _w: f32| {
                let mut job = egui::text::LayoutJob::default();
                let n = s.split('\n').count();
                for (i, line) in s.split('\n').enumerate() {
                    let c = match kinds.get(i).copied().unwrap_or(0) { 1 => Color32::from_rgb(0xff, 0xb4, 0xa2), 2 => Color32::from_rgb(0x9a, 0x9e, 0xa6), 3 => Color32::from_rgb(0xff, 0x8a, 0x5c), 4 => Color32::from_rgb(0x7e, 0xe2, 0xa8), _ => Color32::from_rgb(0xec, 0xed, 0xef) };
                    job.append(line, 0.0, egui::TextFormat { font_id: mono(13.0), color: c, ..Default::default() });
                    if i + 1 < n { job.append("\n", 0.0, egui::TextFormat { font_id: mono(13.0), ..Default::default() }); }
                }
                ui.fonts(|f| f.layout_job(job))
            };
            let mut ro: &str = &text;
            ui.add(egui::TextEdit::multiline(&mut ro).id_salt(("tout", id)).layouter(&mut layouter).frame(false).background_color(TERM_BG).desired_width(f32::INFINITY).font(mono(13.0)));
            if t.scroll { ui.scroll_to_cursor(Some(egui::Align::BOTTOM)); t.scroll = false; }
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("[root@KullaOS {}]>", t.cwd)).monospace().color(Color32::from_rgb(0x7e, 0xe2, 0xa8)));
            let r = ui.add(egui::TextEdit::singleline(&mut t.input).font(egui::TextStyle::Monospace).text_color(Color32::WHITE)
                .background_color(TERM_BG).frame(false).desired_width(f32::INFINITY).interactive(!t.busy).hint_text(if t.busy { "running…" } else { "" }));
            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { run = Some(std::mem::take(&mut t.input)); r.request_focus(); }
            if r.has_focus() {
                if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) && t.hi > 0 { t.hi -= 1; t.input = t.hist[t.hi].clone(); }
                if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) { t.hi = (t.hi + 1).min(t.hist.len()); t.input = t.hist.get(t.hi).cloned().unwrap_or_default(); }
                if ui.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::L)) { t.lines.clear(); }
                if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Tab)) && !t.input.contains(' ') {
                    let m: Vec<&String> = t.names.iter().filter(|n| n.starts_with(t.input.as_str())).collect();
                    if m.len() == 1 { t.input = format!("{} ", m[0]); } else if m.len() > 1 { t.lines.push((0, m.iter().map(|x| format!("{x:<15}")).collect::<String>())); t.scroll = true; }
                    r.request_focus();
                }
            }
        });
    });
    if let Some(Ok(v)) = app.data.remove(&format!("termnames:{id}")).map(|x| x.1) {
        let list = |x: &Value| x.as_array().map(|a| a.iter().map(s).collect::<Vec<_>>()).unwrap_or_default();
        w.term.names = list(&v["help"]["busybox"]).into_iter().chain(list(&v["help"]["other"])).collect();
    }
    if let Some(c) = run {
        let t = &mut w.term;
        t.lines.push((4, format!("[root@KullaOS {}]> {c}", t.cwd)));
        t.scroll = true;
        let cmd = c.trim().to_string();
        if !cmd.is_empty() { t.hist.push(cmd.clone()); }
        t.hi = t.hist.len();
        if cmd == "clear" { t.lines.clear(); return; }
        if cmd.is_empty() { return; }
        t.busy = true;
        let cwd = t.cwd.clone();
        if t.names.is_empty() && cmd != "help" { app.job(&format!("termnames:{id}"), |c| c.call("kullabox", "term", json!({ "cmd": "help", "cwd": "/root" }))); }
        app.job(&format!("term:{id}"), move |c| c.call("kullabox", "term", json!({ "cmd": cmd, "cwd": cwd })));
    }
}

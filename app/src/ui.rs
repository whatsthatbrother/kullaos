//! KullaBox's look (3.1, the owner's own design): a console. Light warm-gray desk with a dot grid and a soft peach
//! glow, white cards with thin borders, monospace text (Consolas), small uppercase labels, one red-orange accent
//! (#FF3D00), black for the selected item, green dots for what is live.
use eframe::egui::{self, pos2, vec2, Color32, CornerRadius, FontFamily, FontId, RichText, Stroke};
use serde_json::Value;

pub const ORANGE: Color32 = Color32::from_rgb(0xff, 0x5a, 0x1f);
pub const ORANGE_DK: Color32 = Color32::from_rgb(0xff, 0x3d, 0x00);
pub const ORANGE_SOFT: Color32 = Color32::from_rgb(0xff, 0xe8, 0xe0);
pub const DESK: Color32 = Color32::from_rgb(0xee, 0xec, 0xea);
pub const CARD: Color32 = Color32::WHITE;
pub const LINE: Color32 = Color32::from_rgb(0xe4, 0xe5, 0xe8);
pub const INK: Color32 = Color32::from_rgb(0x17, 0x18, 0x1c);
pub const MUTED: Color32 = Color32::from_rgb(0x84, 0x88, 0x90);
pub const GOOD: Color32 = Color32::from_rgb(0x1e, 0x8e, 0x4a);
pub const BAD: Color32 = Color32::from_rgb(0xe0, 0x2f, 0x10);
pub const WARN: Color32 = Color32::from_rgb(0xb7, 0x79, 0x1f);
pub const BLUE: Color32 = Color32::from_rgb(0x2f, 0x6f, 0xe0);
pub const TERM_BG: Color32 = Color32::from_rgb(0x17, 0x18, 0x1c);
/// a translucent color (premultiplied the plain way: egui's own conversion brightens low alphas toward white)
pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_premultiplied((r as u16 * a as u16 / 255) as u8, (g as u16 * a as u16 / 255) as u8, (b as u16 * a as u16 / 255) as u8, a)
}
pub fn glass(a: u8) -> Color32 { rgba(255, 255, 255, a) }
pub const RIM: Color32 = LINE;
pub const SEL_BG: Color32 = Color32::from_rgb(0xec, 0xed, 0xef);

/// the bold face (Consolas Bold when Windows has it)
pub fn bold(size: f32) -> FontId { FontId::new(size, FontFamily::Name("bold".into())) }
pub fn mono(size: f32) -> FontId { FontId::new(size, FontFamily::Monospace) }
/// a small uppercase label, as in the design ("CONNECT TO", "SYSTEM & HEALTH")
pub fn caps(t: &str) -> RichText { RichText::new(t.to_uppercase()).font(bold(11.0)).color(MUTED).extra_letter_spacing(0.9) }
pub fn b(t: impl Into<String>) -> RichText { RichText::new(t.into()).font(bold(13.5)).color(INK) }

fn fonts(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::default();
    let dir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let reg = std::fs::read(format!("{dir}\\Fonts\\consola.ttf")).ok();
    let bol = std::fs::read(format!("{dir}\\Fonts\\consolab.ttf")).ok();
    if let Some(r) = reg {
        f.font_data.insert("consolas".into(), egui::FontData::from_owned(r).into());
        for fam in [FontFamily::Proportional, FontFamily::Monospace] { f.families.entry(fam).or_default().insert(0, "consolas".into()); }
    }
    let mut bf = vec![];
    if let Some(x) = bol { f.font_data.insert("consolas-bold".into(), egui::FontData::from_owned(x).into()); bf.push("consolas-bold".to_string()); }
    bf.extend(f.families.get(&FontFamily::Monospace).cloned().unwrap_or_default());
    f.families.insert(FontFamily::Name("bold".into()), bf);
    ctx.set_fonts(f);
}

pub fn style(ctx: &egui::Context) {
    fonts(ctx);
    let mut v = egui::Visuals::light();
    v.panel_fill = Color32::TRANSPARENT;
    v.window_fill = CARD;
    v.extreme_bg_color = Color32::WHITE;
    v.faint_bg_color = Color32::from_rgb(0xf6, 0xf6, 0xf7);
    v.override_text_color = Some(INK);
    v.selection.bg_fill = Color32::from_rgb(0xff, 0xd9, 0xcc);
    v.selection.stroke = Stroke::new(1.0, ORANGE_DK);
    v.hyperlink_color = ORANGE_DK;
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(8);
    v.window_stroke = Stroke::new(1.0, LINE);
    v.window_shadow = egui::epaint::Shadow { offset: [0, 10], blur: 30, spread: 0, color: rgba(40, 40, 50, 28) };
    v.popup_shadow = egui::epaint::Shadow { offset: [0, 6], blur: 18, spread: 0, color: rgba(40, 40, 50, 30) };
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open, &mut v.widgets.noninteractive] {
        w.corner_radius = CornerRadius::same(6);
    }
    v.widgets.inactive.weak_bg_fill = Color32::WHITE;
    v.widgets.inactive.bg_fill = Color32::WHITE;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0xd9, 0xdb, 0xdf));
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0xfa, 0xfa, 0xfb);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, ORANGE);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(0xff, 0xee, 0xe8);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    ctx.set_visuals(v);
    let mut s = (*ctx.style()).clone();
    s.spacing.item_spacing = vec2(8.0, 7.0);
    s.spacing.button_padding = vec2(12.0, 5.0);
    s.spacing.interact_size.y = 28.0;
    s.text_styles.insert(egui::TextStyle::Body, mono(13.5));
    s.text_styles.insert(egui::TextStyle::Button, mono(13.5));
    s.text_styles.insert(egui::TextStyle::Monospace, mono(13.0));
    s.text_styles.insert(egui::TextStyle::Small, mono(11.0));
    s.text_styles.insert(egui::TextStyle::Heading, bold(20.0));
    ctx.set_style(s);
}

pub fn window_frame() -> egui::Frame {
    egui::Frame::new().fill(Color32::from_rgb(0xf8, 0xf8, 0xfa)).stroke(Stroke::new(1.0, LINE)).corner_radius(CornerRadius::same(12))
        .shadow(egui::epaint::Shadow { offset: [0, 16], blur: 40, spread: 0, color: rgba(30, 30, 45, 40) })
        .inner_margin(egui::Margin::ZERO)
}
pub fn card_frame() -> egui::Frame {
    egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, LINE)).corner_radius(CornerRadius::same(10)).inner_margin(egui::Margin::same(16))
        .shadow(egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: rgba(30, 30, 40, 12) })
}
pub fn panel_frame() -> egui::Frame {
    egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, LINE)).corner_radius(CornerRadius::same(14))
        .shadow(egui::epaint::Shadow { offset: [0, 10], blur: 30, spread: 0, color: rgba(30, 30, 45, 26) })
}
/// a card with an uppercase title, as in the design
pub fn card(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            if !title.is_empty() {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(3.0, 12.0), egui::Sense::hover());
                    ui.painter().rect_filled(r, CornerRadius::same(1), ORANGE_DK);
                    ui.label(caps(title));
                });
                let y = ui.cursor().top() + 4.0;
                ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(1.0, Color32::from_rgb(0xee, 0xef, 0xf1)));
                ui.add_space(12.0);
            }
            add(ui);
        });
    });
    ui.add_space(10.0);
}
pub fn gloss(_ui: &egui::Ui, _r: egui::Rect, _rad: f32) {}

/// the desk: warm light gray, a dot grid, a soft peach glow on the left and a cool one on the right
pub fn paint_bg(ctx: &egui::Context) {
    let r = ctx.screen_rect();
    let p = ctx.layer_painter(egui::LayerId::background());
    p.rect_filled(r, CornerRadius::ZERO, DESK);
    for (cx, cy, rad, c, a) in [(0.12f32, 0.22f32, 0.42f32, [255u8, 170u8, 130u8], 70u8), (0.92, 0.85, 0.40, [255, 205, 175], 60), (0.85, 0.10, 0.35, [205, 212, 225], 70)] {
        let c0 = pos2(r.left() + r.width() * cx, r.top() + r.height() * cy);
        let rr = rad * r.width().max(r.height());
        let steps = 26;
        for j in 0..steps {
            let f = 1.0 - j as f32 / steps as f32;
            p.circle_filled(c0, rr * f, rgba(c[0], c[1], c[2], (a as f32 / steps as f32 * 1.3) as u8));
        }
    }
    let dot = rgba(120, 120, 130, 60);
    let mut y = r.top() + 8.0;
    while y < r.bottom() {
        let mut x = r.left() + 8.0;
        while x < r.right() { p.circle_filled(pos2(x, y), 0.9, dot); x += 16.0; }
        y += 16.0;
    }
}
pub fn paint_desk(_ui: &mut egui::Ui) {}

/// the KullaBox mark: a red-orange rounded square with the tower
pub fn logo(ui: &mut egui::Ui, size: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(size, size), egui::Sense::hover());
    logo_at(ui.painter(), r);
}
pub fn logo_at(p: &egui::Painter, r: egui::Rect) {
    let size = r.width();
    p.rect_filled(r, CornerRadius::same((size * 0.28) as u8), ORANGE_DK);
    let u = size / 24.0;
    let o = r.min;
    let st = Stroke::new(1.6 * u, Color32::WHITE);
    // an outlined tower with a door, as in the design
    let body = egui::Rect::from_min_max(o + vec2(8.0 * u, 9.0 * u), o + vec2(16.0 * u, 18.0 * u));
    p.rect_stroke(body, CornerRadius::same((1.0 * u) as u8), st, egui::StrokeKind::Middle);
    p.line_segment([o + vec2(7.0 * u, 9.0 * u), o + vec2(12.0 * u, 5.5 * u)], st);
    p.line_segment([o + vec2(12.0 * u, 5.5 * u), o + vec2(17.0 * u, 9.0 * u)], st);
    p.line_segment([o + vec2(11.0 * u, 18.0 * u), o + vec2(11.0 * u, 14.0 * u)], st);
    p.line_segment([o + vec2(13.0 * u, 18.0 * u), o + vec2(13.0 * u, 14.0 * u)], st);
    p.line_segment([o + vec2(11.0 * u, 14.0 * u), o + vec2(13.0 * u, 14.0 * u)], st);
}

fn button(ui: &mut egui::Ui, t: &str, fill: Color32, stroke: Color32, text: Color32, min_w: f32, h: f32) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(t.to_uppercase(), bold(12.5), text);
    let size = vec2((galley.size().x + 28.0).max(min_w), h);
    let (r, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let p = ui.painter();
    let hov = resp.hovered();
    p.rect_filled(r, CornerRadius::same(6), if hov { fill.gamma_multiply(0.92) } else { fill });
    if stroke != Color32::TRANSPARENT { p.rect_stroke(r, CornerRadius::same(6), Stroke::new(1.0, stroke), egui::StrokeKind::Inside); }
    p.galley(r.center() - galley.size() / 2.0, galley, text);
    if hov { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp
}
pub fn primary_btn(ui: &mut egui::Ui, t: &str) -> egui::Response { button(ui, t, ORANGE_DK, Color32::TRANSPARENT, Color32::WHITE, 88.0, 32.0) }
pub fn danger_btn(ui: &mut egui::Ui, t: &str) -> egui::Response { button(ui, t, ORANGE_DK, Color32::TRANSPARENT, Color32::WHITE, 70.0, 28.0) }
/// the light orange outlined button ("WI-FI CLIENTS ->")
pub fn ghost_btn(ui: &mut egui::Ui, t: &str) -> egui::Response { button(ui, t, Color32::from_rgb(0xff, 0xf1, 0xec), Color32::from_rgb(0xff, 0x8a, 0x66), ORANGE_DK, 70.0, 28.0) }
pub fn white_btn(ui: &mut egui::Ui, t: &str, h: f32) -> egui::Response { button(ui, t, Color32::WHITE, Color32::from_rgb(0xd9, 0xdb, 0xdf), INK, 70.0, h) }
pub fn button_wide(ui: &mut egui::Ui, t: &str, w: f32) -> egui::Response { button(ui, t, ORANGE_DK, Color32::TRANSPARENT, Color32::WHITE, w, 40.0) }
pub fn big_btn(ui: &mut egui::Ui, t: &str, w: f32) -> egui::Response { button(ui, t, ORANGE_DK, Color32::TRANSPARENT, Color32::WHITE, w, 36.0) }
/// a small uppercase tag ("ON", "LOCAL", "OPEN")
pub fn pill(ui: &mut egui::Ui, t: &str, c: Color32) {
    egui::Frame::new().fill(rgba(c.r(), c.g(), c.b(), 26)).stroke(Stroke::new(1.0, rgba(c.r(), c.g(), c.b(), 60)))
        .corner_radius(CornerRadius::same(4)).inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| { ui.label(RichText::new(t.to_uppercase()).font(bold(10.5)).color(c)); });
}
/// the version tag of the login window ("v3.1.0", lower case)
pub fn vtag(ui: &mut egui::Ui, t: &str) {
    egui::Frame::new().fill(rgba(255, 61, 0, 26)).corner_radius(CornerRadius::same(4)).inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| { ui.label(RichText::new(t).font(bold(11.0)).color(ORANGE_DK)); });
}
/// a gray outlined tag ("LAN · AP", "^K")
pub fn tag(ui: &mut egui::Ui, t: &str) {
    egui::Frame::new().fill(Color32::from_rgb(0xf7, 0xf7, 0xf8)).stroke(Stroke::new(1.0, Color32::from_rgb(0xd6, 0xd8, 0xdc)))
        .corner_radius(CornerRadius::same(4)).inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| { ui.label(RichText::new(t.to_uppercase()).font(bold(10.5)).color(Color32::from_rgb(0x5a, 0x5e, 0x66))); });
}
pub fn dot(ui: &mut egui::Ui, c: Color32) {
    let (r, _) = ui.allocate_exact_size(vec2(10.0, 10.0), egui::Sense::hover());
    ui.painter().circle_filled(r.center(), 3.6, c);
}

/// an on/off switch
pub fn toggle(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let size = vec2(36.0, 20.0);
    let (rect, mut r) = ui.allocate_exact_size(size, egui::Sense::click());
    if r.clicked() { *on = !*on; r.mark_changed(); }
    let t = ui.ctx().animate_bool(r.id, *on);
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(10), if *on { ORANGE_DK } else { Color32::from_rgb(0xd5, 0xd7, 0xdb) });
    let x = egui::lerp((rect.left() + 10.0)..=(rect.right() - 10.0), t);
    p.circle_filled(pos2(x, rect.center().y), 8.0, Color32::WHITE);
    r
}
/// a switch with ON / OFF next to it
pub fn switch(ui: &mut egui::Ui, on: &mut bool) {
    ui.horizontal(|ui| { toggle(ui, on); ui.label(RichText::new(if *on { "ON" } else { "OFF" }).font(bold(11.5)).color(if *on { ORANGE_DK } else { MUTED })); });
}

/// the form layout: uppercase keys on the left, controls on the right
pub fn form_grid(ui: &mut egui::Ui, id: impl std::hash::Hash, add: impl FnOnce(&mut egui::Ui)) {
    egui::Grid::new(id).num_columns(2).spacing([18.0, 10.0]).min_col_width(150.0).show(ui, add);
}
pub fn label(ui: &mut egui::Ui, t: &str) { ui.label(caps(t)); }
/// one key / value row across the card (key left, value right)
pub fn kv(ui: &mut egui::Ui, k: &str, v: RichText) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(k.to_uppercase()).font(mono(12.5)).color(Color32::from_rgb(0x3c, 0x40, 0x46)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.label(v); });
    });
}
pub fn text_in(ui: &mut egui::Ui, v: &mut String, hint: &str, pass: bool) -> egui::Response {
    egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, Color32::from_rgb(0xd9, 0xdb, 0xdf))).corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| ui.add(egui::TextEdit::singleline(v).hint_text(hint).password(pass).frame(false).font(mono(13.5)).desired_width(260.0))).inner
}
pub fn combo(ui: &mut egui::Ui, id: impl std::hash::Hash, v: &mut String, opts: &[(String, String)]) {
    let cur = opts.iter().find(|o| &o.0 == v).map(|o| o.1.clone()).unwrap_or_else(|| v.clone());
    let pid = ui.make_persistent_id(id);
    let (r, resp) = ui.allocate_exact_size(vec2(282.0, 32.0), egui::Sense::click());
    let open = ui.memory(|m| m.is_popup_open(pid));
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(6), Color32::WHITE);
    p.rect_stroke(r, CornerRadius::same(6), Stroke::new(1.0, if open || resp.hovered() { ORANGE } else { Color32::from_rgb(0xd9, 0xdb, 0xdf) }), egui::StrokeKind::Inside);
    p.text(r.left_center() + vec2(10.0, 0.0), egui::Align2::LEFT_CENTER, &cur, mono(13.0), INK);
    p.text(r.right_center() - vec2(12.0, 0.0), egui::Align2::CENTER_CENTER, "▾", mono(12.0), MUTED);
    if resp.clicked() { ui.memory_mut(|m| m.toggle_popup(pid)); }
    egui::popup::popup_below_widget(ui, pid, &resp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
        ui.set_min_width(270.0);
        for (k, l) in opts {
            let sel = k == v;
            if ui.add(egui::Button::new(RichText::new(l).font(if sel { bold(13.0) } else { mono(13.0) }).color(if sel { ORANGE_DK } else { INK })).frame(false).min_size(vec2(266.0, 26.0))).clicked() { *v = k.clone(); }
        }
    });
}

/// a table: uppercase header, rows; returns the clicked row key
pub fn table(ui: &mut egui::Ui, id: &str, head: &[&str], rows: &[(String, Vec<RichText>)], sel: &Option<String>) -> Option<String> {
    let mut clicked = None;
    egui::ScrollArea::horizontal().id_salt(id).show(ui, |ui| {
        egui::Grid::new(id).striped(true).num_columns(head.len()).min_col_width(50.0).spacing([20.0, 8.0]).show(ui, |ui| {
            for h in head { ui.label(caps(h)); }
            ui.end_row();
            for (k, cells) in rows {
                for c in cells {
                    let mut t = c.clone();
                    if sel.as_deref() == Some(k.as_str()) { t = t.background_color(ORANGE_SOFT); }
                    if ui.add(egui::Label::new(t).sense(egui::Sense::click())).clicked() { clicked = Some(k.clone()); }
                }
                ui.end_row();
            }
        });
    });
    clicked
}

pub fn s(v: &Value) -> String {
    match v { Value::String(x) => x.clone(), Value::Null => String::new(), Value::Array(a) => a.iter().map(s).collect::<Vec<_>>().join(" "), x => x.to_string() }
}
pub fn bytes(b: f64) -> String {
    if b >= 1073741824.0 { format!("{:.2} GB", b / 1073741824.0) } else if b >= 1048576.0 { format!("{:.1} MB", b / 1048576.0) } else { format!("{:.0} KB", b / 1024.0) }
}
pub fn dur(sec: u64) -> String {
    if sec >= 86400 { format!("{}d {}h {}m", sec / 86400, sec % 86400 / 3600, sec % 3600 / 60) } else if sec >= 3600 { format!("{}h {}m", sec / 3600, sec % 3600 / 60) } else { format!("{}m {}s", sec / 60, sec % 60) }
}
pub fn err(ui: &mut egui::Ui, e: &str) { ui.colored_label(BAD, e); }

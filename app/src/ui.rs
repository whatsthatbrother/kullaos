//! KullaBox's look: "liquid glass" over a soft light. Behind everything a slowly drifting light of orange, rose, lilac
//! and gold; on it translucent white glass (panels, windows, cards) with a bright rim and a gloss on top, so the
//! light shows through. Orange stays the accent.
use eframe::egui::{self, pos2, vec2, Color32, CornerRadius, RichText, Stroke};
use serde_json::Value;

pub const ORANGE: Color32 = Color32::from_rgb(0xff, 0x8a, 0x3d);
pub const ORANGE_DK: Color32 = Color32::from_rgb(0xf0, 0x6a, 0x1e);
pub const ORANGE_SOFT: Color32 = Color32::from_rgb(0xff, 0xe9, 0xd8);
pub const DESK: Color32 = Color32::from_rgb(0xfb, 0xee, 0xe6);
pub const CARD: Color32 = Color32::from_rgba_premultiplied(186, 184, 182, 186);
pub const LINE: Color32 = Color32::from_rgb(0xf0, 0xdc, 0xcf);
pub const INK: Color32 = Color32::from_rgb(0x24, 0x1a, 0x14);
pub const MUTED: Color32 = Color32::from_rgb(0x84, 0x70, 0x63);
pub const GOOD: Color32 = Color32::from_rgb(0x1f, 0x9d, 0x55);
pub const BAD: Color32 = Color32::from_rgb(0xd2, 0x3b, 0x2a);
pub const WARN: Color32 = Color32::from_rgb(0xb7, 0x79, 0x1f);
pub const BLUE: Color32 = Color32::from_rgb(0x2f, 0x7b, 0xf5);
pub const TERM_BG: Color32 = Color32::from_rgb(0x1d, 0x17, 0x12);
/// a translucent color (premultiplied the plain way: egui's own conversion brightens low alphas toward white)
pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_premultiplied((r as u16 * a as u16 / 255) as u8, (g as u16 * a as u16 / 255) as u8, (b as u16 * a as u16 / 255) as u8, a)
}
/// glass: translucent white (unmultiplied alpha) and its rim
pub fn glass(a: u8) -> Color32 { rgba(255, 255, 255, a) }
pub const RIM: Color32 = Color32::from_rgba_premultiplied(235, 235, 235, 235);

pub fn style(ctx: &egui::Context) {
    let mut v = egui::Visuals::light();
    v.panel_fill = Color32::TRANSPARENT;
    v.window_fill = glass(212);
    v.extreme_bg_color = glass(235);
    v.faint_bg_color = rgba(255, 236, 222, 90);
    v.override_text_color = Some(INK);
    v.selection.bg_fill = rgba(255, 170, 110, 90);
    v.selection.stroke = Stroke::new(1.0, ORANGE_DK);
    v.hyperlink_color = ORANGE_DK;
    v.window_corner_radius = CornerRadius::same(22);
    v.menu_corner_radius = CornerRadius::same(14);
    v.window_stroke = Stroke::new(1.2, RIM);
    v.window_shadow = egui::epaint::Shadow { offset: [0, 18], blur: 48, spread: 0, color: rgba(150, 70, 40, 46) };
    v.popup_shadow = egui::epaint::Shadow { offset: [0, 10], blur: 28, spread: 0, color: rgba(150, 70, 40, 40) };
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open, &mut v.widgets.noninteractive] {
        w.corner_radius = CornerRadius::same(12);
    }
    v.widgets.inactive.weak_bg_fill = glass(105);
    v.widgets.inactive.bg_fill = glass(220);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, rgba(232, 196, 170, 200));
    v.widgets.hovered.weak_bg_fill = rgba(255, 225, 200, 200);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, ORANGE);
    v.widgets.active.weak_bg_fill = rgba(255, 205, 170, 220);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, rgba(240, 215, 198, 160));
    ctx.set_visuals(v);
    let mut s = (*ctx.style()).clone();
    s.spacing.item_spacing = vec2(8.0, 7.0);
    s.spacing.button_padding = vec2(12.0, 5.0);
    s.spacing.interact_size.y = 28.0;
    s.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(14.5));
    s.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(14.5));
    s.text_styles.insert(egui::TextStyle::Heading, egui::FontId::proportional(22.0));
    ctx.set_style(s);
}

pub fn window_frame() -> egui::Frame {
    egui::Frame::new().fill(glass(212)).stroke(Stroke::new(1.2, RIM)).corner_radius(CornerRadius::same(22))
        .shadow(egui::epaint::Shadow { offset: [0, 18], blur: 48, spread: 0, color: rgba(150, 70, 40, 50) })
        .inner_margin(egui::Margin::same(16))
}
pub fn card_frame() -> egui::Frame {
    egui::Frame::new().fill(glass(125)).stroke(Stroke::new(1.0, glass(235))).corner_radius(CornerRadius::same(18))
        .inner_margin(egui::Margin::same(16))
        .shadow(egui::epaint::Shadow { offset: [0, 8], blur: 22, spread: 0, color: rgba(170, 80, 40, 22) })
}
/// a floating glass panel (menu, top bar)
pub fn panel_frame() -> egui::Frame {
    egui::Frame::new().fill(glass(140)).stroke(Stroke::new(1.2, RIM)).corner_radius(CornerRadius::same(24))
        .shadow(egui::epaint::Shadow { offset: [0, 14], blur: 40, spread: 0, color: rgba(150, 70, 40, 40) })
}
/// a card with a title
pub fn card(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    let r = card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            if !title.is_empty() { ui.label(RichText::new(title).strong().size(16.0)); ui.add_space(4.0); }
            add(ui);
        });
    });
    gloss(ui, r.response.rect, 18.0);
    ui.add_space(10.0);
}
/// the light reflection on the top of a glass shape (drawn over it, very faint)
pub fn gloss(ui: &egui::Ui, r: egui::Rect, rad: f32) {
    let h = (r.height() * 0.45).min(60.0);
    let top = egui::Rect::from_min_size(r.min, vec2(r.width(), h));
    let mut m = egui::Mesh::default();
    let (a, b) = (rgba(255, 255, 255, 34), rgba(255, 255, 255, 0));
    let inset = rad * 0.6;
    let t = egui::Rect::from_min_max(top.min + vec2(inset, 1.5), pos2(top.max.x - inset, top.max.y));
    m.colored_vertex(t.left_top(), a); m.colored_vertex(t.right_top(), a); m.colored_vertex(t.right_bottom(), b); m.colored_vertex(t.left_bottom(), b);
    m.add_triangle(0, 1, 2); m.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(m));
}

/// the living light behind the glass: soft blobs of orange, rose, lilac and gold that drift slowly (whole window)
pub fn paint_bg(ctx: &egui::Context) {
    let r = ctx.screen_rect();
    let p = ctx.layer_painter(egui::LayerId::background());
    p.rect_filled(r, CornerRadius::ZERO, Color32::from_rgb(0xfb, 0xf1, 0xea));
    let t = ctx.input(|i| i.time) as f32 * 0.05;
    let blobs: [(f32, f32, f32, [u8; 3], u8); 5] = [
        (0.16, 0.18, 0.42, [255, 140, 70], 120), (0.84, 0.22, 0.38, [255, 110, 160], 85), (0.72, 0.86, 0.46, [175, 140, 255], 85),
        (0.24, 0.88, 0.36, [255, 200, 80], 90), (0.50, 0.52, 0.30, [255, 165, 110], 40),
    ];
    for (i, (x, y, rad, c, a)) in blobs.iter().enumerate() {
        let k = i as f32 * 1.7;
        let cx = r.left() + r.width() * (x + 0.04 * (t + k).sin());
        let cy = r.top() + r.height() * (y + 0.04 * (t * 0.8 + k).cos());
        let rad = rad * r.width().max(r.height());
        let steps = 30;
        for j in 0..steps {
            let f = 1.0 - j as f32 / steps as f32;
            p.circle_filled(pos2(cx, cy), rad * f, rgba(c[0], c[1], c[2], ((*a as f32) / steps as f32 * 1.9) as u8));
        }
    }
    ctx.request_repaint_after(std::time::Duration::from_millis(80));
}
pub fn paint_desk(_ui: &mut egui::Ui) {}

/// the KullaBox mark: an orange glass square with the tower
pub fn logo(ui: &mut egui::Ui, size: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(size, size), egui::Sense::hover());
    let p = ui.painter();
    let rad = (size * 0.3) as u8;
    p.rect_filled(r, CornerRadius::same(rad), ORANGE_DK);
    p.rect_filled(egui::Rect::from_min_max(r.min, pos2(r.max.x, r.center().y)), CornerRadius { nw: rad, ne: rad, sw: 0, se: 0 }, rgba(255, 190, 120, 120));
    let u = size / 24.0;
    let o = r.min;
    let w = Color32::WHITE;
    p.rect_filled(egui::Rect::from_min_size(o + vec2(7.0 * u, 6.0 * u), vec2(10.0 * u, 3.0 * u)), CornerRadius::ZERO, w);
    p.rect_filled(egui::Rect::from_min_size(o + vec2(8.5 * u, 9.0 * u), vec2(7.0 * u, 10.0 * u)), CornerRadius::ZERO, w);
    p.rect_filled(egui::Rect::from_min_size(o + vec2(10.8 * u, 13.5 * u), vec2(2.4 * u, 5.5 * u)), CornerRadius::ZERO, ORANGE_DK);
}

/// a glossy pill button: color body, lighter top half, white text
fn glossy(ui: &mut egui::Ui, t: &str, base: Color32, top: Color32, text: Color32, min_w: f32) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(t.to_string(), egui::FontId::proportional(14.5), text);
    let size = vec2((galley.size().x + 30.0).max(min_w), 32.0);
    let (r, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let p = ui.painter();
    let hover = resp.hovered();
    let rad = 16u8;
    p.rect_filled(r.translate(vec2(0.0, 3.0)), CornerRadius::same(rad), rgba(base.r(), base.g(), base.b(), 40));
    p.rect_filled(r, CornerRadius::same(rad), if hover { top } else { base });
    p.rect_filled(egui::Rect::from_min_max(r.min + vec2(2.0, 1.5), pos2(r.max.x - 2.0, r.center().y)), CornerRadius { nw: rad, ne: rad, sw: 4, se: 4 }, rgba(255, 255, 255, 22));
    p.rect_stroke(r, CornerRadius::same(rad), Stroke::new(1.0, rgba(255, 255, 255, 90)), egui::StrokeKind::Inside);
    p.galley(r.center() - galley.size() / 2.0, galley, text);
    if hover { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp
}
pub fn primary_btn(ui: &mut egui::Ui, t: &str) -> egui::Response { glossy(ui, t, ORANGE_DK, ORANGE, Color32::WHITE, 96.0) }
pub fn danger_btn(ui: &mut egui::Ui, t: &str) -> egui::Response { glossy(ui, t, Color32::from_rgb(0xe8, 0x4a, 0x2c), Color32::from_rgb(0xf5, 0x66, 0x44), Color32::WHITE, 80.0) }
pub fn ghost_btn(ui: &mut egui::Ui, t: &str) -> egui::Response { glossy(ui, t, glass(200), glass(245), ORANGE_DK, 80.0) }
pub fn pill(ui: &mut egui::Ui, t: &str, c: Color32) {
    egui::Frame::new().fill(rgba(c.r(), c.g(), c.b(), 34)).stroke(Stroke::new(1.0, rgba(c.r(), c.g(), c.b(), 60)))
        .corner_radius(CornerRadius::same(11)).inner_margin(egui::Margin::symmetric(10, 3))
        .show(ui, |ui| { ui.label(RichText::new(t).color(c).size(12.5).strong()); });
}

/// an on/off switch (iOS style)
pub fn toggle(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let size = vec2(46.0, 26.0);
    let (rect, mut r) = ui.allocate_exact_size(size, egui::Sense::click());
    if r.clicked() { *on = !*on; r.mark_changed(); }
    let t = ui.ctx().animate_bool(r.id, *on);
    let p = ui.painter();
    let bg = if *on { ORANGE_DK } else { rgba(150, 130, 120, 70) };
    p.rect_filled(rect, CornerRadius::same(13), bg);
    let x = egui::lerp((rect.left() + 13.0)..=(rect.right() - 13.0), t);
    p.circle_filled(pos2(x, rect.center().y + 1.0), 11.0, rgba(0, 0, 0, 30));
    p.circle_filled(pos2(x, rect.center().y), 11.0, Color32::WHITE);
    r
}
/// a switch with "On"/"Off" next to it
pub fn switch(ui: &mut egui::Ui, on: &mut bool) {
    ui.horizontal(|ui| { toggle(ui, on); ui.label(RichText::new(if *on { "On" } else { "Off" }).color(MUTED)); });
}

/// the form layout of the web: labels on the left (right-aligned, muted), controls on the right
pub fn form_grid(ui: &mut egui::Ui, id: impl std::hash::Hash, add: impl FnOnce(&mut egui::Ui)) {
    egui::Grid::new(id).num_columns(2).spacing([18.0, 10.0]).min_col_width(170.0).show(ui, add);
}
pub fn label(ui: &mut egui::Ui, t: &str) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.label(RichText::new(t).color(MUTED)); });
}
pub fn text_in(ui: &mut egui::Ui, v: &mut String, hint: &str, pass: bool) -> egui::Response {
    egui::Frame::new().fill(glass(225)).stroke(Stroke::new(1.0, rgba(230, 190, 165, 200))).corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| ui.add(egui::TextEdit::singleline(v).hint_text(hint).password(pass).frame(false).desired_width(280.0))).inner
}
pub fn combo(ui: &mut egui::Ui, id: impl std::hash::Hash, v: &mut String, opts: &[(String, String)]) {
    let cur = opts.iter().find(|o| &o.0 == v).map(|o| o.1.clone()).unwrap_or_else(|| v.clone());
    egui::ComboBox::from_id_salt(id).selected_text(cur).width(300.0).show_ui(ui, |ui| {
        for (k, l) in opts { ui.selectable_value(v, k.clone(), l); }
    });
}

/// a table like the web's: header + rows; returns the clicked row key
pub fn table(ui: &mut egui::Ui, id: &str, head: &[&str], rows: &[(String, Vec<RichText>)], sel: &Option<String>) -> Option<String> {
    let mut clicked = None;
    egui::ScrollArea::horizontal().id_salt(id).show(ui, |ui| {
        egui::Grid::new(id).striped(true).num_columns(head.len()).min_col_width(50.0).spacing([20.0, 8.0]).show(ui, |ui| {
            for h in head { ui.label(RichText::new(h.to_uppercase()).size(11.5).strong().color(MUTED)); }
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

//! The look of the web page in egui: light orange "glass", white-cream cards, orange gradient buttons, switches.
use eframe::egui::{self, pos2, vec2, Color32, CornerRadius, RichText, Stroke};
use serde_json::Value;

pub const ORANGE: Color32 = Color32::from_rgb(0xff, 0x8a, 0x3d);
pub const ORANGE_DK: Color32 = Color32::from_rgb(0xf0, 0x6a, 0x1e);
pub const ORANGE_SOFT: Color32 = Color32::from_rgb(0xff, 0xe9, 0xd8);
pub const DESK: Color32 = Color32::from_rgb(0xfd, 0xf1, 0xe6);
pub const CARD: Color32 = Color32::from_rgb(0xff, 0xf9, 0xf3);
pub const LINE: Color32 = Color32::from_rgb(0xf4, 0xdf, 0xcd);
pub const INK: Color32 = Color32::from_rgb(0x2a, 0x1d, 0x14);
pub const MUTED: Color32 = Color32::from_rgb(0x8a, 0x76, 0x67);
pub const GOOD: Color32 = Color32::from_rgb(0x1f, 0x9d, 0x55);
pub const BAD: Color32 = Color32::from_rgb(0xd2, 0x3b, 0x2a);
pub const WARN: Color32 = Color32::from_rgb(0xb7, 0x79, 0x1f);
pub const BLUE: Color32 = Color32::from_rgb(0x2f, 0x7b, 0xf5);
pub const TERM_BG: Color32 = Color32::from_rgb(0x1d, 0x17, 0x12);

pub fn style(ctx: &egui::Context) {
    let mut v = egui::Visuals::light();
    v.panel_fill = DESK;
    v.window_fill = CARD;
    v.extreme_bg_color = Color32::WHITE;
    v.faint_bg_color = Color32::from_rgb(0xfd, 0xf0, 0xe4);
    v.override_text_color = Some(INK);
    v.selection.bg_fill = ORANGE_SOFT;
    v.selection.stroke = Stroke::new(1.0, ORANGE_DK);
    v.hyperlink_color = ORANGE_DK;
    v.window_corner_radius = CornerRadius::same(18);
    v.menu_corner_radius = CornerRadius::same(12);
    v.window_stroke = Stroke::new(1.0, Color32::from_rgb(0xf1, 0xd3, 0xbb));
    v.window_shadow = egui::epaint::Shadow { offset: [0, 10], blur: 30, spread: 0, color: Color32::from_rgba_unmultiplied(200, 110, 40, 40) };
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open, &mut v.widgets.noninteractive] {
        w.corner_radius = CornerRadius::same(10);
    }
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(0xfb, 0xee, 0xe2);
    v.widgets.inactive.bg_fill = Color32::WHITE;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0xe8, 0xc9, 0xb0));
    v.widgets.hovered.weak_bg_fill = ORANGE_SOFT;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, ORANGE);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(0xff, 0xd8, 0xbb);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    ctx.set_visuals(v);
    let mut s = (*ctx.style()).clone();
    s.spacing.item_spacing = vec2(8.0, 7.0);
    s.spacing.button_padding = vec2(12.0, 5.0);
    s.spacing.interact_size.y = 26.0;
    s.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(14.0));
    s.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(14.0));
    ctx.set_style(s);
}

pub fn window_frame() -> egui::Frame {
    egui::Frame::window(&egui::Style::default()).fill(CARD).stroke(Stroke::new(1.0, Color32::from_rgb(0xf1, 0xd3, 0xbb))).corner_radius(CornerRadius::same(18))
        .shadow(egui::epaint::Shadow { offset: [0, 12], blur: 34, spread: 0, color: Color32::from_rgba_unmultiplied(205, 110, 40, 45) })
        .inner_margin(egui::Margin::same(14))
}
pub fn card_frame() -> egui::Frame {
    egui::Frame::new().fill(Color32::from_rgba_unmultiplied(255, 255, 255, 200)).stroke(Stroke::new(1.0, LINE)).corner_radius(CornerRadius::same(16))
        .inner_margin(egui::Margin::same(14))
        .shadow(egui::epaint::Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_rgba_unmultiplied(220, 130, 60, 25) })
}
/// a card with a title, as on the web
pub fn card(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            if !title.is_empty() { ui.label(RichText::new(title).strong().size(15.0)); ui.add_space(4.0); }
            add(ui);
        });
    });
    ui.add_space(8.0);
}

/// the soft orange light behind everything (like the web page's background)
pub fn paint_desk(ui: &mut egui::Ui) {
    let r = ui.max_rect();
    let p = ui.painter();
    for (c, rad, a) in [(r.left_top() + vec2(r.width() * 0.15, r.height() * 0.1), 420.0, 26u8), (r.right_bottom() - vec2(r.width() * 0.1, r.height() * 0.15), 460.0, 22u8)] {
        for i in 0..10 {
            let k = 1.0 - i as f32 / 10.0;
            p.circle_filled(c, rad * k, Color32::from_rgba_unmultiplied(255, 160, 90, (a as f32 * (1.0 - k) / 3.0) as u8));
        }
    }
}

/// the KullaBox mark: an orange rounded square with the tower
pub fn logo(ui: &mut egui::Ui, size: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(size, size), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same((size * 0.28) as u8), ORANGE);
    let u = size / 24.0;
    let o = r.min;
    let w = Color32::WHITE;
    p.rect_filled(egui::Rect::from_min_size(o + vec2(7.0 * u, 6.0 * u), vec2(10.0 * u, 3.0 * u)), CornerRadius::ZERO, w);
    p.rect_filled(egui::Rect::from_min_size(o + vec2(8.5 * u, 9.0 * u), vec2(7.0 * u, 10.0 * u)), CornerRadius::ZERO, w);
    p.rect_filled(egui::Rect::from_min_size(o + vec2(10.8 * u, 13.5 * u), vec2(2.4 * u, 5.5 * u)), CornerRadius::ZERO, ORANGE);
}

pub fn primary_btn(ui: &mut egui::Ui, t: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(t).color(Color32::WHITE).strong()).fill(ORANGE_DK).stroke(Stroke::NONE).corner_radius(CornerRadius::same(14)).min_size(vec2(90.0, 30.0)))
}
pub fn ghost_btn(ui: &mut egui::Ui, t: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(t).color(ORANGE_DK)).fill(Color32::WHITE).stroke(Stroke::new(1.0, Color32::from_rgb(0xf5, 0xc4, 0xa0))).corner_radius(CornerRadius::same(14)))
}
pub fn danger_btn(ui: &mut egui::Ui, t: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(t).color(Color32::WHITE).strong()).fill(Color32::from_rgb(0xf0, 0x5a, 0x2e)).stroke(Stroke::NONE).corner_radius(CornerRadius::same(14)))
}
pub fn pill(ui: &mut egui::Ui, t: &str, c: Color32) {
    egui::Frame::new().fill(c.gamma_multiply(0.14)).corner_radius(CornerRadius::same(10)).inner_margin(egui::Margin::symmetric(9, 3))
        .show(ui, |ui| { ui.label(RichText::new(t).color(c).size(12.5).strong()); });
}

/// an on/off switch, as on the web
pub fn toggle(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let size = vec2(42.0, 24.0);
    let (rect, mut r) = ui.allocate_exact_size(size, egui::Sense::click());
    if r.clicked() { *on = !*on; r.mark_changed(); }
    let t = ui.ctx().animate_bool(r.id, *on);
    let p = ui.painter();
    let bg = if *on { ORANGE_DK } else { Color32::from_rgb(0xe6, 0xdd, 0xd5) };
    p.rect_filled(rect, CornerRadius::same(12), bg);
    let x = egui::lerp((rect.left() + 12.0)..=(rect.right() - 12.0), t);
    p.circle_filled(pos2(x, rect.center().y), 9.0, Color32::WHITE);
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
    egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, Color32::from_rgb(0xec, 0xcf, 0xb8))).corner_radius(CornerRadius::same(10))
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

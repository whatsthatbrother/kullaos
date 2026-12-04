//! KullaBox's console look (Light & Dark themes): Consolas monospace, uppercase labels, #FF3D00 accent,
//! crisp 1px bordered cards, dot-grid desk, progress bars, and live traffic sparklines.
use eframe::egui::{self, pos2, vec2, Color32, CornerRadius, FontFamily, FontId, Rect, RichText, Stroke};
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering};

pub const ORANGE: Color32 = Color32::from_rgb(0xff, 0x5a, 0x1f);
pub const ORANGE_DK: Color32 = Color32::from_rgb(0xff, 0x3d, 0x00);
pub const GOOD: Color32 = Color32::from_rgb(0x22, 0xa0, 0x55);
pub const BAD: Color32 = Color32::from_rgb(0xe8, 0x38, 0x20);
pub const WARN: Color32 = Color32::from_rgb(0xd4, 0x89, 0x1c);
pub const BLUE: Color32 = Color32::from_rgb(0x3b, 0x82, 0xf6);
pub const TERM_BG: Color32 = Color32::from_rgb(0x13, 0x15, 0x1a);

static DARK: AtomicBool = AtomicBool::new(false);

pub fn is_dark() -> bool { DARK.load(Ordering::Relaxed) }

pub fn load_theme() -> bool {
    let dark = std::fs::read_to_string(crate::api::data_dir().join("theme.txt"))
        .map(|s| s.trim() == "dark")
        .unwrap_or(false);
    DARK.store(dark, Ordering::Relaxed);
    dark
}

pub fn set_dark(ctx: &egui::Context, dark: bool) {
    DARK.store(dark, Ordering::Relaxed);
    let _ = std::fs::write(crate::api::data_dir().join("theme.txt"), if dark { "dark" } else { "light" });
    apply_visuals(ctx);
}

// Theme-aware palette
pub fn desk() -> Color32 { if is_dark() { Color32::from_rgb(0x0e, 0x10, 0x14) } else { Color32::from_rgb(0xee, 0xec, 0xea) } }
pub fn win_bg() -> Color32 { if is_dark() { Color32::from_rgb(0x12, 0x15, 0x1b) } else { Color32::from_rgb(0xf8, 0xf8, 0xfa) } }
pub fn card_bg() -> Color32 { if is_dark() { Color32::from_rgb(0x16, 0x19, 0x20) } else { Color32::WHITE } }
pub fn surface() -> Color32 { if is_dark() { Color32::from_rgb(0x1b, 0x1f, 0x28) } else { Color32::from_rgb(0xfb, 0xfb, 0xfc) } }
pub fn sub_bg() -> Color32 { if is_dark() { Color32::from_rgb(0x1f, 0x24, 0x30) } else { Color32::from_rgb(0xf1, 0xf2, 0xf4) } }
pub fn line() -> Color32 { if is_dark() { Color32::from_rgb(0x27, 0x2c, 0x38) } else { Color32::from_rgb(0xe4, 0xe5, 0xe8) } }
pub fn line_soft() -> Color32 { if is_dark() { Color32::from_rgb(0x20, 0x25, 0x30) } else { Color32::from_rgb(0xee, 0xef, 0xf1) } }
pub fn input_border() -> Color32 { if is_dark() { Color32::from_rgb(0x32, 0x38, 0x48) } else { Color32::from_rgb(0xd9, 0xdb, 0xdf) } }
pub fn ink() -> Color32 { if is_dark() { Color32::from_rgb(0xec, 0xee, 0xf2) } else { Color32::from_rgb(0x17, 0x18, 0x1c) } }
pub fn sub_ink() -> Color32 { if is_dark() { Color32::from_rgb(0xb6, 0xbc, 0xc8) } else { Color32::from_rgb(0x3c, 0x40, 0x46) } }
pub fn muted() -> Color32 { if is_dark() { Color32::from_rgb(0x7e, 0x86, 0x96) } else { Color32::from_rgb(0x84, 0x88, 0x90) } }
pub fn dim_ink() -> Color32 { if is_dark() { Color32::from_rgb(0x55, 0x5c, 0x6c) } else { Color32::from_rgb(0xa8, 0xab, 0xb1) } }
pub fn sel_bg() -> Color32 { if is_dark() { Color32::from_rgb(0x22, 0x27, 0x34) } else { Color32::from_rgb(0xec, 0xed, 0xef) } }
pub fn orange_soft() -> Color32 { if is_dark() { rgba(255, 61, 0, 46) } else { Color32::from_rgb(0xff, 0xe8, 0xe0) } }
pub fn ghost_bg() -> Color32 { if is_dark() { rgba(255, 61, 0, 32) } else { Color32::from_rgb(0xff, 0xf1, 0xec) } }
pub fn ghost_stroke() -> Color32 { if is_dark() { rgba(255, 90, 31, 145) } else { Color32::from_rgb(0xff, 0x8a, 0x66) } }
pub fn hover_tint() -> Color32 { if is_dark() { Color32::from_rgb(0x23, 0x1c, 0x1d) } else { Color32::from_rgb(0xff, 0xf5, 0xf1) } }
pub fn good_tint() -> Color32 { if is_dark() { Color32::from_rgb(0x14, 0x26, 0x1d) } else { Color32::from_rgb(0xe9, 0xf5, 0xec) } }
pub fn tree_line() -> Color32 { if is_dark() { rgba(255, 90, 31, 90) } else { Color32::from_rgb(0xff, 0xc4, 0xb0) } }

/// a translucent color (premultiplied the plain way: egui's own conversion brightens low alphas toward white)
pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_premultiplied((r as u16 * a as u16 / 255) as u8, (g as u16 * a as u16 / 255) as u8, (b as u16 * a as u16 / 255) as u8, a)
}

/// the bold face (Consolas Bold when Windows has it)
pub fn bold(size: f32) -> FontId { FontId::new(size, FontFamily::Name("bold".into())) }
pub fn mono(size: f32) -> FontId { FontId::new(size, FontFamily::Monospace) }
/// a small uppercase label, as in the design ("CONNECT TO", "SYSTEM & HEALTH")
pub fn caps(t: &str) -> RichText { RichText::new(t.to_uppercase()).font(bold(11.0)).color(muted()).extra_letter_spacing(0.9) }
pub fn b(t: impl Into<String>) -> RichText { RichText::new(t.into()).font(bold(13.5)).color(ink()) }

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

pub fn apply_visuals(ctx: &egui::Context) {
    let dark = is_dark();
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = Color32::TRANSPARENT;
    v.window_fill = card_bg();
    v.extreme_bg_color = card_bg();
    v.faint_bg_color = surface();
    v.override_text_color = Some(ink());
    v.selection.bg_fill = if dark { rgba(255, 61, 0, 72) } else { Color32::from_rgb(0xff, 0xd9, 0xcc) };
    v.selection.stroke = Stroke::new(1.0_f32, ORANGE_DK);
    v.hyperlink_color = ORANGE_DK;
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(8);
    v.window_stroke = Stroke::new(1.0_f32, line());
    let sh_col = if dark { rgba(0, 0, 0, 120) } else { rgba(40, 40, 50, 28) };
    v.window_shadow = egui::epaint::Shadow { offset: [0, 10], blur: 30, spread: 0, color: sh_col };
    v.popup_shadow = egui::epaint::Shadow { offset: [0, 6], blur: 18, spread: 0, color: sh_col };
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open, &mut v.widgets.noninteractive] {
        w.corner_radius = CornerRadius::same(6);
    }
    v.widgets.inactive.weak_bg_fill = card_bg();
    v.widgets.inactive.bg_fill = card_bg();
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, input_border());
    v.widgets.hovered.weak_bg_fill = surface();
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ORANGE);
    v.widgets.active.weak_bg_fill = hover_tint();
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, line());
    ctx.set_visuals(v);
}

pub fn style(ctx: &egui::Context) {
    fonts(ctx);
    load_theme();
    apply_visuals(ctx);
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
    let sh = if is_dark() { rgba(0, 0, 0, 150) } else { rgba(30, 30, 45, 40) };
    egui::Frame::new().fill(win_bg()).stroke(Stroke::new(1.0_f32, line())).corner_radius(CornerRadius::same(12))
        .shadow(egui::epaint::Shadow { offset: [0, 16], blur: 40, spread: 0, color: sh })
        .inner_margin(egui::Margin::ZERO)
}
pub fn card_frame() -> egui::Frame {
    let sh = if is_dark() { rgba(0, 0, 0, 70) } else { rgba(30, 30, 40, 12) };
    egui::Frame::new().fill(card_bg()).stroke(Stroke::new(1.0_f32, line())).corner_radius(CornerRadius::same(10)).inner_margin(egui::Margin::same(16))
        .shadow(egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: sh })
}
pub fn panel_frame() -> egui::Frame {
    let sh = if is_dark() { rgba(0, 0, 0, 110) } else { rgba(30, 30, 45, 26) };
    egui::Frame::new().fill(card_bg()).stroke(Stroke::new(1.0_f32, line())).corner_radius(CornerRadius::same(14))
        .shadow(egui::epaint::Shadow { offset: [0, 10], blur: 30, spread: 0, color: sh })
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
                ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(1.0_f32, line_soft()));
                ui.add_space(12.0);
            }
            add(ui);
        });
    });
    ui.add_space(10.0);
}

/// the desk: warm light gray (or deep charcoal in dark mode), a dot grid, and soft accent glows
pub fn paint_bg(ctx: &egui::Context) {
    let r = ctx.screen_rect();
    let p = ctx.layer_painter(egui::LayerId::background());
    p.rect_filled(r, CornerRadius::ZERO, desk());
    let glows = if is_dark() {
        [(0.12f32, 0.22f32, 0.42f32, [255u8, 70u8, 25u8], 26u8), (0.90, 0.84, 0.38, [255, 95, 45], 20), (0.85, 0.10, 0.35, [55, 110, 210], 22)]
    } else {
        [(0.12f32, 0.22f32, 0.42f32, [255u8, 170u8, 130u8], 70u8), (0.92, 0.85, 0.40, [255, 205, 175], 60), (0.85, 0.10, 0.35, [205, 212, 225], 70)]
    };
    for (cx, cy, rad, c, a) in glows {
        let c0 = pos2(r.left() + r.width() * cx, r.top() + r.height() * cy);
        let rr = rad * r.width().max(r.height());
        let steps = 22;
        for j in 0..steps {
            let f = 1.0 - j as f32 / steps as f32;
            p.circle_filled(c0, rr * f, rgba(c[0], c[1], c[2], (a as f32 / steps as f32 * 1.3) as u8));
        }
    }
    let dot = if is_dark() { rgba(170, 180, 200, 28) } else { rgba(120, 120, 130, 60) };
    let mut y = r.top() + 8.0;
    while y < r.bottom() {
        let mut x = r.left() + 8.0;
        while x < r.right() { p.circle_filled(pos2(x, y), 0.9, dot); x += 16.0; }
        y += 16.0;
    }
}

/// the KullaBox mark: a red-orange rounded square with the tower
pub fn logo(ui: &mut egui::Ui, size: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(size, size), egui::Sense::hover());
    logo_at(ui.painter(), r);
}
pub fn logo_at(p: &egui::Painter, r: Rect) {
    let size = r.width();
    p.rect_filled(r, CornerRadius::same((size * 0.28) as u8), ORANGE_DK);
    let u = size / 24.0;
    let o = r.min;
    let st = Stroke::new(1.6 * u, Color32::WHITE);
    let body = Rect::from_min_max(o + vec2(8.0 * u, 9.0 * u), o + vec2(16.0 * u, 18.0 * u));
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
    let bg = if hov { if is_dark() { fill.gamma_multiply(1.12) } else { fill.gamma_multiply(0.92) } } else { fill };
    p.rect_filled(r, CornerRadius::same(6), bg);
    if stroke != Color32::TRANSPARENT { p.rect_stroke(r, CornerRadius::same(6), Stroke::new(1.0_f32, stroke), egui::StrokeKind::Inside); }
    p.galley(r.center() - galley.size() / 2.0, galley, text);
    if hov { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    resp
}
pub fn primary_btn(ui: &mut egui::Ui, t: &str) -> egui::Response { button(ui, t, ORANGE_DK, Color32::TRANSPARENT, Color32::WHITE, 88.0, 32.0) }
pub fn danger_btn(ui: &mut egui::Ui, t: &str) -> egui::Response { button(ui, t, ORANGE_DK, Color32::TRANSPARENT, Color32::WHITE, 70.0, 28.0) }
/// the light orange outlined button ("WI-FI CLIENTS ->")
pub fn ghost_btn(ui: &mut egui::Ui, t: &str) -> egui::Response { button(ui, t, ghost_bg(), ghost_stroke(), ORANGE_DK, 70.0, 28.0) }
pub fn white_btn(ui: &mut egui::Ui, t: &str, h: f32) -> egui::Response { button(ui, t, card_bg(), input_border(), ink(), 70.0, h) }
pub fn button_wide(ui: &mut egui::Ui, t: &str, w: f32) -> egui::Response { button(ui, t, ORANGE_DK, Color32::TRANSPARENT, Color32::WHITE, w, 40.0) }
pub fn big_btn(ui: &mut egui::Ui, t: &str, w: f32) -> egui::Response { button(ui, t, ORANGE_DK, Color32::TRANSPARENT, Color32::WHITE, w, 36.0) }

/// a small uppercase tag ("ON", "LOCAL", "OPEN")
pub fn pill(ui: &mut egui::Ui, t: &str, c: Color32) {
    egui::Frame::new().fill(rgba(c.r(), c.g(), c.b(), if is_dark() { 38 } else { 26 }))
        .stroke(Stroke::new(1.0_f32, rgba(c.r(), c.g(), c.b(), if is_dark() { 88 } else { 60 })))
        .corner_radius(CornerRadius::same(4)).inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| { ui.label(RichText::new(t.to_uppercase()).font(bold(10.5)).color(c)); });
}
/// the version tag of the login window ("v4.0.0", lower case)
pub fn vtag(ui: &mut egui::Ui, t: &str) {
    egui::Frame::new().fill(rgba(255, 61, 0, if is_dark() { 40 } else { 26 })).corner_radius(CornerRadius::same(4)).inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| { ui.label(RichText::new(t).font(bold(11.0)).color(ORANGE_DK)); });
}
/// a gray outlined tag ("LAN · AP", "^K")
pub fn tag(ui: &mut egui::Ui, t: &str) {
    egui::Frame::new().fill(surface()).stroke(Stroke::new(1.0_f32, input_border()))
        .corner_radius(CornerRadius::same(4)).inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| { ui.label(RichText::new(t.to_uppercase()).font(bold(10.5)).color(sub_ink())); });
}
pub fn dot(ui: &mut egui::Ui, c: Color32) {
    let (r, _) = ui.allocate_exact_size(vec2(10.0, 10.0), egui::Sense::hover());
    ui.painter().circle_filled(r.center(), 3.6, c);
}

/// slim console progress bar (0..=100)
pub fn bar(ui: &mut egui::Ui, pct: f32, col: Color32) {
    let p = (pct / 100.0).clamp(0.0, 1.0);
    let (r, _) = ui.allocate_exact_size(vec2(110.0, 7.0), egui::Sense::hover());
    let pt = ui.painter();
    pt.rect_filled(r, CornerRadius::same(3), sub_bg());
    if p > 0.01 {
        let fill_r = Rect::from_min_size(r.min, vec2((r.width() * p).max(5.0), r.height()));
        pt.rect_filled(fill_r, CornerRadius::same(3), col);
    }
}

/// crisp live sparkline chart for Overview traffic monitoring
pub fn sparkline(ui: &mut egui::Ui, h: f32, series: &[(&str, Color32, &[f32])], unit: &str) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), egui::Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::same(6), surface());
    p.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0_f32, line()), egui::StrokeKind::Inside);

    let max_v = series.iter().flat_map(|(_, _, vals)| vals.iter().copied()).fold(0.5_f32, f32::max);
    let top_v = if max_v <= 1.0 { 1.0 } else if max_v <= 5.0 { 5.0 } else if max_v <= 20.0 { 20.0 } else if max_v <= 50.0 { 50.0 } else if max_v <= 100.0 { 100.0 } else { (max_v * 1.15).ceil() };

    let pad_l = 10.0_f32;
    let pad_r = 10.0_f32;
    let pad_t = 12.0_f32;
    let pad_b = 10.0_f32;
    let inner = Rect::from_min_max(pos2(rect.left() + pad_l, rect.top() + pad_t), pos2(rect.right() - pad_r, rect.bottom() - pad_b));

    for k in 1..=3 {
        let y = inner.top() + inner.height() * (k as f32 / 4.0);
        p.hline(inner.x_range(), y, Stroke::new(1.0_f32, line_soft()));
    }
    p.text(pos2(rect.left() + 8.0, rect.top() + 8.0), egui::Align2::LEFT_TOP, format!("{top_v:.0} {unit}"), mono(9.5), muted());

    let has_data = series.iter().any(|(_, _, vals)| vals.len() >= 2);
    if !has_data {
        p.text(rect.center(), egui::Align2::CENTER_CENTER, "COLLECTING TRAFFIC SAMPLES...", mono(11.0), muted());
        return;
    }

    for &(_, col, vals) in series {
        if vals.len() < 2 { continue; }
        let n = vals.len();
        let mut pts = Vec::with_capacity(n);
        for (i, &val) in vals.iter().enumerate() {
            let x = inner.left() + inner.width() * (i as f32 / (n - 1) as f32);
            let frac = (val / top_v).clamp(0.0, 1.0);
            let y = inner.bottom() - inner.height() * frac;
            pts.push(pos2(x, y));
        }
        // subtle translucent fill strip per segment
        for i in 0..pts.len() - 1 {
            let a = pts[i];
            let b0 = pts[i + 1];
            let poly = vec![a, b0, pos2(b0.x, inner.bottom()), pos2(a.x, inner.bottom())];
            p.add(egui::Shape::convex_polygon(poly, rgba(col.r(), col.g(), col.b(), if is_dark() { 34 } else { 24 }), Stroke::NONE));
        }
        p.add(egui::Shape::line(pts.clone(), Stroke::new(2.0_f32, col)));
        if let Some(&last) = pts.last() {
            p.circle_filled(last, 3.2, col);
        }
    }
}

/// an on/off switch
pub fn toggle(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let size = vec2(36.0, 20.0);
    let (rect, mut r) = ui.allocate_exact_size(size, egui::Sense::click());
    if r.clicked() { *on = !*on; r.mark_changed(); }
    let t = ui.ctx().animate_bool(r.id, *on);
    let p = ui.painter();
    let off_bg = if is_dark() { Color32::from_rgb(0x32, 0x38, 0x46) } else { Color32::from_rgb(0xd5, 0xd7, 0xdb) };
    p.rect_filled(rect, CornerRadius::same(10), if *on { ORANGE_DK } else { off_bg });
    let x = egui::lerp((rect.left() + 10.0)..=(rect.right() - 10.0), t);
    p.circle_filled(pos2(x, rect.center().y), 8.0, Color32::WHITE);
    if r.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
    r
}
/// a switch with ON / OFF next to it
pub fn switch(ui: &mut egui::Ui, on: &mut bool) {
    ui.horizontal(|ui| { toggle(ui, on); ui.label(RichText::new(if *on { "ON" } else { "OFF" }).font(bold(11.5)).color(if *on { ORANGE_DK } else { muted() })); });
}

/// the form layout: uppercase keys on the left, controls on the right
pub fn form_grid(ui: &mut egui::Ui, id: impl std::hash::Hash, add: impl FnOnce(&mut egui::Ui)) {
    egui::Grid::new(id).num_columns(2).spacing([18.0, 10.0]).min_col_width(150.0).show(ui, add);
}
pub fn label(ui: &mut egui::Ui, t: &str) { ui.label(caps(t)); }
/// one key / value row across the card (key left, value right)
pub fn kv(ui: &mut egui::Ui, k: &str, v: RichText) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(k.to_uppercase()).font(mono(12.5)).color(sub_ink()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.label(v); });
    });
}
pub fn text_in(ui: &mut egui::Ui, v: &mut String, hint: &str, pass: bool) -> egui::Response {
    egui::Frame::new().fill(card_bg()).stroke(Stroke::new(1.0_f32, input_border())).corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| ui.add(egui::TextEdit::singleline(v).hint_text(hint).password(pass).frame(false).font(mono(13.5)).desired_width(260.0))).inner
}
pub fn combo(ui: &mut egui::Ui, id: impl std::hash::Hash, v: &mut String, opts: &[(String, String)]) {
    let cur = opts.iter().find(|o| &o.0 == v).map(|o| o.1.clone()).unwrap_or_else(|| v.clone());
    let pid = ui.make_persistent_id(id);
    let (r, resp) = ui.allocate_exact_size(vec2(282.0, 32.0), egui::Sense::click());
    let open = ui.memory(|m| m.is_popup_open(pid));
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(6), card_bg());
    p.rect_stroke(r, CornerRadius::same(6), Stroke::new(1.0_f32, if open || resp.hovered() { ORANGE } else { input_border() }), egui::StrokeKind::Inside);
    p.text(r.left_center() + vec2(10.0, 0.0), egui::Align2::LEFT_CENTER, &cur, mono(13.0), ink());
    p.text(r.right_center() - vec2(12.0, 0.0), egui::Align2::CENTER_CENTER, "▾", mono(12.0), muted());
    if resp.clicked() { ui.memory_mut(|m| m.toggle_popup(pid)); }
    egui::popup::popup_below_widget(ui, pid, &resp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
        ui.set_min_width(270.0);
        for (k, l) in opts {
            let sel = k == v;
            if ui.add(egui::Button::new(RichText::new(l).font(if sel { bold(13.0) } else { mono(13.0) }).color(if sel { ORANGE_DK } else { ink() })).frame(false).min_size(vec2(266.0, 26.0))).clicked() { *v = k.clone(); }
        }
    });
}

/// a table: uppercase header, rows; returns the clicked row key
pub fn table(ui: &mut egui::Ui, id: &str, head: &[&str], rows: &[(String, Vec<RichText>)], sel: &Option<String>) -> Option<String> {
    let mut clicked = None;
    let hi = orange_soft();
    egui::ScrollArea::horizontal().id_salt(id).show(ui, |ui| {
        egui::Grid::new(id).striped(true).num_columns(head.len()).min_col_width(50.0).spacing([20.0, 8.0]).show(ui, |ui| {
            for h in head { ui.label(caps(h)); }
            ui.end_row();
            for (k, cells) in rows {
                for c in cells {
                    let mut t = c.clone();
                    if sel.as_deref() == Some(k.as_str()) { t = t.background_color(hi); }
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

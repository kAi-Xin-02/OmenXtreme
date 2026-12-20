use super::*;
use eg::{
    Align2, FontFamily, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind::Inside,
    pos2 as pt,
};
#[derive(Clone, Copy)]
struct Palette {
    ink: C,
    secondary: C,
    muted: C,
    panel: C,
    raised: C,
    canvas: C,
    border: C,
    groove: C,
    hover: C,
    pressed: C,
    selected: C,
    base: C,
    accent_base: C,
    keyboard: C,
}

fn palette(ctx: &eg::Context) -> Palette {
    if ctx.style().visuals.dark_mode {
        Palette {
            ink: C::from_rgb(245, 242, 233),
            secondary: C::from_rgb(201, 199, 192),
            muted: C::from_rgb(163, 163, 159),
            panel: C::from_rgb(43, 44, 46),
            raised: C::from_rgb(53, 54, 56),
            canvas: C::from_rgb(26, 27, 29),
            border: C::from_rgb(102, 103, 105),
            groove: C::from_rgb(71, 72, 75),
            hover: C::from_rgb(70, 71, 74),
            pressed: C::from_rgb(34, 35, 37),
            selected: C::from_rgb(82, 53, 39),
            base: C::from_rgb(19, 20, 22),
            accent_base: C::from_rgb(132, 66, 32),
            keyboard: C::from_rgb(30, 31, 33),
        }
    } else {
        Palette {
            ink: C::from_rgb(22, 22, 20),
            secondary: C::from_rgb(82, 81, 76),
            muted: C::from_rgb(134, 132, 126),
            panel: C::from_rgb(235, 234, 228),
            raised: C::from_rgb(242, 241, 235),
            canvas: C::from_rgb(225, 224, 218),
            border: C::from_gray(151),
            groove: C::from_gray(193),
            hover: C::WHITE,
            pressed: C::from_rgb(210, 208, 201),
            selected: C::from_rgb(240, 231, 219),
            base: C::from_rgb(184, 182, 175),
            accent_base: C::from_rgb(203, 162, 134),
            keyboard: C::from_rgb(225, 223, 216),
        }
    }
}
const HOT: C = C::from_rgb(232, 94, 44);
pub fn setup(ctx: &eg::Context) {
    ctx.set_theme(
        match std::fs::read_to_string(hp::data("theme.txt")).as_deref() {
            Ok("Dark") => eg::ThemePreference::Dark,
            Ok("Light") => eg::ThemePreference::Light,
            _ => eg::ThemePreference::System,
        },
    );
    let mut fonts = eg::FontDefinitions::default();
    for (name, file, base) in [
        ("mono", "consola", FontFamily::Monospace),
        ("bold", "seguisb", FontFamily::Proportional),
        ("ui", "segoeui", FontFamily::Proportional),
    ] {
        let mut list = fonts.families[&base].clone();
        if let Ok(bytes) = std::fs::read(format!(r"C:\Windows\Fonts\{file}.ttf")) {
            fonts
                .font_data
                .insert(name.into(), eg::FontData::from_owned(bytes).into());
            list.insert(0, name.into());
        }
        fonts.families.insert(FontFamily::Name(name.into()), list);
    }
    ctx.set_fonts(fonts);
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pt(x, y), vec2(w, h))
}
fn edge(p: &Painter, r: Rect, c: C, k: u8) {
    p.rect_stroke(r, k, Stroke::new(1_f32, c), Inside);
}
fn shadow(p: &Painter, r: Rect, k: u8, blur: u8, offset: i8) {
    p.add(
        eg::epaint::Shadow {
            offset: [0, offset],
            blur,
            spread: 0,
            color: C::from_black_alpha(65),
        }
        .as_shape(r, k),
    );
}
fn plate(p: &Painter, r: Rect) {
    let theme = palette(p.ctx());
    shadow(p, r, 9, 7, 3);
    p.rect_filled(r, 9, theme.panel);
    edge(p, r, C::from_white_alpha(81), 9);
}
fn text(p: &Painter, x: f32, y: f32, s: impl ToString, size: f32, c: C, font: &str, center: bool) {
    p.text(
        pt(x, y),
        if center {
            Align2::CENTER_CENTER
        } else {
            Align2::LEFT_CENTER
        },
        s.to_string(),
        FontId::new(
            size * if font == "mono" { 0.90 } else { 0.96 },
            FontFamily::Name(font.into()),
        ),
        c,
    );
}
fn label(p: &Painter, x: f32, y: f32, s: impl ToString, size: f32, c: C) {
    text(p, x, y, s, size, c, "mono", false)
}
fn led(p: &Painter, a: Pos2) {
    for i in (5..11).rev() {
        p.circle_filled(a, i as f32, C::from_rgba_unmultiplied(255, 91, 19, 14));
    }
    p.circle(a, 4., C::from_rgb(255, 116, 58), Stroke::new(1_f32, HOT));
}
fn button(ui: &eg::Ui, r: Rect, title: &str, sub: &str, on: bool, enabled: bool) -> bool {
    let theme = palette(ui.ctx());
    let resp = ui.interact(
        r,
        ui.id().with(title),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let p = ui.painter();
    let down = resp.is_pointer_button_down_on() || on;
    let large = !sub.is_empty();
    let accent = large && on;
    let shell = if accent {
        C::from_rgb(183, 91, 54)
    } else {
        theme.border
    };
    let fg = if enabled { theme.ink } else { theme.muted };
    if accent {
        p.add(
            eg::epaint::Shadow {
                offset: [0, 3],
                blur: 11,
                spread: 0,
                color: C::from_rgba_unmultiplied(239, 91, 35, 84),
            }
            .as_shape(r, 7),
        );
    }
    shadow(p, r, 6, if large { 7 } else { 3 }, 2);
    p.rect_filled(
        r,
        6,
        if accent {
            theme.accent_base
        } else {
            theme.base
        },
    );
    let top = r.with_max_y(r.bottom() - if large { 7. } else { 2. });
    p.rect_filled(top, 6, if down { theme.pressed } else { theme.raised });
    let inset = if large { 6. } else { 2. };
    let inner = Rect::from_min_max(
        r.min + vec2(inset, inset),
        pt(r.right() - inset, top.bottom()),
    );
    p.rect_filled(
        inner,
        5,
        if enabled && resp.hovered() {
            theme.hover
        } else if accent {
            theme.selected
        } else if down {
            theme.pressed
        } else {
            theme.panel
        },
    );
    if !down || large {
        edge(p, inner, C::from_white_alpha(75), 5);
    }
    p.rect_stroke(
        r,
        7,
        Stroke::new(
            if large { 1.4_f32 } else { 1. },
            if resp.has_focus() { HOT } else { shell },
        ),
        Inside,
    );
    let a = r.center();
    if on {
        led(
            p,
            pt(
                r.left() + if large { 21. } else { 16. },
                a.y - if large { 9. } else { 0. },
            ),
        );
    }
    text(
        p,
        a.x,
        a.y - if large { 9. } else { 0. },
        title,
        if large { 18. } else { 15. },
        fg,
        "mono",
        true,
    );
    if large {
        text(p, a.x, a.y + 9., sub, 14., fg, "mono", true);
    }
    resp.clicked() && enabled
}
fn scale(
    ui: &eg::Ui,
    id: &str,
    x: f32,
    y: f32,
    w: f32,
    value: &mut u8,
    min: u8,
    max: u8,
    enabled: bool,
) {
    let theme = palette(ui.ctx());
    let big = id == "charge";
    let r = rect(x, y - 17., w, 34.);
    let resp = ui.interact(
        r,
        ui.id().with(id),
        if enabled {
            Sense::click_and_drag()
        } else {
            Sense::hover()
        },
    );
    let range = (max - min) as f32;
    if enabled {
        if let Some(a) = resp.interact_pointer_pos() {
            *value = min + (((a.x - x) / w).clamp(0., 1.) * range).round() as u8;
            resp.request_focus();
        }
        if resp.has_focus() {
            ui.input(|i| {
                if i.key_pressed(eg::Key::ArrowRight) {
                    *value = value.saturating_add(1).min(max)
                }
                if i.key_pressed(eg::Key::ArrowLeft) {
                    *value = value.saturating_sub(1).max(min)
                }
            });
        }
    }
    let p = ui.painter();
    if enabled {
        let n = if big { 50 } else { 17 };
        for i in 0..=n {
            let a = x + 8. + (w - 16.) * i as f32 / n as f32;
            for d in [-1., 1.] {
                p.line_segment(
                    [
                        pt(a, y + d * 8.),
                        pt(a, y + d * if big && i % 5 == 0 { 17. } else { 13. }),
                    ],
                    Stroke::new(1_f32, theme.border),
                );
            }
        }
    }
    p.rect_filled(
        rect(x, y - 3., w, 6.),
        3,
        if enabled { theme.muted } else { theme.groove },
    );
    p.rect_filled(rect(x, y - 1., w, 4.), 2, theme.groove);
    let a = pt(x + w * value.saturating_sub(min) as f32 / range, y);
    let knob = Rect::from_center_size(
        a,
        if big {
            vec2(22., 35.)
        } else if enabled {
            vec2(18., 28.)
        } else {
            vec2(20., 20.)
        },
    );
    shadow(p, knob, 5, 7, 3);
    p.rect_filled(knob, if enabled { 5 } else { 10 }, theme.raised);
    edge(
        p,
        knob,
        if resp.has_focus() { HOT } else { theme.border },
        if enabled { 5 } else { 10 },
    );
    if enabled {
        p.rect_filled(
            Rect::from_center_size(a, vec2(2.5, knob.height() - 12.)),
            1,
            if big { HOT } else { theme.secondary },
        );
    }
}
fn dial(p: &Painter, max: Option<bool>) {
    let theme = palette(p.ctx());
    let a = pt(796., 180.);
    for i in 0..=16 {
        let v = eg::Vec2::angled((150. + i as f32 * 15.).to_radians());
        p.line_segment(
            [a + v * 33., a + v * 39.],
            Stroke::new(
                1_f32,
                if i % 4 == 0 {
                    theme.secondary
                } else {
                    theme.muted
                },
            ),
        );
    }
    shadow(p, Rect::from_center_size(a, vec2(55., 55.)), 28, 12, 6);
    p.circle(a, 28., theme.groove, Stroke::new(1_f32, theme.muted));
    p.circle(
        a - vec2(0., 2.),
        26.,
        theme.raised,
        Stroke::new(1_f32, theme.hover),
    );
    if let Some(full) = max {
        let v = eg::Vec2::angled(if full { 0.45 } else { -0.84 });
        p.line_segment(
            [a + v * 9., a + v * 22.],
            Stroke::new(3_f32, theme.secondary),
        );
    }
    for i in 0..5 {
        let v = eg::Vec2::angled(i as f32 * std::f32::consts::TAU / 5.);
        let b = pt(738., 180.);
        p.add(eg::epaint::CubicBezierShape::from_points_stroke(
            [b, b + v * 14., b + v * 12. + v.rot90() * 10., b],
            false,
            C::TRANSPARENT,
            Stroke::new(1_f32, theme.secondary),
        ));
    }
    for y in [140., 214.] {
        p.circle_stroke(pt(838., y), 3.5, Stroke::new(1_f32, theme.muted));
        p.line_segment(
            [pt(836., y - 2.), pt(840., y + 2.)],
            Stroke::new(1_f32, theme.muted),
        );
    }
}
fn keyboard(p: &Painter, colors: zones::Palette, multi: bool) {
    let theme = palette(p.ctx());
    let r = rect(29., 466., 392., 134.);
    p.rect_filled(r, 7, theme.keyboard);
    edge(p, r, theme.border, 7);
    let color_at = |i: usize| {
        let [r, g, b] = colors[i];
        C::from_rgb(r, g, b)
    };
    for (j, keys) in [
        &[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1][..],
        &[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2],
        &[2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2],
        &[2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2],
        &[2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 3],
        &[1, 1, 1, 1, 6, 1, 1, 1, 1, 1],
    ]
    .iter()
    .enumerate()
    {
        let y = [478., 492., 512., 532., 552., 572.][j];
        let h = if j == 0 { 11. } else { 17. };
        let mut x = 39.;
        for (i, k) in keys.iter().enumerate() {
            let w = *k as f32 * 19.6;
            let key = rect(x, y, w - 3., h);
            let lit = if j == 5 {
                i == 4
            } else if j == 0 {
                (2..13).contains(&i)
            } else {
                i > 0 && i + 1 < keys.len()
            };
            let zone = if j == 2 && i == 2 || j == 3 && (1..=3).contains(&i) {
                3
            } else if x < 145. {
                2
            } else if x < 251. {
                1
            } else {
                0
            };
            let color = color_at(zone);
            if lit || multi {
                p.rect_filled(key.expand(2.), 3, color.gamma_multiply(0.13));
                p.rect_filled(key, 2, theme.panel);
                edge(p, key, color.lerp_to_gamma(theme.secondary, 0.49), 2);
            } else {
                edge(p, key, theme.secondary, 2);
            }
            x += w;
        }
        for i in 0..4 {
            if (j == 3 || j == 5) && i == 3 || j == 5 && i == 1 {
                continue;
            }
            let key = rect(
                336. + 20. * i as f32,
                y,
                16. + if j == 5 && i == 0 { 20. } else { 0. },
                h + if i == 3 && (j == 2 || j == 4) {
                    20.
                } else {
                    0.
                },
            );
            p.rect_filled(key.expand(2.), 3, color_at(0).gamma_multiply(0.08));
            edge(p, key, color_at(0).lerp_to_gamma(theme.secondary, 0.49), 2);
        }
    }
}
impl App {
    fn select_theme(&mut self, ctx: &eg::Context, preference: eg::ThemePreference) {
        let name = match preference {
            eg::ThemePreference::System => "System",
            eg::ThemePreference::Dark => "Dark",
            eg::ThemePreference::Light => "Light",
        };
        ctx.set_theme(preference);
        if let Err(err) = std::fs::write(hp::data("theme.txt"), name) {
            self.status = format!("Could not save theme: {err}");
            self.details = true;
        }
    }

    fn lighting(&mut self, ui: &eg::Ui) {
        let theme = palette(ui.ctx());
        let p = ui.painter();
        let before = self.light;
        let mut apply = false;
        let mut swatch = false;
        plate(p, rect(14., 427., 836., 227.));
        label(p, 29., 448., "KEYBOARD LIGHTING", 17., theme.ink);
        label(
            p,
            186.,
            448.,
            if self.light.zones.is_some() {
                "FOUR-ZONE RGB"
            } else if self.rgb {
                "SINGLE-ZONE RGB"
            } else {
                "UNAVAILABLE"
            },
            14.,
            theme.secondary,
        );
        keyboard(p, self.preview, self.light.zones.is_some());
        if self.light.zones.is_some() {
            for (j, (title, zone)) in [
                ("ALL", None),
                ("LEFT", Some(2)),
                ("CENTRE", Some(1)),
                ("RIGHT", Some(0)),
                ("WASD", Some(3)),
            ]
            .into_iter()
            .enumerate()
            {
                if button(
                    ui,
                    rect(355. + j as f32 * 98., 434., 89., 26.),
                    title,
                    "",
                    self.selected == zone,
                    self.rgb,
                ) {
                    self.selected = zone;
                }
            }
        }
        if button(
            ui,
            rect(29., 611., 98., 29.),
            if self.light.level == 0 {
                "LIGHTS ON"
            } else {
                "LIGHTS OFF"
            },
            "",
            false,
            self.rgb,
        ) {
            self.toggle_light();
            apply = true;
        }
        if button(
            ui,
            rect(139., 611., 129., 29.),
            "RESTORE COLOUR",
            "",
            false,
            self.rgb,
        ) {
            self.send(Request::Reset);
        }
        let (title, target) = if ui.visuals().dark_mode {
            ("LIGHT THEME", eg::ThemePreference::Light)
        } else {
            ("DARK THEME", eg::ThemePreference::Dark)
        };
        if button(ui, rect(280., 611., 115., 29.), title, "", false, true) {
            self.select_theme(ui.ctx(), target);
        }
        for (i, s) in ["STATIC", "SPECTRUM", "BREATHE"].iter().enumerate() {
            if button(
                ui,
                rect(444. + i as f32 * 134., 466., 123., 29.),
                s,
                "",
                self.light.effect == i && self.light.level > 0,
                self.rgb,
            ) {
                self.light.effect = i;
                apply = true;
                if self.light.level == 0 {
                    self.light.level = 100;
                }
            }
        }
        for (i, rgb) in [
            [0, 219, 245],
            [193, 87, 240],
            [255, 71, 58],
            [255, 160, 12],
            [45, 202, 98],
            [255, 255, 255],
            [230, 230, 230],
        ]
        .iter()
        .enumerate()
        {
            let a = pt(456. + i as f32 * 40., 521.);
            let r = Rect::from_center_size(a, vec2(25., 25.));
            let resp = ui.interact(r.expand(3.), ui.id().with(("colour", i)), Sense::click());
            shadow(p, r, 13, 4, 2);
            p.circle(
                a,
                12.,
                C::from_rgb(rgb[0], rgb[1], rgb[2]),
                Stroke::new(
                    1_f32,
                    if resp.hovered() || resp.has_focus() {
                        theme.ink
                    } else {
                        C::from_black_alpha(96)
                    },
                ),
            );
            p.circle_stroke(a, 11., Stroke::new(1_f32, C::from_white_alpha(84)));
            if i == 6 {
                for n in 0..32 {
                    let t = n as f32 / 32.;
                    p.circle_filled(
                        a + eg::Vec2::angled(t * std::f32::consts::TAU) * 4.5,
                        2.5,
                        C::from(eg::ecolor::Hsva::new(t, 0.68, 0.95, 1.)),
                    );
                }
                if self.rgb
                    && (resp.clicked()
                        || ui
                            .interact(
                                rect(712., 506., 58., 30.),
                                ui.id().with("custom"),
                                Sense::click(),
                            )
                            .clicked())
                {
                    self.custom = true;
                }
            } else if resp.clicked() && self.rgb {
                self.light.rgb = *rgb;
                apply = true;
                swatch = true;
            }
        }
        label(p, 716., 521., "Custom", 14., theme.ink);
        if self.custom {
            eg::Window::new("Custom colour")
                .collapsible(false)
                .resizable(false)
                .open(&mut self.custom)
                .show(ui.ctx(), |ui| {
                    let [r, g, b] = match (self.light.zones, self.selected) {
                        (Some(z), Some(i)) => z[i],
                        _ => self.light.rgb,
                    };
                    let mut color = C::from_rgb(r, g, b);
                    if eg::color_picker::color_picker_color32(
                        ui,
                        &mut color,
                        eg::color_picker::Alpha::Opaque,
                    ) {
                        swatch = true;
                        self.light.rgb = color.to_srgba_unmultiplied()[..3].try_into().unwrap();
                    }
                });
        }
        if before.rgb != self.light.rgb || swatch {
            self.assign_zone();
            if self.light.effect == 1 {
                self.light.effect = 0;
            }
            if self.light.level == 0 {
                self.light.level = 100;
            }
        }
        label(p, 444., 558., "BRIGHTNESS", 15., theme.ink);
        scale(
            ui,
            "brightness",
            534.,
            558.,
            259.,
            &mut self.light.level,
            0,
            100,
            self.rgb,
        );
        label(
            p,
            805.,
            558.,
            format!("{}%", self.light.level),
            15.,
            theme.ink,
        );
        let cycle = self.light.effect != 0 && self.rgb;
        let c = if cycle { theme.ink } else { theme.muted };
        label(p, 444., 593., "CYCLE", 15., c);
        scale(
            ui,
            "cycle",
            534.,
            593.,
            259.,
            &mut self.light.period,
            8,
            60,
            cycle,
        );
        label(p, 805., 593., format!("{} s", self.light.period), 15., c);
        if before.level > 0 && self.light.level == 0 {
            self.previous_level = before.level;
        }
        if before != self.light || apply {
            self.pending = Some(Instant::now());
        }
    }
    fn assign_zone(&mut self) {
        if let Some(colors) = self.light.zones.as_mut() {
            if let Some(i) = self.selected {
                colors[i] = self.light.rgb;
            } else {
                colors.fill(self.light.rgb);
            }
        }
    }
    fn toggle_light(&mut self) {
        if self.light.level > 0 {
            self.previous_level = self.light.level;
            self.light.level = 0;
        } else {
            self.light.level = self.previous_level.clamp(1, 100);
            if self.light.zones.is_some_and(|z| z == [[0; 3]; 4]) {
                self.light.zones = Some([[0, 219, 245]; 4]);
            }
            if self.light.rgb == [0; 3] {
                self.light.rgb = [0, 219, 245];
            }
        }
    }
    pub(super) fn dashboard(&mut self, ctx: &eg::Context) {
        let theme = palette(ctx);
        let size = ctx.screen_rect().size();
        let z = ctx.zoom_factor() * (size.x / 864.).min(size.y / 668.);
        if (z - ctx.zoom_factor()).abs() > 0.003 && z > 0.3 {
            ctx.set_zoom_factor(z);
        }
        eg::CentralPanel::default()
            .frame(eg::Frame::new().fill(theme.canvas))
            .show(ctx, |ui| {
                let wide = size.x >= 1088.;
                let width = if wide { size.x } else { 864. };
                let offset = (size - vec2(width, 668.)) * 0.5;
                let layer = ui.layer_id();
                ctx.set_transform_layer(layer, eg::emath::TSTransform::from_translation(offset));
                let ui = &mut ui.new_child(
                    eg::UiBuilder::new()
                        .layer_id(layer)
                        .max_rect(rect(0., 0., 864., 668.)),
                );
                let canvas = rect(-offset.x, -offset.y, size.x, size.y);
                ui.set_clip_rect(canvas);
                let p = ui.painter();
                p.rect_filled(canvas, 0, theme.canvas);
                p.rect_filled(
                    rect(
                        canvas.left(),
                        canvas.top(),
                        canvas.width(),
                        116. - canvas.top(),
                    ),
                    0,
                    theme.raised,
                );
                for y in [37., 116.] {
                    p.line_segment(
                        [pt(canvas.left(), y), pt(canvas.right(), y)],
                        Stroke::new(1_f32, theme.groove),
                    );
                }
                text(
                    p,
                    width / 2.,
                    19.,
                    "Omen Xtreme",
                    15.,
                    theme.ink,
                    "ui",
                    true,
                );
                let title = ui.interact(
                    rect(
                        canvas.left(),
                        canvas.top(),
                        canvas.width() - 114.,
                        37. - canvas.top(),
                    ),
                    ui.id().with("title"),
                    Sense::click_and_drag(),
                );
                let maximize = || {
                    ctx.send_viewport_cmd(View::Maximized(
                        !ctx.input(|i| i.viewport().maximized.unwrap_or(false)),
                    ))
                };
                if title.drag_started() {
                    ctx.send_viewport_cmd(View::StartDrag);
                }
                if title.double_clicked() {
                    maximize();
                }
                for i in 0..3 {
                    let x = canvas.right() - 95. + 38. * i as f32;
                    let r = rect(x - 19., 0., 38., 36.);
                    let resp = ui.interact(r, ui.id().with(("caption", i)), Sense::click());
                    if resp.hovered() || resp.has_focus() {
                        p.rect_filled(
                            r,
                            0,
                            if i == 2 {
                                C::LIGHT_RED
                            } else {
                                C::from_black_alpha(22)
                            },
                        );
                    }
                    let line = |y: f32, h: f32| {
                        p.line_segment(
                            [pt(x - 4.5, y), pt(x + 4.5, h)],
                            Stroke::new(1_f32, theme.ink),
                        )
                    };
                    match i {
                        0 => {
                            line(19., 19.);
                        }
                        1 => edge(p, rect(x - 5., 14., 10., 10.), theme.ink, 0),
                        _ => {
                            line(14., 24.);
                            line(24., 14.);
                        }
                    }
                    if resp.clicked() {
                        match i {
                            0 => ctx.send_viewport_cmd(View::Minimized(true)),
                            1 => maximize(),
                            _ => self.close_dashboard(ctx),
                        }
                    }
                }
                for d in [-1., 1.] {
                    for shape in [
                        &[(1., 87.), (1., 72.), (6., 67.), (6., 82.)][..],
                        &[(6., 67.), (21., 67.), (17., 71.), (5., 71.)],
                        &[(5., 72.5), (15.5, 72.5), (12., 76.), (5., 76.)],
                        &[(5., 77.5), (10.5, 77.5), (6., 82.), (5., 82.)],
                    ] {
                        let points = shape.iter().map(|(x, y)| pt(39. + x * d, *y)).collect();
                        p.add(Shape::convex_polygon(points, theme.ink, Stroke::NONE));
                    }
                }
                text(p, 72., 68., "Omen Xtreme", 27., theme.ink, "bold", false);
                let (ac, b) = hp::power();
                label(
                    p,
                    72.,
                    93.,
                    format!(
                        "{}  /  {} {}%",
                        self.system
                            .model
                            .chars()
                            .take(48)
                            .collect::<String>()
                            .to_uppercase(),
                        if ac { "AC CONNECTED" } else { "BATTERY" },
                        b
                    ),
                    14.,
                    theme.secondary,
                );
                if button(
                    ui,
                    rect(canvas.right() - 196., 63., 76., 28.),
                    "DETAILS",
                    "",
                    false,
                    true,
                ) {
                    self.details = true;
                }
                if button(
                    ui,
                    rect(canvas.right() - 109., 63., 91., 28.),
                    "RECONNECT",
                    "",
                    false,
                    true,
                ) {
                    self.send(Request::Refresh);
                }
                for (i, name) in self.system.titles().iter().enumerate() {
                    let x = 14. + 282. * i as f32;
                    plate(p, rect(x, 129., 272., 97.));
                    label(
                        p,
                        x + 15.,
                        148.,
                        name,
                        (450. / name.chars().count().max(1) as f32).min(15.),
                        theme.ink,
                    );
                    if i == 2 {
                        label(
                            p,
                            x + 15.,
                            180.,
                            match self.max {
                                Some(true) => "MAXIMUM",
                                Some(false) => "AUTOMATIC",
                                None => "—",
                            },
                            24.,
                            theme.ink,
                        );
                        dial(p, self.max);
                    } else {
                        let temp = self.history.last().and_then(|v| v[i]);
                        text(
                            p,
                            x + 15.,
                            178.,
                            temp.map_or("—".into(), |v| format!("{v} °C")),
                            29.,
                            theme.ink,
                            "bold",
                            false,
                        );
                        if let Some(value) = temp {
                            temperature_led(p, pt(x + 251., 180.), i, value);
                        } else {
                            label(p, x + 244., 180., "−", 21., theme.secondary);
                        }
                        for j in 0..61 {
                            for k in 0..4 {
                                p.rect_filled(
                                    rect(x + 15. + 4. * j as f32, 199. + 4. * k as f32, 2.6, 2.6),
                                    1,
                                    if j * 100 < temp.unwrap_or(0) as i32 * 61 {
                                        theme.ink
                                    } else {
                                        theme.groove
                                    },
                                );
                            }
                        }
                    }
                }
                plate(p, rect(14., 236., 836., 113.));
                label(p, 29., 256., "POWER MODE", 17., theme.ink);
                label(
                    p,
                    126.,
                    257.,
                    if self.thermal {
                        "ENGINE PERFORMANCE SELECTOR"
                    } else {
                        "WINDOWS POWER PLANS"
                    },
                    14.,
                    theme.secondary,
                );
                for i in 0..4 {
                    if button(
                        ui,
                        rect(29. + 204.5 * i as f32, 274., 192., 61.),
                        &hp::MODES[i].to_uppercase(),
                        if !self.thermal && i >= 2 {
                            "Unsupported"
                        } else {
                            ["2 GHz + Saver", "Everyday", "Auto fans", "Max fans"][i]
                        },
                        self.mode == Some(i),
                        self.ready && (i < 2 || self.thermal && ac),
                    ) {
                        self.status = format!("Applying {}...", hp::MODES[i]);
                        self.send(Request::Mode(i));
                    }
                }
                plate(p, rect(14., 359., 836., 58.));
                label(p, 29., 380., "BATTERY CHARGE LIMIT", 17., theme.ink);
                if let Some((stop, _)) = self.charge {
                    let battery = charge::Battery::read();
                    label(
                        p,
                        29.,
                        397.,
                        format!("{stop}% · {}", battery.label(stop)),
                        13.,
                        if matches!(battery, charge::Battery::Charging(n) if n > stop) {
                            C::from_rgb(220, 88, 44)
                        } else {
                            theme.secondary
                        },
                    );
                    scale(
                        ui,
                        "charge",
                        265.,
                        388.,
                        411.,
                        &mut self.target,
                        50,
                        99,
                        true,
                    );
                    text(
                        p,
                        700.,
                        386.,
                        format!("{}%", self.target),
                        27.,
                        theme.ink,
                        "bold",
                        false,
                    );
                    if button(ui, rect(765., 374., 70., 29.), "APPLY", "", false, true)
                        && stop != self.target
                    {
                        self.send(Request::Charge(self.target));
                    }
                } else {
                    label(
                        p,
                        29.,
                        398.,
                        "Charge service unavailable",
                        14.,
                        theme.secondary,
                    );
                }
                self.lighting(ui);
                if self.error {
                    if button(
                        ui,
                        rect(407., 611., 428., 29.),
                        if self.ready {
                            "CONTROLLER ERROR - VIEW DETAILS"
                        } else {
                            "MONITOR ONLY - VIEW DETAILS"
                        },
                        "",
                        false,
                        true,
                    ) {
                        self.details = true;
                    }
                }
                if wide {
                    self.monitor(ui, width - 864.);
                }
            });
        let mut details = self.details;
        eg::Window::new("Hardware details")
            .open(&mut details)
            .show(ctx, |ui| {
                ui.label(format!("{} / {}", self.system.model, self.system.board));
                ui.label(&self.system.cpu);
                ui.label(&self.system.gpu);
                ui.label(&self.diagnostic);
                ui.label("Green below 50 °C. Red from 85 °C CPU or 80 °C GPU. Orange in between.");
                ui.label(if self.thermal {
                    "Performance and Ultra require AC. Brightness scales RGB intensity."
                } else {
                    "Windows profiles only. HP fan controls unavailable."
                });
                ui.label(&self.status);
                if let Some((stop, start)) = self.charge {
                    ui.separator();
                    let battery = charge::Battery::read();
                    ui.label(format!(
                        "{}  ·  Stop at {stop}%  ·  Resume at {start}%",
                        battery.label(stop)
                    ));
                    if matches!(battery, charge::Battery::Idle(n) if n > stop) {
                        ui.label("Above the limit. Unplug to discharge naturally.");
                    }
                    if ui
                        .checkbox(
                            &mut self.protect_charge,
                            "Delay automatic sleep while charging to the limit",
                        )
                        .changed()
                    {
                        self.send(Request::ChargeSleep(self.protect_charge));
                    }
                    if self.sleep_delayed {
                        ui.label("Sleep delayed during charging. The screen can turn off.");
                    }
                    ui.label("Manual sleep and shutdown can interrupt the limiter.");
                    ui.separator();
                }
                if ui
                    .checkbox(&mut self.omen, "OMEN key cycles modes")
                    .changed()
                {
                    self.send(Request::OmenEnabled(self.omen));
                }
                ui.horizontal(|ui| {
                    ui.label("Theme");
                    for (name, preference) in [
                        ("System", eg::ThemePreference::System),
                        ("Light", eg::ThemePreference::Light),
                        ("Dark", eg::ThemePreference::Dark),
                    ] {
                        if ui
                            .selectable_label(
                                ctx.options(|o| o.theme_preference) == preference,
                                name,
                            )
                            .clicked()
                        {
                            self.select_theme(ctx, preference);
                        }
                    }
                });
                ui.label("Ctrl + Alt + P");
                ui.horizontal(|ui| {
                    if ui.button("Keep in tray").clicked() {
                        self.close_dashboard(ctx);
                    }
                    if ui.button("Restore & exit").clicked() {
                        self.send(Request::Exit);
                    }
                });
            });
        self.details = details;
    }
}

#[test]
fn dashboard_clicks() {
    let ctx = eg::Context::default();
    setup(&ctx);
    let (tx, rx) = channel();
    let mut app = App::connected(tx, channel().1);
    app.ready = true;
    app.rgb = true;
    app.charge = Some((85, 80));
    let mut click = |x, y| {
        let pos = pt(x, y);
        for pressed in [None, Some(true), Some(false)] {
            let mut input = eg::RawInput {
                screen_rect: Some(rect(0., 0., 864., 668.)),
                ..Default::default()
            };
            input.events.push(eg::Event::PointerMoved(pos));
            if let Some(pressed) = pressed {
                input.events.push(eg::Event::PointerButton {
                    pos,
                    pressed,
                    button: eg::PointerButton::Primary,
                    modifiers: Default::default(),
                });
            }
            let _ = ctx.run(input, |ctx| app.dashboard(ctx));
        }
    };
    click(120., 300.);
    assert!(matches!(rx.try_recv(), Ok(Request::Mode(0))));
    click(470., 388.);
    click(795., 390.);
    assert!(matches!(rx.try_recv(), Ok(Request::Charge(74 | 75))));
    click(640., 480.);
    click(685., 78.);
    assert!(app.details);
    assert_eq!(app.light.effect, 1);
}

fn temperature_color(index: usize, t: u8) -> C {
    if t < 50 {
        C::from_rgb(29, 179, 95)
    } else if t >= [85, 80][index] {
        C::from_rgb(223, 43, 40)
    } else {
        HOT
    }
}
fn temperature_led(p: &Painter, a: Pos2, index: usize, t: u8) {
    let c = temperature_color(index, t);
    for r in 5..10 {
        p.circle_filled(a, r as f32, c.gamma_multiply(0.05));
    }
    p.circle(a, 4.6, c, Stroke::new(1_f32, c.gamma_multiply(0.8)));
    p.circle_filled(a - vec2(1., 1.), 1.6, C::from_white_alpha(70));
}
impl App {
    fn monitor(&self, ui: &eg::Ui, w: f32) {
        let theme = palette(ui.ctx());
        let p = ui.painter();
        for i in 0..2 {
            let y = 129. + i as f32 * 207.;
            plate(p, rect(862., y, w - 12., 196.));
            label(
                p,
                878.,
                y + 22.,
                ["CPU HISTORY", "GPU HISTORY"][i],
                16.,
                theme.ink,
            );
            let r = rect(878., y + 50., w - 44., 98.);
            for j in 0..=4 {
                let a = r.top() + j as f32 * r.height() / 4.;
                p.line_segment(
                    [pt(r.left(), a), pt(r.right(), a)],
                    Stroke::new(1_f32, theme.groove),
                );
            }
            let mut prev = None;
            let mut peak = 0;
            for (j, s) in self.history.iter().rev().enumerate() {
                if let Some(t) = s[i] {
                    peak = peak.max(t);
                    let a = pt(
                        r.right() - r.width() * j as f32 / 35.,
                        r.bottom() - t.min(100) as f32 * 0.98,
                    );
                    let c = temperature_color(i, t);
                    if let Some(b) = prev {
                        p.line_segment([a, b], Stroke::new(2_f32, c));
                    }
                    p.circle_filled(a, 2.4, c);
                    prev = Some(a);
                } else {
                    prev = None;
                }
            }
            label(
                p,
                878.,
                y + 173.,
                if peak == 0 {
                    "NO SAMPLES".into()
                } else {
                    format!("PEAK  {peak} °C")
                },
                14.,
                theme.secondary,
            );
        }
        plate(p, rect(862., 543., w - 12., 111.));
        label(p, 878., 564., "TEMPERATURE KEY", 16., theme.ink);
        for (i, (t, s)) in [
            (40, "COOL  < 50 °C"),
            (60, "WARM"),
            (90, "HIGH  85 CPU / 80 GPU"),
        ]
        .iter()
        .enumerate()
        {
            let y = 587. + i as f32 * 23.;
            temperature_led(p, pt(883., y), 0, *t);
            label(p, 899., y, s, 13., theme.secondary);
        }
    }
}
#[test]
fn lights_and_limits() {
    let mut app = App::connected(channel().0, channel().1);
    app.light.level = 42;
    app.toggle_light();
    assert_eq!(app.light.level, 0);
    app.toggle_light();
    assert_eq!(app.light.level, 42);
    assert_ne!(temperature_color(0, 49), HOT);
    assert_eq!(temperature_color(0, 50), HOT);
    assert_eq!(temperature_color(0, 84), HOT);
    assert_ne!(temperature_color(0, 85), HOT);
    assert_ne!(temperature_color(1, 80), HOT);
}

#[test]
fn zone_selection() {
    let mut app = App::connected(channel().0, channel().1);
    let saved = [[12, 34, 56]; 4];
    app.light.zones = Some(saved);
    app.selected = Some(2);
    app.light.rgb = [255, 0, 0];
    app.assign_zone();
    let mut expected = saved;
    expected[2] = [255, 0, 0];
    assert_eq!(app.light.palette(0.), expected);
    app.toggle_light();
    assert_eq!(app.light.palette(0.), [[0; 3]; 4]);
    app.toggle_light();
    assert_eq!(app.light.palette(0.), expected);
    app.selected = None;
    app.assign_zone();
    assert_eq!(app.light.palette(0.), [[255, 0, 0]; 4]);
}

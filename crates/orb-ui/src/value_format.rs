//! How a value reads on screen, shared by the standalone, the Live PA, the plugin editor
//! (the same `App`) and the web build: a number always carries its unit or its context
//! (`79%`, `128.0 BPM`, `-3.0 dB`, `44.1 kHz`), never the raw 0..1 float of the setting
//! behind it (`0.787`). A parameter without a physical unit reads as a percentage of its
//! travel, which is what the knob position means; no unit is invented for it.
//!
//! The selected state of a choice reads the same way everywhere ([`selectable`]): bold
//! text and a 2-point border around the choice, on top of the selection fill, so the
//! state never rests on color alone. The choice is at least 24x24 points (the WCAG 2.2
//! AA target floor), and keyboard focus gets the same border in the selection color.

use egui::{
    Response, RichText, Sense, Stroke, StrokeKind, TextStyle, TextWrapMode, Ui, WidgetText, pos2,
    vec2,
};

/// The least size of an interactive target, in points (WCAG 2.2 AA).
pub const MIN_TARGET: f32 = 24.0;

/// A 0..1 setting as a percentage of its travel: `79%`.
pub fn percent(v: f64) -> String {
    format!("{:.0}%", v.clamp(0.0, 1.0) * 100.0)
}

/// A tempo: `128.0 BPM`.
pub fn bpm(v: f64) -> String {
    format!("{v:.1} BPM")
}

/// A level in decibels, signed above zero: `-3.0 dB`, `+2.0 dB`, `0.0 dB`.
pub fn db(v: f64) -> String {
    if v > 0.0 {
        format!("+{v:.1} dB")
    } else {
        format!("{v:.1} dB")
    }
}

/// A frequency: `440 Hz` below a kilohertz, `44.1 kHz` from there up.
pub fn hz(v: f64) -> String {
    if v >= 1000.0 {
        format!("{:.1} kHz", v / 1000.0)
    } else {
        format!("{v:.0} Hz")
    }
}

/// A pattern number 0..=31 as the panel names it: `A1` .. `D8`.
pub fn pattern(v: f64) -> String {
    let p = (v.round() as i64).clamp(0, 31);
    format!("{}{}", (b'A' + (p / 8) as u8) as char, p % 8 + 1)
}

/// A choice that may be the selected one: bold with a border when selected, bordered in
/// the selection color when it holds the keyboard focus, at least [`MIN_TARGET`] square.
pub fn selectable(ui: &mut Ui, selected: bool, text: impl Into<RichText>) -> Response {
    let mut text = text.into();
    if selected {
        text = text.strong();
    }
    let r = ui.add(egui::Button::selectable(selected, text).min_size(vec2(MIN_TARGET, MIN_TARGET)));
    border(ui, &r, selected);
    r
}

/// The same choice as a full-width row, text at the left: a combo box's, a menu's and the
/// browser's places' items, so their selected state is bold and bordered too, never the
/// fill's color alone (docs/ui_spec.md section 27).
pub fn selectable_row(ui: &mut Ui, selected: bool, text: impl Into<RichText>) -> Response {
    let width = ui.available_width().max(MIN_TARGET);
    let (rect, r) = ui.allocate_exact_size(vec2(width, MIN_TARGET), Sense::click());
    let visuals = ui.visuals().clone();
    if selected {
        ui.painter().rect_filled(
            rect,
            visuals.widgets.active.corner_radius,
            visuals.selection.bg_fill,
        );
    } else if r.hovered() {
        ui.painter().rect_filled(
            rect,
            visuals.widgets.hovered.corner_radius,
            visuals.widgets.hovered.weak_bg_fill,
        );
    }
    let mut text = text.into();
    if selected {
        text = text.strong();
    }
    let galley = WidgetText::from(text).into_galley(
        ui,
        Some(TextWrapMode::Truncate),
        (width - 12.0).max(0.0),
        TextStyle::Button,
    );
    let pos = pos2(rect.left() + 6.0, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(pos, galley, visuals.text_color());
    border(ui, &r, selected);
    r
}

/// [`selectable`] as a value choice, as `Ui::selectable_value`: a click on another choice
/// sets `current` and marks the response changed.
pub fn selectable_value<Value: PartialEq>(
    ui: &mut Ui,
    current: &mut Value,
    alternative: Value,
    text: impl Into<RichText>,
) -> Response {
    let mut r = selectable(ui, *current == alternative, text);
    if r.clicked() && *current != alternative {
        *current = alternative;
        r.mark_changed();
    }
    r
}

/// [`selectable_row`] as a value choice: a combo box's items.
pub fn selectable_value_row<Value: PartialEq>(
    ui: &mut Ui,
    current: &mut Value,
    alternative: Value,
    text: impl Into<RichText>,
) -> Response {
    let mut r = selectable_row(ui, *current == alternative, text);
    if r.clicked() && *current != alternative {
        *current = alternative;
        r.mark_changed();
    }
    r
}

/// The selected (or focused) choice's 2-point border, inside its rect.
fn border(ui: &Ui, r: &Response, selected: bool) {
    if selected || r.has_focus() {
        let color = if selected {
            ui.visuals().text_color()
        } else {
            ui.visuals().selection.stroke.color
        };
        ui.painter().rect_stroke(
            r.rect,
            ui.visuals().widgets.active.corner_radius,
            Stroke::new(2.0, color),
            StrokeKind::Inside,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_carries_its_unit() {
        assert_eq!(percent(0.787), "79%");
        assert_eq!(percent(1.0), "100%");
        assert_eq!(percent(0.0), "0%");
        assert_eq!(percent(2.0), "100%", "clamped to the travel");
        assert_eq!(bpm(128.0), "128.0 BPM");
        assert_eq!(db(-3.04), "-3.0 dB");
        assert_eq!(db(2.0), "+2.0 dB");
        assert_eq!(db(0.0), "0.0 dB");
        assert_eq!(hz(440.0), "440 Hz");
        assert_eq!(hz(44_100.0), "44.1 kHz");
        assert_eq!(pattern(0.0), "A1");
        assert_eq!(pattern(31.0), "D8");
        assert_eq!(pattern(9.0), "B2");
    }

    #[test]
    fn a_choice_is_at_least_the_target_floor_and_selected_is_bold() {
        let ctx = egui::Context::default();
        let mut rects = Vec::new();
        let mut strong = egui::Color32::TRANSPARENT;
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            strong = ui.visuals().strong_text_color();
            ui.horizontal(|ui| {
                rects.push(selectable(ui, true, "A").rect);
                rects.push(selectable(ui, false, "B").rect);
            });
            ui.set_width(200.0);
            rects.push(selectable_row(ui, true, "Row selected").rect);
            rects.push(selectable_row(ui, false, "Row").rect);
        });
        out.textures_delta.clear();
        for rect in &rects {
            assert!(rect.width() >= MIN_TARGET, "{rect:?}");
            assert!(rect.height() >= MIN_TARGET, "{rect:?}");
        }
        // the selected choices (the first and the third) carry a 2-point border on their
        // real rect and their text in the strong ink; the others carry neither
        let bordered: Vec<_> = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.stroke.width == 2.0 => Some(r.rect),
                _ => None,
            })
            .collect();
        assert_eq!(bordered, vec![rects[0], rects[2]], "selected borders");
        let strong_texts = out
            .shapes
            .iter()
            .filter(|s| match &s.shape {
                egui::Shape::Text(t) => t
                    .galley
                    .job
                    .sections
                    .iter()
                    .any(|sec| sec.format.color == strong),
                _ => false,
            })
            .count();
        assert_eq!(strong_texts, 2, "the two selected choices read strong");
    }
}

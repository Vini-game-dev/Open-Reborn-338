//! The 707 kit bar's list button (the "V"): a click opens the kit list
//! overlay and it stays open after the release; a second click closes it.
//! Regression (Elton 14/12): the arrows switched kits but the list button
//! seemed stuck and no menu opened — a quick touch tap presses and
//! releases inside one frame on the web page, and the press was lost.

use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use orb_ui::app::{App, View, rack_areas};
use orb_ui::layout::{self, PANEL_H, PANEL_W};
use orb_ui::model::Panel;

struct Harness {
    ctx: egui::Context,
    app: App,
    time: f64,
    /// The kit list plate was painted in the last frame.
    plate_painted: bool,
}

impl Harness {
    fn new() -> Self {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let mut h = Self {
            ctx,
            app: App::new(Panel::new(), None),
            time: 0.0,
            plate_painted: false,
        };
        h.frame(vec![]);
        h
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 0.016;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(PANEL_W + 16.0, PANEL_H + 16.0),
            )),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.show(ui));
        // the overlay plate's fill (`paint_kit_list`): the list is not
        // only open in state, it is painted
        self.plate_painted = out.shapes.iter().any(|s| {
            matches!(&s.shape, egui::Shape::Rect(r)
                if r.fill == egui::Color32::from_rgb(0xdf, 0xe0, 0xdb)
                    && r.rect.width() > 100.0 && r.rect.height() > 50.0)
        });
        out.textures_delta.clear();
    }

    fn center(&self, id: &str) -> Pos2 {
        // the panel's real fit this frame: the status line (a kit load
        // puts one up) shrinks the fit area, so the V moves — click
        // where it is drawn, as a finger does
        let c = layout::controls().into_iter().find(|c| c.id == id).unwrap();
        let win = Rect::from_min_size(Pos2::ZERO, Vec2::new(PANEL_W + 16.0, PANEL_H + 16.0));
        let (_, area) = rack_areas(win, self.app.menu, false, self.app.status.is_some(), false);
        View::fit_size_margined(area, 1.0, Vec2::new(PANEL_W, PANEL_H))
            .rect(c.x, c.y, c.w, c.h)
            .center()
    }

    fn button(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    /// A normal click: press and release in separate frames.
    fn click(&mut self, id: &str) {
        let pos = self.center(id);
        self.frame(vec![Event::PointerMoved(pos)]);
        self.frame(vec![Self::button(pos, true)]);
        self.frame(vec![Self::button(pos, false)]);
        self.frame(vec![]);
    }

    /// A quick touch tap: press and release queued in the same frame.
    fn tap(&mut self, id: &str) {
        let pos = self.center(id);
        self.frame(vec![
            Event::PointerMoved(pos),
            Self::button(pos, true),
            Self::button(pos, false),
        ]);
        self.frame(vec![]);
    }
}

#[test]
fn the_list_button_opens_the_kit_list_and_it_stays_open() {
    let mut h = Harness::new();
    assert!(!h.app.panel.sampler_kit_list);
    h.click("ondamoler.kit_list");
    assert!(
        h.app.panel.sampler_kit_list,
        "the V button must open the kit list"
    );
    // a second click on the V closes it again, exactly once
    h.click("ondamoler.kit_list");
    assert!(
        !h.app.panel.sampler_kit_list,
        "the V button must close the kit list"
    );
}

#[test]
fn a_quick_tap_in_one_frame_opens_the_kit_list() {
    let mut h = Harness::new();
    h.tap("ondamoler.kit_list");
    assert!(
        h.app.panel.sampler_kit_list,
        "a same-frame tap on the V must open the kit list"
    );
    assert!(h.plate_painted, "the open kit list must be painted");
    // a same-frame tap on the V closes it and does not reopen it
    h.tap("ondamoler.kit_list");
    assert!(!h.app.panel.sampler_kit_list);
    // the arrows take the same quick tap
    let before = h.app.panel.sampler_kit_name().to_string();
    h.tap("ondamoler.kit_next");
    assert_ne!(
        h.app.panel.sampler_kit_name(),
        before,
        "the arrow must step"
    );
    // and a normal click still toggles it exactly once each way
    h.click("ondamoler.kit_list");
    assert!(h.app.panel.sampler_kit_list);
    h.click("ondamoler.kit_list");
    assert!(!h.app.panel.sampler_kit_list);
}

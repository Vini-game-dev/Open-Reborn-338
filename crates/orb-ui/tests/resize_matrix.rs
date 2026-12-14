//! The resize matrix (item 5 of the 12/12/2026 queue): the rack fit never
//! cuts the panel — the RBR 707's ORG sliders included — at small, medium
//! and large window sizes, in every skin, at any pixel density. The fit
//! is uniform (one scale, no deformation), the panel stays inside the
//! area with the desk margin ([`PANEL_MARGIN`]) around it, and the exact
//! fit (the plugin's) clamps its snapped origin inside the area, so an
//! exact-fit height cannot push the bottom row past the edge (the
//! vertical fit that cut the 707's sliders on the desktop).
//!
//! Parity, declared: the standalone, the web page and the Live PA fit
//! with [`View::fit_size_margined`]; the plugin (rack and singles) fits
//! the host window's area (`embed::panel_area`: 16 points of desk left
//! and right, flush under the menu bar and at the bottom by the exact-fit
//! contract) with [`View::fit_size`]'s no-cut clamp; while the status
//! line shows, every product's fit area ends `STATUS_H` above the
//! window's bottom (`app::rack_areas` — the plugin's flush area shrinks
//! by the strip too, so the bar never covers the 707's bottom row);
//! the focus mode keeps its larger `FOCUS_MARGIN`. The Classic keeps its original
//! identity: no 707 row at all (Elton 12/12 20:54); the Classic Modern
//! wears the compact narrow 707 strip inside the rack, the Modern the
//! wide row, and the Live PA the compact strip under its Classic rack
//! (the same controls in all three).

use std::path::Path;
use std::sync::Arc;

use eframe::egui::{self, Pos2, RawInput, Rect, Vec2};
use orb_engine::tables::Tables;
use orb_ui::app::{App, PANEL_MARGIN, STATUS_H, View, rack_areas};
use orb_ui::embed::{Embed, MARGIN_X, SongView, window_height};
use orb_ui::link::Link;
use orb_ui::settings::Settings;
use orb_ui::skin::Skin;

/// Small, medium and large windows, portrait and landscape, the phone
/// sizes of the usability review and the desktop ones (points).
const SIZES: [(f32, f32); 10] = [
    (390.0, 844.0),   // phone portrait
    (844.0, 390.0),   // phone landscape
    (536.0, 485.0),   // the smallest main window
    (624.0, 762.0),   // the native panel under the menu bar
    (800.0, 600.0),   // small desktop
    (1024.0, 768.0),  // medium desktop
    (1280.0, 800.0),  // the review's desktop
    (1600.0, 1000.0), // large desktop
    (1920.0, 1080.0), // full HD
    (2560.0, 1440.0), // larger still
];

fn skins() -> [(&'static str, std::sync::Arc<dyn Skin>); 3] {
    [
        ("modern", orb_ui::skin::svg::modern()),
        ("classic", orb_ui::skin::svg::classic()),
        ("classic-modern", orb_ui::skin::svg::classic_modern()),
    ]
}

/// The margined rack fit: the whole panel inside the window with the desk
/// margin on every side, one uniform scale, and every 707 control — the
/// ORG sliders with their handles' overhang included — inside too.
#[test]
fn the_resize_matrix_fits_with_margin_and_never_cuts() {
    for (name, skin) in skins() {
        let layout = skin.layout();
        let sliders: Vec<_> = layout
            .controls
            .iter()
            .filter(|c| c.kind == "slider")
            .collect();
        // the Classic has no 707 (original identity); the others carry
        // the 12 ORG sliders
        let want = if name == "classic" { 0 } else { 12 };
        assert_eq!(sliders.len(), want, "{name}: the 707's ORG sliders");
        for (w, h) in SIZES {
            for ppp in [1.0, 1.5, 2.0] {
                let avail = Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h));
                let view = View::fit_size_margined(avail, ppp, layout.size);
                let panel = view.rect(0.0, 0.0, layout.size.x, layout.size.y);
                let ctx = format!("{name} {w}x{h} ppp {ppp}: panel {panel:?}");
                // uniform: the panel keeps the skin's aspect exactly
                let aspect = panel.width() / panel.height();
                assert!(
                    (aspect - layout.size.x / layout.size.y).abs() < 1e-5,
                    "{ctx} deformed"
                );
                // inside, with the desk margin (the snap may eat half a
                // physical pixel of it, never more)
                let margin = PANEL_MARGIN - 0.5 / ppp - 0.01;
                assert!(panel.min.x >= margin, "{ctx} left margin");
                assert!(panel.min.y >= margin, "{ctx} top margin");
                assert!(panel.max.x <= w - margin, "{ctx} right margin");
                assert!(panel.max.y <= h - margin, "{ctx} bottom margin");
                // the 707's sliders, handles overhanging the track by 2
                // skin units a side, whole inside the window
                for c in &sliders {
                    let r = view.rect(c.x - 2.0, c.y, c.w + 4.0, c.h);
                    assert!(
                        avail.contains_rect(r),
                        "{ctx}: slider {} cut at {r:?}",
                        c.id
                    );
                }
                // and every control of the rack, not only the 707's
                for c in &layout.controls {
                    let r = view.rect(c.x, c.y, c.w, c.h);
                    assert!(avail.contains_rect(r), "{ctx}: {} cut at {r:?}", c.id);
                }
            }
        }
    }
}

/// The exact fit's no-cut clamp, swept over odd sizes: the snapped origin
/// never pushes the panel past any edge (the regression: at exact-fit
/// heights the bottom row — the 707 and its sliders — went up to half a
/// point past the bottom).
#[test]
fn the_exact_fit_never_cuts_at_any_size() {
    for (name, skin) in skins() {
        let size = skin.layout().size;
        for w in (300..=1700).step_by(37) {
            for h in (300..=1300).step_by(29) {
                for ppp in [1.0, 2.0] {
                    let avail = Rect::from_min_size(Pos2::ZERO, Vec2::new(w as f32, h as f32));
                    let view = View::fit_size(avail, ppp, size);
                    let panel = view.rect(0.0, 0.0, size.x, size.y);
                    // a hundredth of a point of float dust is not a cut;
                    // the snap used to push half a point past the edge
                    assert!(
                        avail.expand(0.01).contains_rect(panel),
                        "{name} {w}x{h} ppp {ppp}: panel {panel:?} cut"
                    );
                }
            }
        }
    }
}

/// The Classic keeps its original identity (624 x 510, no 707 row, no
/// sampler control); the Classic Modern's declared compact strip carries
/// the same 707 controls as the Modern's wide row, on the narrow plate
/// inside the rack.
#[test]
fn the_classic_has_no_707_and_the_compact_strip_keeps_the_controls() {
    let modern = orb_ui::skin::svg::modern();
    let classic = orb_ui::skin::svg::classic();
    let classic_modern = orb_ui::skin::svg::classic_modern();
    assert_eq!(classic.layout().size, Vec2::new(624.0, 510.0));
    assert!(
        classic
            .layout()
            .controls
            .iter()
            .all(|c| !c.id.starts_with("ondamoler.")
                && !c.id.starts_with("pattern_s3m.")
                && !c.id.starts_with("mixs3m."))
    );
    let ids = |skin: &dyn Skin| {
        let mut v: Vec<String> = skin
            .layout()
            .controls
            .iter()
            .filter(|c| c.section == "ondamoler")
            .map(|c| c.id.clone())
            .collect();
        v.sort();
        v
    };
    assert_eq!(ids(&*classic_modern), ids(&*modern));
    // the 707 is the last row, below the 909, in both skins (Elton
    // 13/12 17:35), and its step strip — the beat buttons' hit area —
    // covers step1..step16 in both: the Classic Modern strip was missing,
    // so its steps drew but never took a click
    for skin in [&*modern, &*classic_modern] {
        let layout = skin.layout();
        let top = |section: &str| {
            layout
                .controls
                .iter()
                .filter(|c| c.section == section)
                .map(|c| c.y)
                .fold(f32::INFINITY, f32::min)
        };
        assert!(top("tb303_1") < top("tb303_2"));
        assert!(top("tb303_2") < top("tr808"));
        assert!(top("tr808") < top("tr909"));
        assert!(top("tr909") < top("ondamoler"), "707 below the 909");
        let strip = layout
            .strips
            .iter()
            .find(|s| s.section == "ondamoler")
            .expect("the 707 step strip");
        for n in 1..=16 {
            let step = layout
                .control(&format!("ondamoler.step{n}"))
                .expect("707 step");
            assert!(
                strip.x <= step.x
                    && step.x + step.w <= strip.x + strip.w
                    && strip.y <= step.y
                    && step.y + step.h <= strip.y + strip.h,
                "step{n} inside the strip"
            );
        }
    }
    // compact: every 707 control ends before the MIX/FX columns (x 456)
    for c in classic_modern
        .layout()
        .controls
        .iter()
        .filter(|c| c.section == "ondamoler")
    {
        assert!(c.x + c.w <= 456.0, "{} past the strip", c.id);
    }
    // the Live PA strip's skin: the Modern sampler row alone, same ids
    let strip = modern.focused(4).expect("the sampler row focuses");
    assert_eq!(ids(&*strip), ids(&*modern));
}

/// The plugin with the status line showing: the exact-fit area shrinks
/// by `STATUS_H`, so the 22-point bar at the window's bottom never
/// covers the bottom row (the 707's steps and buttons — the area is
/// flush at the bottom, `MARGIN_Y` 0, so there is no desk margin for
/// the bar to overlay). Without the line the exact fit stands.
#[test]
fn the_plugin_status_line_reserves_its_strip_and_covers_nothing() {
    for (name, skin) in skins() {
        let layout = skin.layout();
        for w in [536.0, 656.0, 701.0, 800.0, 1280.0, 1600.0] {
            // the host window at the panel's exact fit for this width
            let win = Rect::from_min_size(Pos2::ZERO, Vec2::new(w, window_height(w)));
            let bar_top = win.max.y - STATUS_H;
            for ppp in [1.0, 1.5, 2.0] {
                let ctx = format!("{name} plugin {w}x{} ppp {ppp}", win.height());
                // no status: the exact fit, flush at the bottom
                let (_, area) = rack_areas(win, true, true, false);
                assert_eq!(area, orb_ui::embed::panel_area(win), "{ctx}");
                assert_eq!(area.max.y, win.max.y, "{ctx}: flush without status");
                assert_eq!(area.min.x, MARGIN_X, "{ctx}");
                // status showing: the fit area ends where the bar begins
                let (avail, area) = rack_areas(win, true, true, true);
                assert_eq!(area.max.y, bar_top, "{ctx}: strip reserved");
                assert_eq!(avail.max.y, bar_top, "{ctx}: desk above the bar");
                let view = View::fit_size(area, ppp, layout.size);
                let panel = view.rect(0.0, 0.0, layout.size.x, layout.size.y);
                assert!(
                    panel.max.y <= bar_top + 0.01,
                    "{ctx}: panel {panel:?} under the status bar (top {bar_top})"
                );
                assert!(area.expand(0.01).contains_rect(panel), "{ctx}: cut");
                // every control whole above the bar — the 707's bottom
                // row (steps, buttons, ORG sliders with overhang) included
                for c in &layout.controls {
                    let r = view.rect(c.x, c.y, c.w, c.h);
                    assert!(
                        r.max.y <= bar_top + 0.01,
                        "{ctx}: {} covered by the status bar at {r:?}",
                        c.id
                    );
                }
                for c in layout.controls.iter().filter(|c| c.kind == "slider") {
                    let r = view.rect(c.x - 2.0, c.y, c.w + 4.0, c.h);
                    assert!(r.max.y <= bar_top + 0.01, "{ctx}: slider {} covered", c.id);
                }
            }
        }
    }
    // the standalone reserves the same strip (menu bar above, bar below)
    let win = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0));
    let (avail, area) = rack_areas(win, true, false, true);
    assert_eq!(avail.max.y, 800.0 - STATUS_H);
    assert_eq!(area, avail);
}

/// A plugin whose live MIDI output is already on when the editor opens:
/// its status line is pending before the first frame.
struct LiveOut;

impl Embed for LiveOut {
    fn revision(&self) -> u64 {
        0
    }
    fn view(&mut self) -> SongView {
        SongView {
            song: None,
            kit: None,
            kits: [None, None],
            patterns: [
                vec![0; 32 * 98],
                vec![0; 32 * 98],
                vec![0; 32 * 194],
                vec![0; 32 * 194],
            ],
            snapshot: Default::default(),
        }
    }
    fn load_song(&mut self, _: Option<Vec<u8>>) -> Result<(), String> {
        Ok(())
    }
    fn set_mod(&mut self, _: Option<&Path>) -> Result<(), String> {
        Ok(())
    }
    fn midi_out_status(&self) -> Option<String> {
        Some("Enviar notas: ligado".into())
    }
}

/// The transition frame: the plugin's status line is pending before the
/// editor's first frame, so that frame's fit must already reserve the
/// strip — reading the status only at the end of the frame fit the panel
/// flush and the bar covered the 707's bottom row for that frame. The
/// panel's own rectangle (the seam the backdrop paints under the unit)
/// in the first frame's shapes must end where the bar begins.
#[test]
fn the_plugins_first_frame_reserves_the_pending_status_strip() {
    let ctx = egui::Context::default();
    egui_extras::install_image_loaders(&ctx);
    let (link, _audio) = Link::new(Arc::new(Tables::new()), None);
    let mut app = App::embedded(Box::new(LiveOut), link, Settings::default());
    assert_eq!(app.status, None, "the line is pending, not yet read");
    let w = 656.0;
    let win = Rect::from_min_size(Pos2::ZERO, Vec2::new(w, window_height(w)));
    let bar_top = win.max.y - STATUS_H;
    // the first frame, no input
    let input = RawInput {
        screen_rect: Some(win),
        time: Some(0.016),
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| app.show(ui));
    out.textures_delta.clear();
    assert_eq!(app.status.as_deref(), Some("Enviar notas: ligado"));
    fn rects(shape: &egui::Shape, into: &mut Vec<(Rect, egui::Color32)>) {
        match shape {
            egui::Shape::Rect(r) => into.push((r.rect, r.fill)),
            egui::Shape::Vec(v) => v.iter().for_each(|s| rects(s, into)),
            _ => {}
        }
    }
    let mut painted = vec![];
    for clipped in &out.shapes {
        rects(&clipped.shape, &mut painted);
    }
    // the bar itself, at the window's bottom
    let bar = egui::Color32::from_rgb(0x1f, 0x2d, 0x24);
    assert!(
        painted
            .iter()
            .any(|(r, fill)| *fill == bar && r.max.y == win.max.y && r.min.y == bar_top),
        "the status bar at the bottom: {painted:?}"
    );
    // the unit's seam rectangle: the whole panel, ending at the bar
    let unit = painted
        .iter()
        .filter(|(r, fill)| *fill == orb_ui::backdrop::SEAM && r.height() > 600.0)
        .map(|(r, _)| *r)
        .next()
        .expect("the panel's seam rectangle in the first frame");
    assert!(
        unit.max.y <= bar_top + 0.01,
        "first frame: panel {unit:?} under the status bar (top {bar_top})"
    );
    // and it is the reserved fit, not a smaller one: flush under the menu
    let (_, area) = rack_areas(win, true, true, true);
    let layout = orb_ui::skin::svg::modern().layout().clone();
    let view = View::fit_size(area, 1.0, layout.size);
    assert_eq!(unit, view.rect(0.0, 0.0, layout.size.x, layout.size.y));
}

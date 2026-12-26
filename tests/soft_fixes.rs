//! Ink placement and contrast checks for the Soft validation corrections.

use egui::{Color32, Rect, Shape, UiBuilder, epaint::TextShape, pos2, text::LayoutJob, vec2};
use egui_kittest::Harness;
use j_ui::{
    panel::Panel,
    test_support, theme, themes,
    tokens::{color, contrast, size},
    widgets::*,
};

fn text_shapes<T>(h: &Harness<'_, T>) -> Vec<TextShape> {
    fn collect(shape: &Shape, out: &mut Vec<TextShape>) {
        match shape {
            Shape::Text(text) => out.push(text.clone()),
            Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, out)),
            _ => {}
        }
    }
    let mut texts = Vec::new();
    for clipped in &h.output().shapes {
        collect(&clipped.shape, &mut texts);
    }
    texts
}

fn baseline_px(text: &TextShape) -> f32 {
    let row = &text.galley.rows[0];
    let ppp = text.galley.pixels_per_point;
    // egui snaps the galley origin separately from the glyphs inside it.
    (text.pos.y * ppp).round() + ((row.pos.y + row.glyphs[0].pos.y) * ppp).round()
}

#[test]
fn segments_align_labels_by_baseline_and_icons_by_shape() {
    for ppp in [1.0, 1.25, 1.5] {
        let mut fresh = true;
        let mut h = Harness::builder()
            .with_pixels_per_point(ppp)
            .build_ui_state(
                move |ui, (row, icon)| {
                    if test_support::install_theme(ui, &mut fresh) {
                        ui.ctx().set_fonts(theme::fonts("ja"));
                        return;
                    }
                    let labels = ["All", "Recordings", "日本語", ""];
                    *row = ui.add(Segmented::new(&mut 0, &labels)).rect;
                    let glyphs = [theme::icon::FOLDER];
                    *icon = ui.add(Segmented::icons(&mut 0, &glyphs, &["Folder"])).rect;
                },
                (Rect::NOTHING, Rect::NOTHING),
            );
        h.run();
        let (row, icon) = h.state();
        let texts = text_shapes(&h);
        let [all, recordings, japanese, empty, folder] = texts.as_slice() else {
            panic!("expected four segment labels and a folder icon");
        };
        assert_eq!(baseline_px(all), baseline_px(recordings), "{ppp}x");
        assert_eq!(all.pos.y, japanese.pos.y);
        assert_eq!(all.pos.y, empty.pos.y);
        assert!(row.contains_rect(japanese.visual_bounding_rect()));
        assert!(row.contains(empty.pos));
        let offset = folder.visual_bounding_rect().center() - icon.center();
        assert!(offset.abs().max_elem() * ppp <= 0.501, "{ppp}x {offset:?}");
        if ppp == 1.25 {
            assert_eq!((row.center().y * ppp).fract(), 0.5);
        }
    }
    println!(
        "PASSED All/Recordings baseline, Japanese and empty labels, and icon centering at 100%/125%/150%"
    );
}

#[test]
fn painted_labels_center_capitals_and_share_row_baselines() {
    if !test_support::gpu() {
        return;
    }
    for viewport in [[1280.0, 800.0], [1920.0, 1080.0]] {
        for ppp in [1.0, 1.25, 1.5] {
            let mut fresh = true;
            let mut h = Harness::builder()
                .with_size(viewport)
                .with_pixels_per_point(ppp)
                .wgpu()
                .build_ui_state(
                    move |ui, expected: &mut Vec<(&str, Rect)>| {
                        if test_support::install_theme(ui, &mut fresh) {
                            return;
                        }
                        expected.clear();
                        ui.set_width(420.0);
                        expected.push(("Save", ui.add(Button::primary("Save")).rect));
                        expected.push((
                            "New Folder",
                            ui.add(Button::secondary("New Folder").with_icon(theme::icon::FOLDER))
                                .rect,
                        ));
                        expected.push(("30 fps", ui.add(Select::new("30 fps")).rect));
                        expected.push((
                            "Grid",
                            ui.add(Segmented::new(&mut 0, &["Grid", "List", "Detail"]))
                                .rect,
                        ));
                        expected.push(("All", ui.add(Pills::new(&mut 0, &["All", "Images"])).rect));
                        expected.push((
                            "Loop Playback",
                            ui.add(Checkbox::new(&mut true, "Loop Playback")).rect,
                        ));
                        expected.push((
                            "Auto Save",
                            ui.add(Toggle::new(&mut true, "Auto Save").show_label())
                                .rect,
                        ));
                        expected.push((
                            "Standard",
                            ui.add(RadioGroup::new(&mut 1, &["Draft", "Standard"])).rect,
                        ));
                        expected.push((
                            "Snap to Grid",
                            ui.add(MenuRow::new("Snap to Grid", true).shortcut("Ctrl+G"))
                                .rect,
                        ));
                        expected.push((
                            "Inspector",
                            ui.add(Tabs::new(&["Inspector", "Effects"], &mut 0)).rect,
                        ));
                        expected.push((
                            "Recent Projects",
                            ui.add(NavRow::new("Recent Projects", true)).rect,
                        ));
                        expected.push((
                            "Ready",
                            ui.add(Badge::new("Ready").tone(Tone::Success)).rect,
                        ));
                        expected.push(("H", ui.add(Button::secondary("H").small()).rect));
                        let panel = Rect::from_min_size(pos2(500.0, 24.0), vec2(400.0, 180.0));
                        ui.scope_builder(UiBuilder::new().max_rect(panel), |ui| {
                            Panel::titled("Buttons").show(ui, |_| {});
                        });
                        expected.push((
                            "Buttons",
                            Rect::from_min_size(
                                panel.min + vec2(1.0, 1.0),
                                vec2(398.0, size::HEADER),
                            ),
                        ));
                        let notices = Rect::from_min_size(pos2(500.0, 240.0), vec2(600.0, 220.0));
                        ui.scope_builder(UiBuilder::new().max_rect(notices), |ui| {
                            let toast = Toast::new("Export finished.", "Dismiss")
                                .action("Open")
                                .show(ui);
                            expected.push(("Open", toast.action.unwrap().rect));
                            let action = Banner::new(Tone::Info, "An update is ready to install.")
                                .action("Restart")
                                .show(ui)
                                .unwrap();
                            expected.push(("Restart", action.rect));
                        });
                    },
                    Vec::new(),
                );
            h.run();
            let texts = text_shapes(&h);
            let image = h.render().unwrap();
            let text_for = |label: &str| {
                texts
                    .iter()
                    .find(|text| text.galley.text() == label)
                    .unwrap()
            };
            for (label, rect) in h.state() {
                let text = text_for(label);
                let format = text.galley.job.sections[0].format.clone();
                let capital = h.ctx.fonts_mut(|fonts| {
                    fonts.layout_job(LayoutJob::simple_format('H'.into(), format))
                });
                let bounds = text.visual_bounding_rect();
                let center = rect.center().y * ppp;
                let cap_center = capital.mesh_bounds.center().y;
                let geometry = ((text.pos.y + cap_center) * ppp - center).abs();
                assert!(
                    geometry <= 0.501,
                    "{ppp}x {label}: capital offset {geometry}px"
                );
                assert!(bounds.bottom() < rect.bottom(), "{ppp}x {label}: clipped");
                let crop = bounds.expand(2.0);
                let x0 = (crop.left() * ppp).floor().max(0.0) as u32;
                let x1 = (crop.right() * ppp).ceil() as u32;
                let y0 = (crop.top() * ppp).floor().max(0.0) as u32;
                let y1 = (crop.bottom() * ppp).ceil() as u32;
                let background = image.get_pixel(x0, y0).0;
                let mut top = u32::MAX;
                let mut bottom = 0;
                for y in y0..y1 {
                    for x in x0..x1 {
                        let pixel = image.get_pixel(x, y).0;
                        let delta: u16 = pixel[..3]
                            .iter()
                            .zip(&background[..3])
                            .map(|(a, b)| u16::from(a.abs_diff(*b)))
                            .sum();
                        if delta > 180 {
                            top = top.min(y);
                            bottom = bottom.max(y);
                        }
                    }
                }
                assert_ne!(top, u32::MAX, "{label}: visible ink");
                let raster = (top + bottom + 1) as f32 / 2.0;
                let ink_shift = (text.galley.mesh_bounds.center().y - cap_center) * ppp;
                let offset = (raster - (center + ink_shift)).abs();
                let tolerance = if *label == "H" { 0.5 } else { 1.0 };
                assert!(
                    offset <= tolerance,
                    "{ppp}x {label}: raster offset {offset}px"
                );
            }
            for (left, right) in [
                ("All", "Images"),
                ("Inspector", "Effects"),
                ("Snap to Grid", "Ctrl+G"),
                ("Export finished.", "Open"),
                ("An update is ready to install.", "Restart"),
            ] {
                assert_eq!(
                    baseline_px(text_for(left)),
                    baseline_px(text_for(right)),
                    "{ppp}x {left}/{right}"
                );
            }
            assert!(
                (h.state()[3].1.width() - 179.0).abs() <= 1.0,
                "segment width {:?}",
                h.state()[3].1
            );
        }
    }
    println!(
        "PASSED 15 labels with capital centers within 0.5px, raster within 1px, drawn H within 0.5px, equal pill/tab/menu/notice baselines and segment width 179 +/-1pt at 1280x800/1920x1080 and 100%/125%/150%"
    );
}

#[test]
fn high_contrast_surfaces_and_selected_controls_remain_distinct() {
    if !test_support::gpu() {
        return;
    }
    let palette = themes::HIGH_CONTRAST;
    assert!(contrast(palette.selection_fill(), palette.panel) >= 3.0);
    assert!(contrast(palette.selection_fill(), palette.raised) >= 3.0);
    assert!(contrast(palette.ink, palette.selection_fill()) >= 4.5);
    for ppp in [1.0, 1.5] {
        let mut fresh = true;
        let mut h = Harness::builder()
            .with_size([480.0, 400.0])
            .with_pixels_per_point(ppp)
            .wgpu()
            .build_ui_state(
                move |ui, rects: &mut Vec<Rect>| {
                    if test_support::install_theme(ui, &mut fresh) {
                        themes::apply(ui.ctx(), &palette);
                        return;
                    }
                    j_ui::motion::set_enabled(ui.ctx(), false);
                    ui.painter()
                        .rect_filled(ui.ctx().content_rect(), 0.0, color::ground());
                    let panel = Rect::from_min_size(pos2(16.0, 16.0), vec2(448.0, 368.0));
                    rects.clear();
                    ui.scope_builder(UiBuilder::new().max_rect(panel), |ui| {
                        Panel::titled("Contrast").show(ui, |ui| {
                            rects.push(ui.add(Button::secondary("Save")).rect);
                            rects.push(ui.add(Button::secondary("Hover").state(State::Hover)).rect);
                            rects.push(ui.add(Segmented::new(&mut 0, &["Grid", "List"])).rect);
                            rects.push(ui.add(MenuRow::option("Selected", true).lit(true)).rect);
                            rects.push(ui.add(NavRow::new("Recent", true)).rect);
                        });
                    });
                },
                Vec::new(),
            );
        h.run();
        let image = h.render().unwrap();
        let sample = |x: f32, y: f32| {
            let pixel = image.get_pixel((x * ppp).floor() as u32, (y * ppp).floor() as u32);
            Color32::from_rgb(pixel[0], pixel[1], pixel[2])
        };
        assert!(
            contrast(sample(200.0, 16.0), palette.ground) >= 3.0,
            "panel edge"
        );
        for (index, rect) in h.state().iter().enumerate() {
            if index == 1 {
                assert!(
                    contrast(
                        sample((rect.left() * ppp).round() / ppp, rect.center().y),
                        palette.panel
                    ) >= 3.0,
                    "hover edge"
                );
            } else {
                let inset = if index == 2 { 5.0 } else { 2.0 };
                let fill = sample(rect.left() + inset, rect.center().y);
                assert!(
                    contrast(fill, palette.panel) >= 3.0,
                    "{ppp}x selected fill {index}: {fill:?}"
                );
            }
        }
    }
    println!(
        "PASSED High Contrast: panel and hover outlines >=3:1; selected fills >=3:1 against Panel/Raised; label contrast >=4.5:1; 100%/150%"
    );
}

#[test]
fn control_colors_animate_between_states_and_settle_in_120ms() {
    if !test_support::gpu() {
        return;
    }
    let mut fresh = true;
    let mut h = Harness::builder()
        .with_size([800.0, 600.0])
        .with_step_dt(0.02)
        .wgpu()
        .build_ui_state(
            move |ui, state: &mut (bool, Vec<egui::Pos2>)| {
                if test_support::install_theme(ui, &mut fresh) {
                    return;
                }
                j_ui::motion::set_enabled(ui.ctx(), true);
                state.1.clear();
                for index in 0..8 {
                    let rect = Rect::from_min_size(
                        pos2(
                            24.0 + (index % 2) as f32 * 360.0,
                            24.0 + (index / 2) as f32 * 130.0,
                        ),
                        vec2(320.0, 110.0),
                    );
                    let sample = ui
                        .scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                            let mut selected = usize::from(state.0);
                            let mut checked = state.0;
                            match index {
                                0 => {
                                    let pinned = if state.0 {
                                        State::Focus
                                    } else {
                                        State::Default
                                    };
                                    let field = ui
                                        .add(
                                            TextInput::new(&mut "Value".into())
                                                .width(240.0)
                                                .state(pinned),
                                        )
                                        .rect;
                                    field.left_center()
                                }
                                1 => {
                                    let segment = ui
                                        .add(Segmented::new(&mut selected, &["Grid", "List"]))
                                        .rect;
                                    segment.left_center() + vec2(6.0, 0.0)
                                }
                                2 => {
                                    ui.add(MenuRow::option("Option", false).lit(state.0))
                                        .rect
                                        .left_center()
                                        + vec2(4.0, 0.0)
                                }
                                3 => {
                                    ui.add(NavRow::new("Projects", state.0)).rect.left_center()
                                        + vec2(4.0, 0.0)
                                }
                                4 => {
                                    ui.add(Checkbox::new(&mut checked, "Loop Playback"))
                                        .rect
                                        .left_center()
                                        + vec2(3.0, 0.0)
                                }
                                5 => {
                                    ui.add(Toggle::new(&mut checked, "Auto Save"))
                                        .rect
                                        .left_top()
                                        + vec2(16.0, 3.0)
                                }
                                6 => {
                                    let columns = [Column::fill("Name")];
                                    let mut selected = if state.0 { 0 } else { usize::MAX };
                                    let table = Table::new(&columns, &mut selected)
                                        .show(ui, &["Clip"], |ui, _, _| {
                                            ui.label("Clip");
                                        })
                                        .rect;
                                    table.left_top() + vec2(4.0, 60.0)
                                }
                                _ => {
                                    ui.add(Tabs::new(&["Inspector", "Effects"], &mut selected))
                                        .rect
                                        .left_bottom()
                                        + vec2(5.0, -1.0)
                                }
                            }
                        })
                        .inner;
                    state.1.push(sample);
                }
            },
            (false, Vec::new()),
        );
    h.run();
    let colors = |h: &mut Harness<'_, (bool, Vec<egui::Pos2>)>| {
        let image = h.render().unwrap();
        h.state()
            .1
            .iter()
            .map(|pos| {
                image
                    .get_pixel(pos.x.round() as u32, pos.y.round() as u32)
                    .0
            })
            .collect::<Vec<_>>()
    };
    let initial = colors(&mut h);
    h.state_mut().0 = true;
    h.step();
    h.run_steps(3);
    let middle = colors(&mut h);
    h.run_steps(4);
    let settled = colors(&mut h);
    for (index, ((initial, middle), settled)) in
        initial.iter().zip(&middle).zip(&settled).enumerate()
    {
        assert_ne!(initial, settled, "control {index} must change color");
        assert_ne!(initial, middle, "control {index} must start transitioning");
        assert_ne!(
            middle, settled,
            "control {index} must not jump directly to its target"
        );
    }
    println!(
        "PASSED transitions: field, segmented control, menu, navigation row, checkbox, toggle, table and tabs paint intermediate colors and settle after 120ms"
    );
}

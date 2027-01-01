//! Graph controls in the native right-hand dock.

use super::graph_style::{FontFace, GraphStyle, LegendDirection, LegendPosition, TextDetails, TitlePosition};
use super::{panel_caption, request_graph_apply, selected_linked_panel};
use vectorcraft_doc::Unit;

const FONT_SIZE_PRESETS_PT: &[f64] = &[6.0, 8.0, 9.0, 10.0, 11.0, 12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 28.0, 36.0, 48.0, 72.0];
const LINE_WIDTH_PRESETS_PT: &[f64] = &[0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 4.0, 5.0];
const GRID_WIDTH_PRESETS_PT: &[f64] = &[0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0];

fn point_value_control(ui: &mut egui::Ui, id: &str, label: &str, value: &mut Option<f64>, min: f64, presets: &[f64]) -> bool {
    let before = *value;
    match crate::widgets::spin_field_named_fixed_step(
        ui,
        ("graph-point-value", id),
        Some(label),
        *value,
        Some("R default"),
        Unit::Points,
        92.0,
        1.0,
        min,
        presets,
    ) {
        Some(crate::widgets::SpinPick::Value(next)) if next.is_finite() => *value = Some(next),
        Some(crate::widgets::SpinPick::Auto) => *value = None,
        _ => {}
    }
    *value != before
}

fn millimeter_value_control(ui: &mut egui::Ui, id: &str, label: &str, value: &mut Option<f64>, min_mm: f64, presets_pt: &[f64]) -> bool {
    // Preserve stored ggplot linewidth values. grid draws each line unit at 1/96 inch.
    const PT_PER_WIDTH: f64 = (72.27 / 25.4) * 72.0 / 96.0;
    let mut value_pt = value.map(|width| width * PT_PER_WIDTH);
    let before = *value;
    if point_value_control(ui, id, label, &mut value_pt, min_mm * PT_PER_WIDTH, presets_pt) {
        *value = value_pt.map(|pt| pt / PT_PER_WIDTH);
    }
    *value != before
}

fn number_row(ui: &mut egui::Ui, label: &str, value: &mut Option<f64>, suggested: f64, suffix: &str, range: std::ops::RangeInclusive<f64>) -> bool {
    ui.horizontal(|ui| {
        let mut committed = false;
        let label_response = ui.add_sized([ui.available_width().min(130.0), 19.0], egui::Label::new(label));
        let mut enabled = value.is_some();
        if ui.checkbox(&mut enabled, "").on_hover_text("Use a panel override; uncheck for the R plot default").changed() {
            *value = enabled.then_some(suggested);
            committed = true;
        }
        if let Some(number) = value {
            let response = ui
                .add(egui::DragValue::new(number).range(range).speed(0.2).suffix(suffix).update_while_editing(false))
                .labelled_by(label_response.id);
            committed |=
                response.lost_focus() || response.drag_stopped() || (response.has_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)));
        } else {
            ui.weak("R default");
        }
        committed
    })
    .inner
}

fn visibility_row(ui: &mut egui::Ui, label: &str, value: &mut Option<bool>) -> bool {
    let before = *value;
    ui.horizontal(|ui| {
        let label_response = ui.add_sized([ui.available_width().min(142.0), 19.0], egui::Label::new(label));
        egui::ComboBox::from_id_salt(("graph-visibility", label))
            .selected_text(match value {
                None => "R default",
                Some(true) => "Show",
                Some(false) => "Hide",
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(value, None, "R default");
                ui.selectable_value(value, Some(true), "Show");
                ui.selectable_value(value, Some(false), "Hide");
            })
            .response
            .labelled_by(label_response.id);
    });
    *value != before
}

fn string_row(ui: &mut egui::Ui, label: &str, value: &mut Option<String>, suggested: &str) -> bool {
    ui.horizontal(|ui| {
        let mut committed = false;
        ui.label(label);
        let mut enabled = value.is_some();
        if ui.checkbox(&mut enabled, "").on_hover_text("Use a custom value; uncheck to inherit from R").changed() {
            *value = enabled.then(|| suggested.to_owned());
            committed = true;
        }
        if let Some(value) = value {
            let response = ui.add_sized([ui.available_width().max(60.0), 20.0], egui::TextEdit::singleline(value));
            committed |= response.lost_focus() || (response.has_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)));
        } else {
            ui.weak("R default");
        }
        committed
    })
    .inner
}

fn face_control(ui: &mut egui::Ui, id: &str, label: &str, labelled_by: egui::Id, value: &mut Option<FontFace>) -> bool {
    let before = *value;
    let width = ui.available_width().clamp(64.0, 76.0);
    egui::ComboBox::from_id_salt(("graph-face", id))
        .width(width)
        .selected_text(value.map_or("R default", FontFace::label))
        .show_ui(ui, |ui| {
            ui.selectable_value(value, None, "R default");
            for face in FontFace::ALL {
                ui.selectable_value(value, Some(face), face.label());
            }
        })
        .response
        .labelled_by(labelled_by)
        .accessible_name(format!("{label} font face"))
        .on_hover_text(format!("{label} font face"));
    *value != before
}

fn margins_row(ui: &mut egui::Ui, label: &str, value: &mut Option<[f64; 4]>) -> bool {
    let mut committed = false;
    let mut enabled = value.is_some();
    if ui.checkbox(&mut enabled, label).on_hover_text("Top, right, bottom, left in millimeters; uncheck to inherit from R").changed() {
        *value = enabled.then_some([5.0; 4]);
        committed = true;
    }
    if let Some(margins) = value {
        for (index, side) in ["Top", "Right", "Bottom", "Left"].into_iter().enumerate() {
            ui.horizontal_wrapped(|ui| {
                ui.label(side);
                let response =
                    ui.add(egui::DragValue::new(&mut margins[index]).range(-100.0..=100.0).speed(0.2).suffix(" mm").update_while_editing(false));
                committed |= response.lost_focus()
                    || response.drag_stopped()
                    || (response.has_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)));
            });
        }
    } else {
        ui.weak("R default");
    }
    committed
}

fn justification_row(ui: &mut egui::Ui, value: &mut Option<[f64; 2]>) -> bool {
    let mut committed = false;
    let mut enabled = value.is_some();
    if ui.checkbox(&mut enabled, "Legend justification").on_hover_text("Override both X and Y; uncheck to inherit both from R").changed() {
        *value = enabled.then_some([0.5, 0.5]);
        committed = true;
    }
    if let Some(values) = value {
        for (index, axis) in ["X", "Y"].into_iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(axis);
                let response = ui.add(egui::DragValue::new(&mut values[index]).range(0.0..=1.0).speed(0.01).update_while_editing(false));
                committed |= response.lost_focus()
                    || response.drag_stopped()
                    || (response.has_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)));
            });
        }
    }
    committed
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum View {
    Plots,
    Panels,
    Edit,
}

pub(crate) fn show(app: &mut crate::VectorcraftApp, ui: &mut egui::Ui, tall: f32) {
    if !app.scientific.enabled {
        ui.label("The Graph Inspector is available in the R workspace.");
        return;
    }
    let document_uid = app.session.active().map(|doc| doc.uid).unwrap_or_default();
    let linked_count = app.scientific.linked_panels.iter().filter(|panel| panel.document_uid == document_uid).count();
    let selected = selected_linked_panel(app);
    let tokens = crate::theme::Tokens::get(ui.ctx());
    let top = ui.cursor().top();
    let mut view = app.scientific.graph_view;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let width = ((ui.available_width() - 6.0) / 3.0).floor();
        for (tab, label, hint) in [
            (View::Plots, format!("Plots  {}", app.scientific.plots.len()), "Add a plot from R to the artboard"),
            (View::Panels, format!("Panels  {linked_count}"), "Manage linked panels in this document"),
            (View::Edit, "Edit plot".to_owned(), "Edit the selected graph"),
        ] {
            let response = super::workspace::tab_button(ui, &label, view == tab, width).on_hover_text(hint);
            if response.clicked() {
                view = tab;
            }
        }
    });
    app.scientific.graph_view = view;
    ui.add_space(4.0);
    if view == View::Plots && (!app.scientific.plots.is_empty() || !app.scientific.graph_filter.is_empty()) {
        super::workspace::search_field(ui, &mut app.scientific.graph_filter, "Find plot by name or type");
        ui.add_space(3.0);
    }
    let mut jump = None;
    if view == View::Edit
        && let Some(panel) = &selected
    {
        let plot = app.scientific.plots.iter().find(|plot| plot.variable == panel.r_variable);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(format!("Panel {}", panel.label)).color(tokens.text_dim));
            ui.add(egui::Label::new(egui::RichText::new(&panel.r_variable).font(crate::theme::semibold(tokens.font_size + 2.0))).truncate())
                .on_hover_text(&panel.r_variable);
        });
        if let Some(plot) = plot {
            ui.horizontal_wrapped(|ui| {
                super::status::show_status_indicator(app, ui);
                panel_caption(ui, format!("{} · {:.1} × {:.1} mm", plot.plot_kind, panel.width_mm, panel.height_mm));
            });
            if plot.plot_kind == "ggplot" {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let width = ((ui.available_width() - 16.0) / 5.0).floor().max(50.0);
                    let axes = if plot.description == "ggvenn::ggvenn" { ("Venn", "Venn diagram") } else { ("Axes", "X axis") };
                    for (label, target) in [("Size", "Transform"), ("Title", "Title"), axes, ("Legend", "Legend"), ("Grid", "Plot")] {
                        if ui
                            .add_sized([width, 25.0], egui::Button::new(label))
                            .accessible_name(format!("Jump to {target}"))
                            .on_hover_text(format!("Go to {target}"))
                            .clicked()
                        {
                            jump = Some(target);
                        }
                    }
                });
            }
        } else {
            ui.colored_label(tokens.warning, "R variable missing · existing artwork retained");
        }
        crate::widgets::divider(ui);
    }
    let height = (tall - (ui.cursor().top() - top)).max(1.0);
    let area = egui::ScrollArea::vertical()
        .id_salt(("graph-body", document_uid, view))
        .max_height(height)
        .min_scrolled_height(height)
        .auto_shrink([false, true]);
    crate::widgets::panel_scroll(ui, area, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        match view {
            View::Plots => super::plot_registry::show_plot_registry(app, ui),
            View::Panels => super::linked_plots::show_linked_panel_entries(app, ui),
            View::Edit if selected.is_none() => {
                panel_caption(ui, "Select an R-linked plot on the artboard to edit its graph settings.");
                if linked_count > 0 {
                    super::linked_plots::show_linked_panel_entries(app, ui);
                } else if ui.button("Browse R plots").clicked() {
                    app.scientific.graph_view = View::Plots;
                }
            }
            View::Edit => show_selected_graph_settings(app, ui, jump),
        }
    });
}

fn section(ui: &mut egui::Ui, title: &str, id: &str, jump: Option<&str>, body: impl FnOnce(&mut egui::Ui)) {
    let tokens = crate::theme::Tokens::get(ui.ctx());
    let target = jump == Some(title);
    let header = egui::CollapsingHeader::new(egui::RichText::new(title).font(crate::theme::semibold(tokens.font_size)).color(tokens.text_strong))
        .id_salt(("graph-component", id))
        .default_open(true)
        .open(target.then_some(true));
    let response = header.show_unindented(ui, body);
    if target {
        response.header_response.scroll_to_me(Some(egui::Align::Min));
    }
}

fn property_popover<R>(ui: &mut egui::Ui, id: &str, label: &str, content: impl FnOnce(&mut egui::Ui) -> R) -> Option<R> {
    property_popover_with_response(ui, id, label, content).0
}

fn property_popover_with_response<R>(
    ui: &mut egui::Ui,
    id: &str,
    label: &str,
    content: impl FnOnce(&mut egui::Ui) -> R,
) -> (Option<R>, egui::Response) {
    let response = ui
        .push_id(("graph-advanced", id), |ui| {
            ui.add(egui::Button::new(label).min_size(egui::vec2(66.0, 22.0))).on_hover_text(format!("More {label} settings"))
        })
        .inner;
    let popup = crate::widgets::popover(&response, response.clicked(), |ui| {
        ui.set_width(ui.ctx().content_rect().width().clamp(180.0, 300.0));
        egui::ScrollArea::vertical().max_height(ui.ctx().content_rect().height().min(480.0)).auto_shrink([false, false]).show(ui, content).inner
    });
    (popup, response)
}

fn basic_visibility(ui: &mut egui::Ui, label: &str, value: &mut Option<bool>) -> bool {
    let shown = *value != Some(false);
    let mut changed = false;
    if crate::widgets::toggle_icon(ui, if shown { "eye" } else { "eye-off" }, shown, 18.0, label) {
        *value = Some(!shown);
        changed = true;
    }
    if value.is_some() && ui.small_button("R").on_hover_text("Use the original R setting").clicked() {
        *value = None;
        changed = true;
    }
    changed
}

struct TextRowSpec<'a> {
    id: &'a str,
    label: &'a str,
    detail_label: &'a str,
    visibility_label: &'a str,
    tick: bool,
    title: bool,
}

fn basic_text_row(ui: &mut egui::Ui, spec: TextRowSpec<'_>, size: &mut Option<f64>, visible: &mut Option<bool>, details: &mut TextDetails) -> bool {
    ui.horizontal_wrapped(|ui| {
        let (popover, label_response) =
            property_popover_with_response(ui, spec.id, spec.label, |ui| advanced_text(ui, spec.detail_label, details, spec.tick, spec.title));
        let mut committed = popover.unwrap_or(false);
        committed |= point_value_control(ui, spec.id, spec.label, size, 0.1, FONT_SIZE_PRESETS_PT);
        committed |= face_control(ui, spec.id, spec.label, label_response.id, &mut details.face);
        committed |= basic_visibility(ui, spec.visibility_label, visible);
        committed
    })
    .inner
}

fn compact_number(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut Option<f64>,
    suggested: f64,
    suffix: &str,
    range: std::ops::RangeInclusive<f64>,
) -> bool {
    let label_response = ui.label(label);
    compact_number_control(ui, value, suggested, suffix, range, Some(label_response.id))
}

fn compact_number_control(
    ui: &mut egui::Ui,
    value: &mut Option<f64>,
    suggested: f64,
    suffix: &str,
    range: std::ops::RangeInclusive<f64>,
    labelled_by: Option<egui::Id>,
) -> bool {
    compact_number_control_with_width(ui, value, suggested, suffix, range, labelled_by, 84.0)
}

fn compact_number_control_with_width(
    ui: &mut egui::Ui,
    value: &mut Option<f64>,
    suggested: f64,
    suffix: &str,
    range: std::ops::RangeInclusive<f64>,
    labelled_by: Option<egui::Id>,
    max_width: f32,
) -> bool {
    let mut committed = false;
    if value.is_none() {
        if ui.button("R default  +").on_hover_text("Set a FigureIDE override").clicked() {
            *value = Some(suggested);
            committed = true;
        }
    } else {
        if let Some(number) = value.as_mut() {
            let mut response = ui.add_sized(
                [ui.available_width().clamp(48.0, max_width), 20.0],
                egui::DragValue::new(number).range(range).speed(0.2).suffix(suffix).update_while_editing(false),
            );
            if let Some(labelled_by) = labelled_by {
                response = response.labelled_by(labelled_by);
            }
            committed |=
                response.lost_focus() || response.drag_stopped() || (response.has_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)));
        }
        if ui.small_button("R").on_hover_text("Use the original R value").clicked() {
            *value = None;
            committed = true;
        }
    }
    committed
}

fn advanced_text(ui: &mut egui::Ui, label: &str, details: &mut TextDetails, tick: bool, title: bool) -> bool {
    let mut committed = false;
    committed |= string_row(ui, &format!("{label} family"), &mut details.family, "sans");
    committed |= string_row(ui, &format!("{label} colour"), &mut details.colour, "#222222");
    if tick {
        committed |= number_row(ui, &format!("{label} angle"), &mut details.angle, 45.0, "°", -360.0..=360.0);
        committed |= number_row(ui, &format!("{label} hjust"), &mut details.hjust, 1.0, "", 0.0..=1.0);
        committed |= number_row(ui, &format!("{label} vjust"), &mut details.vjust, 1.0, "", 0.0..=1.0);
    } else if title {
        committed |= number_row(ui, "Title alignment", &mut details.hjust, 0.5, "", 0.0..=1.0);
    }
    committed
}

fn basic_grid_visibility(ui: &mut egui::Ui, label: &str, x: &mut Option<bool>, y: &mut Option<bool>) -> bool {
    let shown = !(*x == Some(false) && *y == Some(false));
    let mut changed = false;
    if crate::widgets::toggle_icon(ui, if shown { "eye" } else { "eye-off" }, shown, 18.0, label) {
        *x = Some(!shown);
        *y = Some(!shown);
        changed = true;
    }
    if (x.is_some() || y.is_some()) && ui.small_button("R").on_hover_text("Use the original R setting for both directions").clicked() {
        *x = None;
        *y = None;
        changed = true;
    }
    changed
}

fn axis_component(ui: &mut egui::Ui, title: &str, id: &str, style: &mut GraphStyle, x_axis: bool, jump: Option<&str>) -> bool {
    let mut committed = false;
    section(ui, title, id, jump, |ui| {
        if x_axis {
            ui.horizontal_wrapped(|ui| {
                committed |= property_popover(ui, "x-axis-line", "Line", |ui| {
                    let mut changed = string_row(ui, "Axis line colour", &mut style.axis_x_line_colour, "#222222");
                    changed |= visibility_row(ui, "Tick marks", &mut style.axis_x_ticks_visible);
                    changed |= string_row(ui, "Tick colour", &mut style.axis_x_tick_colour, "#222222");
                    changed |= number_row(ui, "Tick width", &mut style.axis_x_tick_width_mm, 0.4, " mm", 0.01..=20.0);
                    changed |= number_row(ui, "Tick length", &mut style.axis_x_tick_length_mm, 1.5, " mm", 0.0..=100.0);
                    changed
                })
                .unwrap_or(false);
                committed |= millimeter_value_control(ui, "x-axis-line-width", "X line width", &mut style.axis_x_line_mm, 0.0, LINE_WIDTH_PRESETS_PT);
                committed |= basic_visibility(ui, "X-axis line visibility", &mut style.axis_x_visible);
            });
            committed |= basic_text_row(
                ui,
                TextRowSpec {
                    id: "x-axis-text",
                    label: "Text",
                    detail_label: "X-axis tick labels",
                    visibility_label: "X-axis tick labels visibility",
                    tick: true,
                    title: false,
                },
                &mut style.tick_x_pt,
                &mut style.tick_x_visible,
                &mut style.tick_x_details,
            );
            committed |= basic_text_row(
                ui,
                TextRowSpec {
                    id: "x-axis-title",
                    label: "Title",
                    detail_label: "X-axis title",
                    visibility_label: "X-axis title visibility",
                    tick: false,
                    title: true,
                },
                &mut style.axis_title_x_pt,
                &mut style.axis_title_x_visible,
                &mut style.axis_title_x_details,
            );
        } else {
            ui.horizontal_wrapped(|ui| {
                committed |= property_popover(ui, "y-axis-line", "Line", |ui| {
                    let mut changed = string_row(ui, "Axis line colour", &mut style.axis_y_line_colour, "#222222");
                    changed |= visibility_row(ui, "Tick marks", &mut style.axis_y_ticks_visible);
                    changed |= string_row(ui, "Tick colour", &mut style.axis_y_tick_colour, "#222222");
                    changed |= number_row(ui, "Tick width", &mut style.axis_y_tick_width_mm, 0.4, " mm", 0.01..=20.0);
                    changed |= number_row(ui, "Tick length", &mut style.axis_y_tick_length_mm, 1.5, " mm", 0.0..=100.0);
                    changed
                })
                .unwrap_or(false);
                committed |= millimeter_value_control(ui, "y-axis-line-width", "Y line width", &mut style.axis_y_line_mm, 0.0, LINE_WIDTH_PRESETS_PT);
                committed |= basic_visibility(ui, "Y-axis line visibility", &mut style.axis_y_visible);
            });
            committed |= basic_text_row(
                ui,
                TextRowSpec {
                    id: "y-axis-text",
                    label: "Text",
                    detail_label: "Y-axis tick labels",
                    visibility_label: "Y-axis tick labels visibility",
                    tick: true,
                    title: false,
                },
                &mut style.tick_y_pt,
                &mut style.tick_y_visible,
                &mut style.tick_y_details,
            );
            committed |= basic_text_row(
                ui,
                TextRowSpec {
                    id: "y-axis-title",
                    label: "Title",
                    detail_label: "Y-axis title",
                    visibility_label: "Y-axis title visibility",
                    tick: false,
                    title: true,
                },
                &mut style.axis_title_y_pt,
                &mut style.axis_title_y_visible,
                &mut style.axis_title_y_details,
            );
        }
    });
    committed
}

fn show_selected_graph_settings(app: &mut crate::VectorcraftApp, ui: &mut egui::Ui, jump: Option<&str>) {
    let Some(panel) = selected_linked_panel(app) else {
        ui.label("Select an R-linked plot on the artboard to edit its graph settings.");
        return;
    };
    let plot = app.scientific.plots.iter().find(|plot| plot.variable == panel.r_variable);
    let is_ggplot = plot.is_some_and(|p| p.plot_kind == "ggplot");
    let venn = plot.is_some_and(|p| p.description == "ggvenn::ggvenn");
    let points = plot.is_some_and(|p| p.description == "ggplot2::geom_point");
    let draft_key = (panel.document_uid, panel.panel_id);
    let mut draft = app.scientific.graph_drafts.entry(draft_key).or_insert_with(|| panel.graph_style.clone()).clone();
    if app.scientific.running {
        panel_caption(ui, "Rendering in progress; committed changes will apply afterward.");
    }
    if !is_ggplot {
        panel_caption(ui, "This plot type supports size and refresh. Style overrides and R code export require a connected ggplot object.");
    }

    ui.scope(|ui| {
        section(ui, "Transform", "transform", jump, |ui| {
            super::inspector::show_graph_plot_properties(app, ui);
        });
        crate::widgets::divider(ui);
        let mut committed = false;
        if is_ggplot {
            if venn {
                section(ui, "Venn diagram", "venn", jump, |ui| {
                    let v = &mut draft.venn;
                    committed |= string_row(ui, "Diagram font", &mut v.family, "Arial");
                    committed |= number_row(ui, "Set names", &mut v.label_pt, 8., " pt", 0.1..=100.);
                    committed |= string_row(ui, "Name colour", &mut v.label_colour, "#222222");
                    committed |= number_row(ui, "Values", &mut v.count_pt, 7., " pt", 0.1..=100.);
                    committed |= string_row(ui, "Value colour", &mut v.count_colour, "#222222");
                    let before = v.stats.clone();
                    let choices = [(None, "R default"), (Some("c"), "Counts"), (Some("p"), "Percentages"), (Some("cp"), "Both")];
                    ui.horizontal(|ui| {
                        ui.label("Show");
                        let selected = choices.iter().find(|(key, _)| *key == v.stats.as_deref()).map_or("R default", |(_, s)| *s);
                        egui::ComboBox::from_id_salt("venn-stats").selected_text(selected).show_ui(ui, |ui| {
                            for (key, name) in choices {
                                ui.selectable_value(&mut v.stats, key.map(str::to_owned), name);
                            }
                        });
                    });
                    committed |= before != v.stats;
                    committed |= number_row(ui, "Outline", &mut v.outline_pt, 0.5, " pt", 0.0..=20.);
                    committed |= string_row(ui, "Line colour", &mut v.outline_colour, "#222222");
                    committed |= number_row(ui, "Fill opacity", &mut v.opacity, 0.5, "", 0.0..=1.);
                    committed |= string_row(ui, "Set fills", &mut v.fills, "#4197CE,#EE826A,#57B694,#B695DA");
                    ui.small("Comma-separated R colours in set order. Short palettes repeat.");
                });
                crate::widgets::divider(ui);
            } else if points {
                section(ui, "Points", "points", jump, |ui| {
                    committed |= number_row(ui, "Point size", &mut draft.point_size_pt, 4., " pt", 0.1..=100.);
                    ui.small("Applies to fixed-size points. Data-mapped sizes stay linked.");
                });
                crate::widgets::divider(ui);
            }
            section(ui, "Title", "title", jump, |ui| {
                committed |= basic_text_row(
                    ui,
                    TextRowSpec {
                        id: "title",
                        label: "Title",
                        detail_label: "Title",
                        visibility_label: "Title visibility",
                        tick: false,
                        title: true,
                    },
                    &mut draft.plot_title_pt,
                    &mut draft.plot_title_visible,
                    &mut draft.title_details,
                );
                committed |= basic_text_row(
                    ui,
                    TextRowSpec {
                        id: "subtitle",
                        label: "Subtitle",
                        detail_label: "Subtitle",
                        visibility_label: "Subtitle visibility",
                        tick: false,
                        title: false,
                    },
                    &mut draft.subtitle_pt,
                    &mut draft.subtitle_visible,
                    &mut draft.subtitle_details,
                );
                committed |= basic_text_row(
                    ui,
                    TextRowSpec {
                        id: "caption",
                        label: "Caption",
                        detail_label: "Caption",
                        visibility_label: "Caption visibility",
                        tick: false,
                        title: false,
                    },
                    &mut draft.caption_pt,
                    &mut draft.caption_visible,
                    &mut draft.caption_details,
                );
                let before = draft.plot_title_position;
                ui.horizontal_wrapped(|ui| {
                    let label = ui.label("Position");
                    egui::ComboBox::from_id_salt(("graph-title-position", panel.panel_id))
                        .selected_text(draft.plot_title_position.map_or("R default", TitlePosition::label))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut draft.plot_title_position, None, "R default");
                            for position in TitlePosition::ALL {
                                ui.selectable_value(&mut draft.plot_title_position, Some(position), position.label());
                            }
                        })
                        .response
                        .labelled_by(label.id);
                });
                committed |= before != draft.plot_title_position;
                committed |= basic_text_row(
                    ui,
                    TextRowSpec {
                        id: "facet-text",
                        label: "Facet text",
                        detail_label: "Facet text",
                        visibility_label: "Facet text visibility",
                        tick: false,
                        title: false,
                    },
                    &mut draft.strip_text_pt,
                    &mut draft.strip_text_visible,
                    &mut draft.strip_text_details,
                );
            });
            crate::widgets::divider(ui);
            if !venn {
                committed |= axis_component(ui, "X axis", "x-axis", &mut draft, true, jump);
                crate::widgets::divider(ui);
                committed |= axis_component(ui, "Y axis", "y-axis", &mut draft, false, jump);
                crate::widgets::divider(ui);
            }
            section(ui, "Legend", "legend", jump, |ui| {
                let before = draft.legend_position;
                ui.horizontal(|ui| {
                    let label = ui.label("Position");
                    egui::ComboBox::from_id_salt(("graph-legend-position", panel.panel_id))
                        .selected_text(draft.legend_position.map_or("R default", LegendPosition::label))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut draft.legend_position, None, "R default");
                            for position in LegendPosition::ALL {
                                ui.selectable_value(&mut draft.legend_position, Some(position), position.label());
                            }
                        })
                        .response
                        .labelled_by(label.id);
                });
                committed |= before != draft.legend_position;
                if draft.legend_position == Some(LegendPosition::Inside) {
                    committed |= number_row(ui, "Inside X", &mut draft.inside_x, 0.95, "", 0.0..=1.0);
                    committed |= number_row(ui, "Inside Y", &mut draft.inside_y, 0.95, "", 0.0..=1.0);
                }
                committed |= basic_text_row(
                    ui,
                    TextRowSpec {
                        id: "legend-title",
                        label: "Title",
                        detail_label: "Legend title",
                        visibility_label: "Legend title visibility",
                        tick: false,
                        title: true,
                    },
                    &mut draft.legend_title_pt,
                    &mut draft.legend_title_visible,
                    &mut draft.legend_title_details,
                );
                committed |= basic_text_row(
                    ui,
                    TextRowSpec {
                        id: "legend-text",
                        label: "Text",
                        detail_label: "Legend text",
                        visibility_label: "Legend text visibility",
                        tick: false,
                        title: false,
                    },
                    &mut draft.legend_text_pt,
                    &mut draft.legend_text_visible,
                    &mut draft.legend_text_details,
                );
                ui.horizontal_wrapped(|ui| {
                    let (popover, key_label) = property_popover_with_response(ui, "legend-key", "Key", |ui| {
                        let mut changed = number_row(ui, "Key height", &mut draft.legend_key_height_mm, 5.0, " mm", 0.0..=100.0);
                        changed |= string_row(ui, "Key fill", &mut draft.legend_key_background, "#ffffff");
                        changed |= string_row(ui, "Legend fill", &mut draft.legend_background, "#ffffff");
                        changed |= number_row(ui, "Spacing X", &mut draft.legend_spacing_x_mm, 2.0, " mm", 0.0..=100.0);
                        changed |= number_row(ui, "Spacing Y", &mut draft.legend_spacing_y_mm, 2.0, " mm", 0.0..=100.0);
                        changed |= margins_row(ui, "Legend margins", &mut draft.legend_margin_mm);
                        changed
                    });
                    committed |= popover.unwrap_or(false);
                    committed |= compact_number_control(ui, &mut draft.legend_key_mm, 5.0, " mm", 0.1..=100.0, Some(key_label.id));
                });
                ui.horizontal_wrapped(|ui| {
                    committed |= compact_number(ui, "Key width", &mut draft.legend_key_width_mm, 5.0, " mm", 0.0..=100.0);
                });
                let before = draft.legend_direction;
                ui.horizontal_wrapped(|ui| {
                    ui.label("Direction");
                    egui::ComboBox::from_id_salt(("graph-legend-direction", panel.panel_id))
                        .selected_text(draft.legend_direction.map_or("R default", LegendDirection::label))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut draft.legend_direction, None, "R default");
                            for direction in LegendDirection::ALL {
                                ui.selectable_value(&mut draft.legend_direction, Some(direction), direction.label());
                            }
                        });
                });
                committed |= before != draft.legend_direction;
                committed |= justification_row(ui, &mut draft.legend_justification);
            });
            crate::widgets::divider(ui);
            section(ui, "Plot", "plot", jump, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let (popover, _label_response) = property_popover_with_response(ui, "major-grid", "Major grid", |ui| {
                        let mut changed = string_row(ui, "Grid colour", &mut draft.major_grid_colour, "grey85");
                        changed |= visibility_row(ui, "X major grid", &mut draft.major_grid_x_visible);
                        changed |= visibility_row(ui, "Y major grid", &mut draft.major_grid_y_visible);
                        changed
                    });
                    committed |= popover.unwrap_or(false);
                    committed |= millimeter_value_control(
                        ui,
                        "major-grid-width",
                        "Major grid width",
                        &mut draft.major_grid_width_mm,
                        0.0,
                        GRID_WIDTH_PRESETS_PT,
                    );
                    committed |= basic_visibility(ui, "Major grid visibility", &mut draft.major_grid_visible);
                });
                ui.horizontal_wrapped(|ui| {
                    let (popover, _label_response) = property_popover_with_response(ui, "minor-grid", "Minor grid", |ui| {
                        let mut changed = string_row(ui, "Grid colour", &mut draft.minor_grid_colour, "grey90");
                        changed |= visibility_row(ui, "X minor grid", &mut draft.minor_grid_x_visible);
                        changed |= visibility_row(ui, "Y minor grid", &mut draft.minor_grid_y_visible);
                        changed
                    });
                    committed |= popover.unwrap_or(false);
                    committed |= millimeter_value_control(
                        ui,
                        "minor-grid-width",
                        "Minor grid width",
                        &mut draft.minor_grid_width_mm,
                        0.0,
                        GRID_WIDTH_PRESETS_PT,
                    );
                    committed |= basic_grid_visibility(ui, "Minor grid visibility", &mut draft.minor_grid_x_visible, &mut draft.minor_grid_y_visible);
                });
                committed |= property_popover(ui, "plot-options", "Plot options", |ui| {
                    let mut changed = string_row(ui, "Panel fill", &mut draft.panel_background, "#ffffff");
                    changed |= string_row(ui, "Plot fill", &mut draft.plot_background, "#ffffff");
                    changed |= visibility_row(ui, "Panel border", &mut draft.panel_border_visible);
                    changed |= string_row(ui, "Border colour", &mut draft.panel_border_colour, "#222222");
                    changed |= number_row(ui, "Border width", &mut draft.panel_border_width_mm, 0.4, " mm", 0.01..=20.0);
                    changed |= string_row(ui, "Facet strip fill", &mut draft.strip_background, "#eeeeee");
                    changed |= margins_row(ui, "Plot margins", &mut draft.plot_margin_mm);
                    changed |= number_row(ui, "Panel spacing", &mut draft.panel_spacing_mm, 2.0, " mm", 0.0..=100.0);
                    changed
                })
                .unwrap_or(false);
            });
        }
        app.scientific.graph_drafts.insert(draft_key, draft.clone());
        if ui.add_enabled(is_ggplot && !draft.is_default(), egui::Button::new("Reset Graph Styles to R")).clicked() {
            draft = GraphStyle::default();
            app.scientific.graph_drafts.insert(draft_key, draft.clone());
            committed = true;
        }
        if committed {
            let dimensions = app.scientific.graph_pending.get(&draft_key).map(|request| (request.width_mm, request.height_mm));
            let (width_mm, height_mm) = dimensions.unwrap_or((panel.width_mm, panel.height_mm));
            if let Err(error) = request_graph_apply(&mut app.scientific, &panel, draft.clone(), width_mm, height_mm) {
                app.scientific.r_status = format!("Could not apply Graph settings: {error}");
            }
        }
        if is_ggplot {
            crate::widgets::divider(ui);
        }
        let copy_code = is_ggplot.then(|| {
            ui.button("Copy as R Code").on_hover_text(
                "Copies supported ggplot2 style overrides; excludes artboard position and size, and vector artwork. The R script is unchanged.",
            )
        });
        if copy_code.is_some_and(|response| response.clicked()) {
            match super::graph_r_code::generate(&draft, &panel.r_variable) {
                Ok(result) => match result.code {
                    Some(code) => {
                        app.clipboard_out = Some(code);
                        app.status("Copied R code to clipboard");
                        if !result.unsupported.is_empty() {
                            app.status(format!("Copied supported R styles; not represented: {}", result.unsupported.join(", ")));
                        }
                    }
                    None if result.unsupported.is_empty() => app.status("No R-compatible graph changes to copy."),
                    None => app.status(format!("No R-compatible graph changes to copy; not represented: {}", result.unsupported.join(", "))),
                },
                Err(error) => app.status(format!("Could not generate R code: {error}")),
            }
        }
        if app.scientific.r_status.starts_with("Could not") || app.scientific.r_status.contains("failed") {
            ui.colored_label(crate::theme::Tokens::get(ui.ctx()).warning, &app.scientific.r_status);
        }
    });
}
#[cfg(test)]
mod tests {
    #[test]
    fn advanced_graph_sections_render_for_a_selected_ggplot_panel() {
        let mut app = crate::VectorcraftApp::new(vectorcraft_engine::Session::new(), Default::default());
        app.run("file.new", serde_json::json!({"width": "210 mm", "height": "297 mm"})).unwrap();
        crate::scientific::apply_rendered_plot(
            &mut app,
            crate::scientific::RenderedPlot {
                variable: "plot_A".into(),
                svg: "<svg xmlns='http://www.w3.org/2000/svg' width='198.425pt' height='141.732pt'><rect width='198.425' height='141.732' fill='white'/><text x='20' y='20'>Title</text></svg>".into(),
                plots: Vec::new(),
                action: crate::scientific::PanelAction::Create { label: "A".into(), width_mm: 70.0, height_mm: 50.0 },
            },
        );
        assert_eq!(app.scientific.linked_panels.len(), 1, "{}", app.scientific.r_status);
        app.scientific.plots.push(crate::r_session::RObject {
            variable: "plot_A".into(),
            classes: vec!["ggplot".into()],
            data_type: "list".into(),
            dimensions: String::new(),
            length: 1,
            preview: String::new(),
            category: "Values".into(),
            description: "ggplot2::ggplot".into(),
            plot_kind: "ggplot".into(),
        });
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(420.0, 900.0));
        let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ui| {
            super::show(&mut app, ui, 900.0);
        });
        assert!(!output.shapes.is_empty());
        output.textures_delta.clear();
        assert!(!app.scientific.r_status.starts_with("Could not"), "{}", app.scientific.r_status);
    }
}

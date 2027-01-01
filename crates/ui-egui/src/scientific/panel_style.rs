use super::GraphStyle;
use crate::VectorcraftApp;
use serde_json::{Value, json};

#[derive(Clone, serde::Deserialize, serde::Serialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct Settings {
    fonts: bool,
    family: String,
    size: f64,
    labels: bool,
    label_size: f64,
    bold: bool,
    align: bool,
    reset_axes: bool,
    left: f64,
    bottom: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            fonts: true,
            family: "Arial".into(),
            size: 7.,
            labels: true,
            label_size: 12.,
            bold: true,
            align: true,
            reset_axes: false,
            left: 15.,
            bottom: 10.,
        }
    }
}

pub(super) fn show(app: &mut VectorcraftApp, ui: &mut egui::Ui, available: bool) {
    let mut apply_now = false;
    let enabled = available && !app.scientific.running;
    ui.add_enabled_ui(enabled, |ui| {
        let button = ui.button("Style all");
        egui::Popup::menu(&button).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            ui.set_width(240.);
            ui.strong("Active artboard");
            let s = &mut app.scientific.panel_style;
            ui.checkbox(&mut s.fonts, "Plot fonts");
            ui.add_enabled_ui(s.fonts || s.labels, |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut s.family).desired_width(124.).hint_text("Font family"));
                    ui.add_enabled(s.fonts, egui::DragValue::new(&mut s.size).range(4.0..=48.).speed(0.25).suffix(" pt"));
                });
                ui.small("Ticks & legend · axes +1 pt · titles +3 pt");
            });
            ui.separator();
            ui.checkbox(&mut s.labels, "Panel labels");
            ui.add_enabled_ui(s.labels, |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut s.label_size).range(4.0..=72.).speed(0.5).suffix(" pt"));
                    ui.checkbox(&mut s.bold, "Bold");
                });
            });
            ui.separator();
            ui.checkbox(&mut s.align, "Align inner axes");
            ui.add_enabled_ui(s.align, |ui| {
                ui.checkbox(&mut s.reset_axes, "Use original offsets");
                ui.add_enabled_ui(!s.reset_axes, |ui| {
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut s.left).range(0.0..=200.).speed(0.25).prefix("Left ").suffix(" mm"));
                        ui.add(egui::DragValue::new(&mut s.bottom).range(0.0..=200.).speed(0.25).prefix("Bottom ").suffix(" mm"));
                    });
                });
            });
            if ui.add_enabled(s.align || s.fonts || s.labels, egui::Button::new("Apply to artboard")).clicked() {
                apply_now = true;
                ui.close();
            }
        });
    });
    if apply_now && let Err(e) = app.run("r.plots.style", json!(app.scientific.panel_style)) {
        app.status(e);
    }
}

impl Settings {
    fn update(&self, style: &mut GraphStyle) -> Result<(), String> {
        if self.align {
            style.axis_insets_mm = (!self.reset_axes).then_some([self.left, self.bottom]);
        }
        if self.fonts {
            for detail in [
                &mut style.title_details,
                &mut style.subtitle_details,
                &mut style.caption_details,
                &mut style.tick_x_details,
                &mut style.tick_y_details,
                &mut style.axis_title_x_details,
                &mut style.axis_title_y_details,
                &mut style.legend_text_details,
                &mut style.legend_title_details,
                &mut style.strip_text_details,
            ] {
                detail.family = Some(self.family.trim().into());
            }
            for size in [&mut style.tick_x_pt, &mut style.tick_y_pt, &mut style.legend_text_pt, &mut style.caption_pt] {
                *size = Some(self.size);
            }
            for size in
                [&mut style.axis_title_x_pt, &mut style.axis_title_y_pt, &mut style.legend_title_pt, &mut style.subtitle_pt, &mut style.strip_text_pt]
            {
                *size = Some(self.size + 1.);
            }
            style.plot_title_pt = Some(self.size + 3.);
        }
        style.validate()
    }
}

pub(super) fn apply(app: &mut VectorcraftApp, p: &Value) -> Result<Value, String> {
    let s: Settings = serde_json::from_value(p.clone()).map_err(|e| e.to_string())?;
    if app.scientific.running {
        return Err("Wait for R to finish".into());
    }
    if !(s.align || s.labels || s.fonts) {
        return Err("Choose at least one style".into());
    }
    if (s.fonts && !(4.0..=48.).contains(&s.size))
        || (s.labels && !(4.0..=72.).contains(&s.label_size))
        || ((s.labels || s.fonts) && (s.family.trim().is_empty() || s.family.len() > 128 || s.family.chars().any(char::is_control)))
    {
        return Err("Check the font family and point sizes".into());
    }
    super::restore_linked_panels(app);
    let state = app.session.doc().map_err(|e| e.to_string())?;
    let boards = &state.doc.artboards;
    let board = boards.get(crate::panels::artboards::selected(app, boards.len())).ok_or("Select an artboard")?.rect;
    let mut labels = Vec::new();
    let mut changes = Vec::new();
    for panel in app.scientific.linked_panels.iter().filter(|panel| panel.document_uid == state.uid) {
        let id = vectorcraft_doc::NodeId(panel.panel_id);
        let bounds = state.doc.bounds_of(&[id], false).ok_or("Cannot measure linked panel")?;
        if !board.contains(bounds.center()) {
            continue;
        }
        let label = state
            .doc
            .node(id)
            .and_then(|n| n.children())
            .and_then(|children| children.iter().find(|n| n.name.as_deref() == Some("RVS_LABEL")))
            .ok_or("Missing panel label")?;
        labels.push(label.id.0);
        if s.fonts || s.align {
            let Some(plot) = app.scientific.plots.iter().find(|plot| plot.variable == panel.r_variable && plot.plot_kind == "ggplot") else {
                return Err(format!("Connect {} to a ggplot first, or apply labels only", panel.r_variable));
            };
            let mut style = panel.graph_style.clone();
            s.update(&mut style)?;
            if plot.description == "ggvenn::ggvenn" {
                style.axis_insets_mm = None;
                if s.fonts {
                    style.venn.family = Some(s.family.trim().into());
                    style.venn.label_pt = Some(s.size + 1.);
                    style.venn.count_pt = Some(s.size);
                }
            }
            if style.axis_insets_mm.is_some_and(|[x, y]| x >= panel.width_mm || y >= panel.height_mm) {
                return Err(format!("Offsets exceed the size of panel {}", panel.label));
            }
            if style != panel.graph_style {
                changes.push((panel.clone(), style));
            }
        }
    }
    if labels.is_empty() {
        return Err("No linked plots on this artboard".into());
    }
    if s.labels {
        app.run("text.setStyle", json!({"ids":labels,"font":s.family.trim(),"size":s.label_size,"style":if s.bold {"Bold"}else{"Regular"}}))?;
    }
    let count = changes.len();
    for (panel, style) in changes {
        super::request_graph_apply(&mut app.scientific, &panel, style, panel.width_mm, panel.height_mm)?;
        app.scientific.graph_drafts.remove(&(panel.document_uid, panel.panel_id));
    }
    Ok(json!({"panels":labels.len(),"queued":count}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn panel_style_keeps_independent_overrides() {
        let mut style = GraphStyle { axis_x_visible: Some(false), ..Default::default() };
        Settings::default().update(&mut style).unwrap();
        assert_eq!(style.axis_x_visible, Some(false));
        assert_eq!(style.tick_y_pt, Some(7.));
        assert_eq!(style.title_details.family.as_deref(), Some("Arial"));
        assert!(style.wire().unwrap().contains("inset.left="));
        Settings { reset_axes: true, fonts: false, ..Default::default() }.update(&mut style).unwrap();
        assert_eq!(style.axis_insets_mm, None);
        assert_eq!(style.plot_title_pt, Some(10.));
    }
}

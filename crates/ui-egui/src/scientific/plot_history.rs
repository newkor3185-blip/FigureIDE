use super::Workspace;

pub(super) fn show_plot_history(app: &mut crate::VectorcraftApp, ui: &mut egui::Ui) {
    let workspace: &mut Workspace = &mut app.scientific;
    egui_extras::install_image_loaders(ui.ctx());
    let zoom_id = ui.make_persistent_id("r-plot-zoom");
    let mut zoom = ui.data(|d| d.get_temp::<bool>(zoom_id)).unwrap_or_default();
    super::workspace::toolbar(ui, |ui| {
        let previous = ui.add_enabled(workspace.selected_plot_history > 0, egui::Button::new("‹ Previous"));
        if previous.clicked() {
            workspace.selected_plot_history = workspace.selected_plot_history.saturating_sub(1);
        }
        let next = ui.add_enabled(workspace.selected_plot_history + 1 < workspace.plot_history.len(), egui::Button::new("Next ›"));
        if next.clicked() {
            workspace.selected_plot_history = (workspace.selected_plot_history + 1).min(workspace.plot_history.len().saturating_sub(1));
        }
        ui.label(if workspace.plot_history.is_empty() {
            "No plots".into()
        } else {
            format!("{} / {}", workspace.selected_plot_history + 1, workspace.plot_history.len())
        });
        if ui
            .add_enabled(!workspace.plot_history.is_empty(), egui::Button::new("Zoom").selected(zoom))
            .on_hover_text("Open a larger plot preview")
            .clicked()
        {
            zoom = !zoom;
        }
        if ui.add_enabled(!workspace.plot_history.is_empty(), egui::Button::new("Clear")).on_hover_text("Clear plot previews only").clicked() {
            workspace.plot_history.clear();
            workspace.selected_plot_history = 0;
        }
    });
    let Some(svg) = workspace.plot_history.get(workspace.selected_plot_history) else {
        ui.data_mut(|d| d.remove::<bool>(zoom_id));
        ui.vertical_centered(|ui| {
            ui.add_space(12.0);
            ui.strong("Plot preview");
            super::panel_caption(ui, "Run plot() or print a ggplot in Source or Console.");
        });
        return;
    };
    let mut content_hash = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(svg, &mut content_hash);
    let uri = format!("bytes://figureide-r-plot/{}.svg", std::hash::Hasher::finish(&content_hash));
    let t = crate::theme::Tokens::get(ui.ctx());
    let image = egui::Image::from_bytes(uri, svg.as_bytes().to_vec()).maintain_aspect_ratio(true);
    egui::Frame::new().fill(t.input).stroke(egui::Stroke::new(1.0, t.input_border)).corner_radius(t.radius).inner_margin(6).show(ui, |ui| {
        let size = ui.available_size().max(egui::vec2(1.0, 1.0));
        ui.centered_and_justified(|ui| {
            ui.add(image.clone().fit_to_exact_size(size));
        });
    });
    if zoom {
        let size = ui.ctx().content_rect().size() * 0.7;
        egui::Window::new("Plot preview").id(zoom_id.with("window")).open(&mut zoom).default_size(size).resizable(true).show(ui.ctx(), |ui| {
            let size = ui.available_size().max(egui::vec2(1.0, 1.0));
            ui.centered_and_justified(|ui| ui.add(image.fit_to_exact_size(size)));
        });
    }
    ui.data_mut(|d| d.insert_temp(zoom_id, zoom));
}

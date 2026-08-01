pub fn configure_appearance(ctx: &egui::Context) {
    // configure appearance of UI elements
    let mut visuals = egui::Visuals::dark();

    visuals.window_fill = egui::Color32::from_rgb(20, 20, 20);
    visuals.panel_fill = egui::Color32::from_rgb(20, 20, 20);
    visuals.widgets.inactive.fg_stroke =
        egui::Stroke::from((1.0, egui::Color32::from_rgb(255, 255, 255)));
    visuals.widgets.inactive.bg_stroke =
        egui::Stroke::from((1.0, egui::Color32::from_rgb(60, 60, 60)));
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::from(4);
    visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(20, 20, 20);
    visuals.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(20, 20, 20);
    visuals.widgets.inactive.expansion = 1.0;

    // tile resize handle
    visuals.window_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(45, 45, 45));
    visuals.extreme_bg_color = egui::Color32::from_rgb(20, 20, 20);

    ctx.set_visuals(visuals);

    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "JetBrains Mono Nerd Font".to_string(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../../font/JetBrainsMonoNerdFontMono_Regular.ttf",
        ))),
    );

    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "JetBrains Mono Nerd Font".to_string());

    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .insert(0, "JetBrains Mono Nerd Font".to_string());

    ctx.set_fonts(fonts);
}
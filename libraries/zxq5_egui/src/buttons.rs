use egui::{Color32, Vec2};

pub struct PaddedWidget {
    text: String,
    color: Option<Color32>,
    padding: Option<Vec2>,
    widget_type: WidgetType
}

enum WidgetType {
    Button,
    Indicator,
    Label
}

impl PaddedWidget {
    pub fn button(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            color: None,
            padding: None,
            widget_type: WidgetType::Button
        }
    }

    pub fn indicator(i: impl StatusIndicator) -> Self {
        Self {
            text: i.label().to_string(),
            color: Some(i.color()),
            padding: None,
            widget_type: WidgetType::Indicator
        }
    }

    pub fn label(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            color: None,
            padding: None,
            widget_type: WidgetType::Label
        }
    }

    pub fn color(&mut self, color: Color32) -> &mut Self {
        self.color = Some(color);
        self
    }

    pub fn padding(&mut self, padding: Vec2) -> &mut Self {
        self.padding = Some(padding);
        self
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) -> egui::Response {
        let text: egui::WidgetText = self.text.clone().into();
        let galley = text.into_galley(ui, None, f32::INFINITY, egui::TextStyle::Button);

        let desired_size = if let WidgetType::Indicator = self.widget_type {
            galley.size() + egui::vec2(12.0, 0.0) + self.padding.unwrap_or(Vec2::new(14.0, 8.0)) * 2.0
        } else {
            galley.size() + self.padding.unwrap_or(Vec2::new(14.0, 8.0)) * 2.0
        };

        let (rect, response) = ui.allocate_exact_size(desired_size, egui::Sense::click());

        if ui.is_rect_visible(rect) {
            // picks noninteractive/inactive/hovered/active automatically based on `response`

            let visuals = match self.widget_type {
                WidgetType::Button => ui.style().interact(&response),
                _ => &ui.visuals().widgets.inactive,
            };

            ui.painter().rect(
                rect,
                visuals.corner_radius,
                visuals.bg_fill,
                visuals.bg_stroke,
                egui::StrokeKind::Inside,
            );

            if let WidgetType::Indicator = self.widget_type {
                let size = egui::vec2(galley.size().clone().x + 6.0, 0.0);
                let text_pos = rect.center() - galley.size() / 2.0 + egui::vec2(8.0, 0.0);
                ui.painter().galley(text_pos, galley, self.color.unwrap_or(visuals.fg_stroke.color));
                ui.painter().circle_filled(rect.center() - size / 2.0, 8.0 / 2.0, self.color.unwrap());
            }

            else {
                let text_pos = rect.center() - galley.size() / 2.0;
                ui.painter().galley(text_pos, galley, self.color.unwrap_or(visuals.fg_stroke.color));
            }
        }

        response
    }
}

pub trait StatusIndicator {
    fn color(&self) -> egui::Color32;

    fn label(&self) -> String;
}
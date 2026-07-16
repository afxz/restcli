use egui::{TextEdit, Ui};
use chrono::Timelike;

use crate::model::History;

pub struct HistoryPanel {
    filter: String,
}

impl Default for HistoryPanel {
    fn default() -> Self {
        HistoryPanel {
            filter: String::new(),
        }
    }
}

impl HistoryPanel {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        history: &[History],
        on_clear: &mut dyn FnMut(),
    ) {
        ui.heading("History");

        ui.separator();

        ui.horizontal(|ui| {
            TextEdit::singleline(&mut self.filter)
                .hint_text("Filter...")
                .show(ui);
            if ui.button("Clear").clicked() {
                on_clear();
            }
        });

        ui.separator();

        for item in history.iter().rev() {
            if !self.filter.is_empty() && !item.url.contains(&self.filter) {
                continue;
            }

            let status_color = match item.status {
                Some(s) if (200..=299).contains(&s) => egui::Color32::GREEN,
                Some(s) if (400..=599).contains(&s) => egui::Color32::RED,
                _ => egui::Color32::GRAY,
            };

            let response = ui.horizontal(|ui| {
                ui.label(egui::RichText::new(item.method.as_str()).monospace());
                
                if let Some(status) = item.status {
                    ui.colored_label(status_color, format!("{}", status));
                } else {
                    ui.label("---");
                }

                ui.label(egui::RichText::new(&item.url).monospace().weak());

                ui.label(format!(
                    "{}:{:02}:{:02}",
                    item.created_at.hour(),
                    item.created_at.minute(),
                    item.created_at.second()
                ));
            });

            let hover_text = format!(
                "Time: {}ms | Size: {}",
                item.time,
                Self::format_size(item.size)
            );
            response.response.on_hover_text(hover_text);
        }

        if history.is_empty() {
            ui.label("No history yet.");
        }
    }

    fn format_size(bytes: usize) -> String {
        if bytes < 1024 {
            format!("{} B", bytes)
        } else if bytes < 1024 * 1024 {
            format!("{:.2} KB", bytes as f64 / 1024.0)
        } else {
            format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
        }
    }
}

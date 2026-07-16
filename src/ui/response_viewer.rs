use egui::{CollapsingHeader, TextEdit, Ui};
use serde_json::Value;

use crate::http_client::HttpResponse;

pub struct ResponseViewer {
    formatted_json: String,
    show_formatted: bool,
}

impl Default for ResponseViewer {
    fn default() -> Self {
        ResponseViewer {
            formatted_json: String::new(),
            show_formatted: true,
        }
    }
}

impl ResponseViewer {
    pub fn set_response(&mut self, response: Option<&HttpResponse>) {
        if let Some(resp) = response {
            self.formatted_json = Self::format_json(&resp.body);
        } else {
            self.formatted_json.clear();
        }
    }

    pub fn show(&mut self, ui: &mut Ui, response: Option<&HttpResponse>) {
        ui.heading("Response");

        if response.is_none() {
            ui.label("No response yet. Send a request to see the response.");
            return;
        }

        let resp = response.unwrap();

        ui.separator();

        ui.horizontal(|ui| {
            let status_color = match resp.status {
                100..=199 => egui::Color32::BLUE,
                200..=299 => egui::Color32::GREEN,
                300..=399 => egui::Color32::YELLOW,
                400..=499 => egui::Color32::ORANGE,
                500..=599 => egui::Color32::RED,
                _ => egui::Color32::GRAY,
            };

            ui.colored_label(status_color, format!("{}", resp.status));
            ui.label(format!("Time: {}ms", resp.time_ms));
            ui.label(format!("Size: {}", Self::format_size(resp.size)));
        });

        ui.separator();

        CollapsingHeader::new("Headers")
            .default_open(false)
            .show(ui, |ui| {
                for (key, value) in &resp.headers {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(key).monospace().weak());
                        ui.label(egui::RichText::new(value).monospace());
                    });
                }
            });

        ui.separator();

        ui.collapsing("Body", |ui| {
            ui.horizontal(|ui| {
                if ui.selectable_label(self.show_formatted, "Formatted").clicked() {
                    self.show_formatted = true;
                }
                if ui.selectable_label(!self.show_formatted, "Raw").clicked() {
                    self.show_formatted = false;
                }
                if ui.button("Copy").clicked() {
                        ui.ctx().copy_text(resp.body.clone());
                    }
            });

            let text = if self.show_formatted && !self.formatted_json.is_empty() {
                &self.formatted_json
            } else {
                &resp.body
            };

            TextEdit::multiline(&mut text.to_string())
                .code_editor()
                .desired_rows(20)
                .show(ui);
        });
    }

    fn format_json(body: &str) -> String {
        match serde_json::from_str::<Value>(body) {
            Ok(value) => match serde_json::to_string_pretty(&value) {
                Ok(s) => s,
                Err(_) => body.to_string(),
            },
            Err(_) => body.to_string(),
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

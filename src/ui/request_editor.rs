use egui::{ComboBox, TextEdit, Ui};

use crate::model::{Header, HttpMethod, Request};

pub struct RequestEditor {
    new_header_key: String,
    new_header_value: String,
}

impl Default for RequestEditor {
    fn default() -> Self {
        RequestEditor {
            new_header_key: String::new(),
            new_header_value: String::new(),
        }
    }
}

impl RequestEditor {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        request: &mut Request,
        on_send: &mut dyn FnMut(),
    ) {
        ui.heading("Request");

        ui.separator();

        ui.horizontal(|ui| {
            ComboBox::from_label("Method")
                .selected_text(request.method.as_str())
                .show_ui(ui, |ui| {
                    for method in HttpMethod::all() {
                        ui.selectable_value(&mut request.method, method.clone(), method.as_str());
                    }
                });

            TextEdit::singleline(&mut request.url)
                .hint_text("Enter URL")
                .show(ui);

            if ui.button("Send").clicked() {
                on_send();
            }
        });

        ui.separator();

        ui.collapsing("Headers", |ui| {
            let mut headers_to_remove = Vec::new();
            for (i, header) in request.headers.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    TextEdit::singleline(&mut header.key).show(ui);
                    TextEdit::singleline(&mut header.value).show(ui);
                    if ui.button("-").clicked() {
                        headers_to_remove.push(i);
                    }
                });
            }
            for &i in headers_to_remove.iter().rev() {
                request.headers.remove(i);
            }

            ui.horizontal(|ui| {
                TextEdit::singleline(&mut self.new_header_key)
                    .hint_text("Key")
                    .show(ui);
                TextEdit::singleline(&mut self.new_header_value)
                    .hint_text("Value")
                    .show(ui);
                if ui.button("+").clicked() && !self.new_header_key.is_empty() {
                    request.headers.push(Header {
                        key: self.new_header_key.clone(),
                        value: self.new_header_value.clone(),
                    });
                    self.new_header_key.clear();
                    self.new_header_value.clear();
                }
            });
        });

        ui.separator();

        ui.collapsing("Body", |ui| {
            ComboBox::from_label("Type")
                .selected_text(request.body_type.as_str())
                .show_ui(ui, |ui| {
                    for body_type in crate::model::BodyType::all() {
                        ui.selectable_value(&mut request.body_type, body_type.clone(), body_type.as_str());
                    }
                });

            TextEdit::multiline(&mut request.body).show(ui);
        });
    }
}

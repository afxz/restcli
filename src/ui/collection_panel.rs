use egui::{CollapsingHeader, TextEdit, Ui};

use crate::model::{Collection, Request};

pub struct CollectionPanel {
    new_collection_name: String,
    new_request_name: String,
}

impl Default for CollectionPanel {
    fn default() -> Self {
        CollectionPanel {
            new_collection_name: String::new(),
            new_request_name: String::new(),
        }
    }
}

impl CollectionPanel {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        collections: &mut Vec<Collection>,
        requests: &mut Vec<Request>,
        selected_request_id: &mut Option<String>,
    ) {
        ui.heading("Collections");

        ui.separator();

        let mut collections_to_delete = Vec::new();
        let mut requests_to_delete = Vec::new();

        for collection in collections.iter_mut() {
            let _is_open = CollapsingHeader::new(&collection.name)
                .default_open(true)
                .show(ui, |ui| {
                    self.show_collection_items(
                        ui,
                        collection,
                        requests,
                        selected_request_id,
                        &mut requests_to_delete,
                    );
                })
                .header_response
                .clicked();

            if ui.button("x").clicked() {
                collections_to_delete.push(collection.id.clone());
            }
        }

        for id in collections_to_delete {
            if let Some(idx) = collections.iter().position(|c| c.id == id) {
                let collection = &collections[idx];
                for req_id in &collection.requests {
                    requests.retain(|r| r.id != *req_id);
                }
                collections.remove(idx);
            }
        }

        for id in requests_to_delete {
            for collection in collections.iter_mut() {
                collection.requests.retain(|r| r != &id);
            }
            requests.retain(|r| r.id != id);
            if selected_request_id == &Some(id) {
                *selected_request_id = None;
            }
        }

        ui.separator();

        ui.horizontal(|ui| {
            TextEdit::singleline(&mut self.new_collection_name)
                .hint_text("New Collection")
                .show(ui);
            if ui.button("+").clicked() && !self.new_collection_name.is_empty() {
                collections.push(Collection::new(&self.new_collection_name));
                self.new_collection_name.clear();
            }
        });
    }

    fn show_collection_items(
        &mut self,
        ui: &mut Ui,
        collection: &mut Collection,
        requests: &mut Vec<Request>,
        selected_request_id: &mut Option<String>,
        requests_to_delete: &mut Vec<String>,
    ) {
        for request_id in &collection.requests {
            if let Some(request) = requests.iter().find(|r| r.id == *request_id) {
                let is_selected = selected_request_id.as_deref() == Some(request_id);
                let response = ui.selectable_label(is_selected, &request.name);
                if response.clicked() {
                    *selected_request_id = Some(request_id.clone());
                }

                if ui.button("x").clicked() {
                    requests_to_delete.push(request_id.clone());
                }
            }
        }

        ui.horizontal(|ui| {
            TextEdit::singleline(&mut self.new_request_name)
                .hint_text("New Request")
                .show(ui);
            if ui.button("+").clicked() && !self.new_request_name.is_empty() {
                let name = self.new_request_name.clone();
                requests.push(Request::new(&name));
                collection.requests.push(requests.last().unwrap().id.clone());
                self.new_request_name.clear();
            }
        });
    }
}

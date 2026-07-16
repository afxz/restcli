use eframe::{egui, App, CreationContext};
use egui::Ui;
use std::sync::mpsc::{channel, Receiver, Sender};

use crate::http_client::{HttpClient, HttpResponse};
use crate::model::{AppData, Collection, History, Request};
use crate::storage::{get_default_data_path, Storage};
use crate::ui::{collection_panel::CollectionPanel, history_panel::HistoryPanel, request_editor::RequestEditor, response_viewer::ResponseViewer};

pub enum Action {
    SendRequest,
    ClearHistory,
    CreateNewRequest,
}

pub struct RestCliApp {
    collections: Vec<Collection>,
    requests: Vec<Request>,
    history: Vec<History>,
    selected_request_id: Option<String>,
    current_response: Option<HttpResponse>,
    is_sending: bool,
    last_error: Option<String>,

    collection_panel: CollectionPanel,
    request_editor: RequestEditor,
    response_viewer: ResponseViewer,
    history_panel: HistoryPanel,

    storage: Storage,
    http_client: HttpClient,

    response_sender: Sender<Result<HttpResponse, String>>,
    response_receiver: Receiver<Result<HttpResponse, String>>,
}

impl RestCliApp {
    pub fn new(_cc: &CreationContext<'_>) -> Self {
        let storage = Storage::new(get_default_data_path());
        let app_data = storage.load().unwrap_or_default();

        let (response_sender, response_receiver) = channel();

        RestCliApp {
            collections: app_data.collections,
            requests: app_data.requests,
            history: app_data.history,
            selected_request_id: None,
            current_response: None,
            is_sending: false,
            last_error: None,

            collection_panel: CollectionPanel::default(),
            request_editor: RequestEditor::default(),
            response_viewer: ResponseViewer::default(),
            history_panel: HistoryPanel::default(),

            storage,
            http_client: HttpClient::new(),

            response_sender,
            response_receiver,
        }
    }

    fn get_request(&self, id: &str) -> Option<&Request> {
        self.requests.iter().find(|r| r.id == id)
    }

    fn get_request_mut(&mut self, id: &str) -> Option<&mut Request> {
        self.requests.iter_mut().find(|r| r.id == id)
    }

    fn handle_response(&mut self, result: Result<HttpResponse, String>) {
        match result {
            Ok(response) => {
                self.current_response = Some(response.clone());
                self.response_viewer.set_response(Some(&response));

                if let Some(request) = self.selected_request_id.as_ref().and_then(|id| self.get_request(id)) {
                    let mut history_item = History::new(request.method.clone(), &request.url);
                    history_item.status = Some(response.status);
                    history_item.time = response.time_ms;
                    history_item.size = response.size;
                    self.history.push(history_item);

                    if self.history.len() > 100 {
                        self.history.remove(0);
                    }
                }
            }
            Err(e) => {
                self.last_error = Some(e);
                self.current_response = None;
                self.response_viewer.set_response(None);
            }
        }
        self.is_sending = false;
        self.save_data();
    }

    fn send_request_impl(&mut self) {
        if self.is_sending {
            return;
        }

        let request = match self.selected_request_id.as_ref().and_then(|id| self.get_request(id)) {
            Some(r) => r.clone(),
            None => {
                self.last_error = Some("No request selected".to_string());
                return;
            }
        };

        self.is_sending = true;
        self.last_error = None;

        let http_client = self.http_client.clone();
        let sender = self.response_sender.clone();

        std::thread::spawn(move || {
            let result = http_client.send_request(&request.method, &request.url, &request.headers, &request.body);
            let _ = sender.send(result.map_err(|e| e.to_string()));
        });
    }

    fn save_data(&mut self) {
        let data = AppData {
            collections: self.collections.clone(),
            requests: self.requests.clone(),
            history: self.history.clone(),
        };
        let _ = self.storage.save(&data);
    }

    fn check_response(&mut self) {
        while let Ok(result) = self.response_receiver.try_recv() {
            self.handle_response(result);
        }
    }
}

impl App for RestCliApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.check_response();

        ui.heading("REST Client");
        if self.is_sending {
            ui.label("Sending...");
        }
        if let Some(error) = &self.last_error {
            ui.colored_label(egui::Color32::RED, error);
        }

        ui.separator();

        let mut pending_actions = Vec::new();

        ui.columns(3, |columns| {
            columns[0].set_min_width(200.0);
            columns[0].set_max_width(300.0);

            self.collection_panel.show(
                &mut columns[0],
                &mut self.collections,
                &mut self.requests,
                &mut self.selected_request_id,
            );

            if let Some(request_id) = self.selected_request_id.clone() {
                let request_index = self.requests.iter().position(|r| r.id == request_id);
                if let Some(idx) = request_index {
                    let request = &mut self.requests[idx];
                    self.request_editor.show(
                        &mut columns[1],
                        request,
                        &mut || pending_actions.push(Action::SendRequest),
                    );
                    columns[1].separator();
                    self.response_viewer.show(&mut columns[1], self.current_response.as_ref());
                }
            } else {
                columns[1].vertical_centered(|ui| {
                    ui.label("Select a request or create a new one");
                    if ui.button("Create New Request").clicked() {
                        pending_actions.push(Action::CreateNewRequest);
                    }
                });
            }

            columns[2].set_min_width(200.0);
            columns[2].set_max_width(300.0);

            self.history_panel.show(
                &mut columns[2],
                &self.history,
                &mut || pending_actions.push(Action::ClearHistory),
            );
        });

        for action in pending_actions {
            match action {
                Action::SendRequest => self.send_request_impl(),
                Action::ClearHistory => {
                    self.history.clear();
                    self.save_data();
                }
                Action::CreateNewRequest => {
                    let new_collection = Collection::new("Default");
                    let new_request = Request::new("New Request");
                    let request_id = new_request.id.clone();
                    let mut collection = new_collection;
                    collection.requests.push(request_id.clone());
                    self.collections.push(collection);
                    self.requests.push(new_request);
                    self.selected_request_id = Some(request_id);
                    self.save_data();
                }
            }
        }
    }
}

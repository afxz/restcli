mod app;
mod http_client;
mod model;
mod storage;
mod ui;

use eframe::NativeOptions;

fn main() -> Result<(), eframe::Error> {
    let native_options = NativeOptions::default();
    eframe::run_native(
        "REST Client",
        native_options,
        Box::new(|cc| Ok(Box::new(app::RestCliApp::new(cc)))),
    )
}

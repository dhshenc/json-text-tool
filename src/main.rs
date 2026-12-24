mod app;
#[cfg(target_os = "macos")]
mod documents;
mod editor;
mod fonts;
mod session;
mod shortcuts;

use app::JsonToolApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    #[cfg(target_os = "macos")]
    documents::register();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 760.0])
            .with_min_inner_size([840.0, 520.0])
            // Keep the bundle icon from being replaced by eframe's default egui icon.
            .with_icon(egui::IconData::default()),
        ..Default::default()
    };

    eframe::run_native(
        "JSON 文本工具",
        options,
        Box::new(|creation_context| Ok(Box::new(JsonToolApp::new(creation_context)))),
    )
}

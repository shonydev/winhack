mod app;
mod filesystem;
mod navigation;
mod shell;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1080.0, 720.0])
            .with_min_inner_size([720.0, 480.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Winhack",
        options,
        Box::new(|creation_context| {
            Ok(Box::new(app::WindhackApp::new(creation_context)))
        }),
    )
}

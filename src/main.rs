mod analyzer;
mod controller;
mod model;
mod view;

fn main() -> eframe::Result<()> {
    let viewport = eframe::egui::ViewportBuilder::default()
        .with_always_on_top()
        .with_inner_size([520.0, 600.0]);
    eframe::run_native(
        "Grim Dawn Item Assistant",
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(move |creation_context| {
            Ok(Box::new(view::app::ItemAssistantApp::new(
                creation_context.storage,
            )))
        }),
    )
}

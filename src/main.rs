mod app;
mod db;
mod models;
mod ui_detail;
mod ui_menu;
mod ui_widget;

use app::KangajoDocsApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let opsi = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([76.0, 76.0])
            .with_decorations(false)
            .with_always_on_top(),
        ..Default::default()
    };
    let app = KangajoDocsApp::new().expect("Gagal membuka database SQLite");
    eframe::run_native(
        "Kangajo Docs",
        opsi,
        Box::new(|cc| {
            let mut fonts = egui::FontDefinitions::default();
            egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
            cc.egui_ctx.set_fonts(fonts);
            Ok(Box::new(app))
        }),
    )
}

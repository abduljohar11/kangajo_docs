use crate::app::KangajoDocsApp;
use eframe::egui;

pub fn render_widget_bulat(app: &mut KangajoDocsApp, ui: &mut egui::Ui) {
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ui, |ui| {
            let rect = ui.max_rect();
            let response = ui.allocate_rect(rect, egui::Sense::click_and_drag());

            let klik_kanan_ditahan = ui.ctx().input(|i| i.pointer.secondary_down());
            let jendela_fokus = ui.ctx().input(|i| i.focused);

            // Hentikan mode geser seketika jika tombol kanan dilepas atau fokus berpindah ke aplikasi lain
            if !klik_kanan_ditahan || !jendela_fokus {
                app.drag_offset = None;
            }

            // Klik kiri: buka menu navigasi
            if response.clicked_by(egui::PointerButton::Primary) {
                app.drag_offset = None;
                app.widget_terbuka = true;
                app.atur_ukuran_jendela(ui.ctx());
                return;
            }

            // Mulai geser hanya saat klik kanan benar-benar ditekan
            if response.drag_started_by(egui::PointerButton::Secondary) && klik_kanan_ditahan {
                if let Some(pos_lokal) = response.interact_pointer_pos() {
                    app.drag_offset = Some(pos_lokal.to_vec2());
                }
            }

            // Pindahkan jendela hanya selama tombol kanan aktif ditahan
            if klik_kanan_ditahan {
                if let (Some(offset), Some(pos_lokal), Some(outer)) = (
                    app.drag_offset,
                    ui.ctx().pointer_interact_pos(),
                    ui.ctx().input(|i| i.viewport().outer_rect),
                ) {
                    let posisi_baru = outer.min + pos_lokal.to_vec2() - offset;
                    if (posisi_baru - outer.min).length() > 0.5 {
                        ui.ctx()
                            .send_viewport_cmd(egui::ViewportCommand::OuterPosition(posisi_baru));
                    }
                }
            }

            let painter = ui.painter();
            let center = rect.center();
            let radius = (rect.width().min(rect.height()) / 2.0) - 3.0;
            let warna = if response.hovered() {
                egui::Color32::from_rgb(45, 75, 115)
            } else {
                egui::Color32::from_rgb(28, 36, 48)
            };

            painter.circle_filled(center, radius, warna);
            painter.circle_stroke(
                center,
                radius,
                egui::Stroke::new(2.0, egui::Color32::from_rgb(95, 155, 230)),
            );
            painter.text(
                center + egui::vec2(0.0, -7.0),
                egui::Align2::CENTER_CENTER,
                "</>",
                egui::FontId::monospace(12.0),
                egui::Color32::from_rgb(130, 190, 255),
            );
            painter.text(
                center + egui::vec2(0.0, 10.0),
                egui::Align2::CENTER_CENTER,
                "KD",
                egui::FontId::proportional(15.0),
                egui::Color32::WHITE,
            );
        })
        .response
        .on_hover_text("Klik kiri: Buka menu | Klik kanan + geser: Pindah posisi");
}

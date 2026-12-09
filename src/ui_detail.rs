use crate::app::KangajoDocsApp;
use eframe::egui;
use egui_phosphor::regular as ikon;

pub fn render_panel_detail(app: &mut KangajoDocsApp, ui: &mut egui::Ui) {
    egui::CentralPanel::default().show(ui, |ui| {
        ui.horizontal(|ui| {
            if ui
                .button(format!("{} Tutup", ikon::CARET_LEFT))
                .on_hover_text("Tutup panel detail")
                .clicked()
            {
                app.tutup_detail(ui.ctx());
                return;
            }

            if let Some(kat_id) = app.kategori_aktif_id {
                ui.label(egui::RichText::new(app.path_kategori(kat_id)).weak());
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if app.mode_edit {
                    if ui.button(format!("{} Batal", ikon::X)).clicked() {
                        app.pesan_alert = None;
                        if app.catatan_terpilih_id.is_some() {
                            app.mode_edit = false;
                        } else {
                            app.tutup_detail(ui.ctx());
                        }
                    }
                    if ui
                        .button(format!("{} Simpan", ikon::FLOPPY_DISK))
                        .clicked()
                    {
                        app.simpan_catatan();
                    }
                } else {
                    if ui.button(format!("{} Hapus", ikon::TRASH)).clicked() {
                        app.hapus_catatan(ui.ctx());
                    }
                    if ui
                        .button(format!("{} Edit", ikon::PENCIL_SIMPLE))
                        .clicked()
                    {
                        app.pesan_alert = None;
                        app.mode_edit = true;
                    }
                }
            });
        });

        ui.separator();

        if let Some(peringatan) = app.pesan_alert.clone() {
            egui::Frame::new()
                .fill(egui::Color32::from_rgb(95, 28, 32))
                .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(235, 95, 95)))
                .corner_radius(4.0)
                .inner_margin(8.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!("{} {}", ikon::WARNING, peringatan))
                                .color(egui::Color32::from_rgb(255, 220, 220))
                                .strong(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button(ikon::X).clicked() {
                                app.pesan_alert = None;
                            }
                        });
                    });
                });
            ui.add_space(6.0);
        }

        egui::ScrollArea::vertical().show(ui, |ui| {
            if app.mode_edit {
                ui.label(egui::RichText::new("Judul *").strong());
                ui.add(
                    egui::TextEdit::singleline(&mut app.input_judul)
                        .desired_width(f32::INFINITY)
                        .hint_text("Wajib diisi: Judul dokumentasi / snippet..."),
                );
                ui.add_space(6.0);

                ui.label(egui::RichText::new("Keyword *").strong());
                ui.add(
                    egui::TextEdit::singleline(&mut app.input_keyword)
                        .desired_width(f32::INFINITY)
                        .hint_text("Wajib diisi: sqlite, rust, query (pisahkan dengan koma)"),
                );
                ui.add_space(6.0);

                ui.label(egui::RichText::new("Penjelasan").strong());
                ui.add(
                    egui::TextEdit::multiline(&mut app.input_penjelasan)
                        .desired_width(f32::INFINITY)
                        .desired_rows(3)
                        .hint_text("Opsional: Tulis penjelasan atau catatan penggunaan..."),
                );
                ui.add_space(8.0);

                ui.label(egui::RichText::new("Khusus Kode").strong());
                ui.add(
                    egui::TextEdit::multiline(&mut app.input_kode)
                        .code_editor()
                        .desired_width(f32::INFINITY)
                        .desired_rows(12)
                        .hint_text("Tempel potongan kode saja di sini..."),
                );
            } else {
                ui.label(egui::RichText::new("Judul").weak().small());
                ui.heading(&app.input_judul);
                ui.add_space(6.0);

                ui.label(egui::RichText::new("Keyword").weak().small());
                let kw = if app.input_keyword.trim().is_empty() {
                    "-"
                } else {
                    app.input_keyword.trim()
                };
                ui.label(egui::RichText::new(kw).italics());
                ui.add_space(6.0);

                ui.label(egui::RichText::new("Penjelasan").weak().small());
                if app.input_penjelasan.trim().is_empty() {
                    ui.label(egui::RichText::new("Tidak ada penjelasan.").weak());
                } else {
                    ui.label(&app.input_penjelasan);
                }
                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Khusus Kode").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .button(format!("{} Salin Kode", ikon::COPY))
                            .clicked()
                        {
                            ui.ctx().copy_text(app.input_kode.clone());
                            app.status = String::from("Hanya bagian kode yang disalin!");
                        }
                        ui.label(egui::RichText::new(&app.status).weak().small());
                    });
                });

                let mut kode_baca = app.input_kode.clone();
                ui.add(
                    egui::TextEdit::multiline(&mut kode_baca)
                        .code_editor()
                        .desired_width(f32::INFINITY)
                        .desired_rows(12),
                );
            }
        });
    });
}

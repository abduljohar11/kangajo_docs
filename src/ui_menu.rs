use crate::app::KangajoDocsApp;
use crate::models::{Catatan, Kategori};
use eframe::egui;
use egui_phosphor::regular as ikon;

enum ItemFilter {
    Folder(Kategori),
    File(Catatan),
}

pub fn render_menu_navigasi(app: &mut KangajoDocsApp, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.heading("Kangajo Docs (KD)");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .button(format!("{} KD", ikon::ARROWS_IN_SIMPLE))
                .on_hover_text("Kecilkan jadi widget bulat")
                .clicked()
            {
                app.widget_terbuka = false;
                app.atur_ukuran_jendela(ui.ctx());
            }

            if ui
                .button(ikon::CORNERS_IN)
                .on_hover_text("Kembalikan ukuran normal / Keluar Full Screen (F11)")
                .clicked()
            {
                app.atur_ukuran_jendela(ui.ctx());
            }
        });
    });

    ui.add_space(4.0);

    // Bilah Pemilih Database Aktif & Tombol Kelola DB
    ui.horizontal_wrapped(|ui| {
        ui.label(ikon::DATABASE);
        let label_aktif = KangajoDocsApp::label_db(&app.db.path);
        let mut target_ganti: Option<String> = None;

        egui::ComboBox::from_id_salt("pilih_db_aktif")
            .selected_text(&label_aktif)
            .width(190.0)
            .show_ui(ui, |ui| {
                for db_path in &app.daftar_db {
                    let terpilih = db_path == &app.db.path;
                    let teks = KangajoDocsApp::label_db(db_path);
                    if ui
                        .selectable_label(terpilih, &teks)
                        .on_hover_text(db_path)
                        .clicked()
                    {
                        target_ganti = Some(db_path.clone());
                    }
                }
            });

        if let Some(target) = target_ganti {
            if target != app.db.path {
                app.ganti_database(&target, ui.ctx());
            }
        }

        if ui
            .selectable_label(
                app.tampil_panel_db,
                format!("{} Kelola DB", ikon::SLIDERS_HORIZONTAL),
            )
            .on_hover_text("Buat DB baru, Buka DB, Ekspor Full, atau Impor Isi DB")
            .clicked()
        {
            app.tampil_panel_db = !app.tampil_panel_db;
        }
    });

    // Panel Kelola Database (Buat Baru, Buka, Ekspor Full, Impor Isi)
    if app.tampil_panel_db {
        ui.add_space(4.0);
        ui.group(|ui| {
            ui.label(
                egui::RichText::new(format!("Lokasi aktif: {}", app.db.path))
                    .weak()
                    .small(),
            );
            ui.add_space(4.0);

            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(format!("{} DB Baru", ikon::FILE_PLUS))
                    .on_hover_text("Buat file database .db baru di folder pilihan Anda")
                    .clicked()
                {
                    app.buat_db_baru(ui.ctx());
                }

                if ui
                    .button(format!("{} Buka DB", ikon::FOLDER_OPEN))
                    .on_hover_text("Buka & gunakan file .db yang sudah ada (misal di Google Drive)")
                    .clicked()
                {
                    app.buka_db_eksternal(ui.ctx());
                }

                if ui
                    .button(format!("{} Ekspor Full", ikon::EXPORT))
                    .on_hover_text("Simpan salinan utuh 100% database aktif ke file .db baru")
                    .clicked()
                {
                    app.ekspor_db_full();
                }

                if ui
                    .button(format!("{} Impor Isi DB", ikon::DOWNLOAD_SIMPLE))
                    .on_hover_text("Gabungkan seluruh folder & catatan dari file .db lain ke DB aktif")
                    .clicked()
                {
                    app.impor_isi_db();
                }
            });

            // Daftar DB tambahan yang terdaftar (bisa dihapus dari daftar pintasan)
            let db_tambahan: Vec<String> = app
                .daftar_db
                .iter()
                .filter(|p| !p.ends_with("db_kangajo.db") && *p != &app.db.path)
                .cloned()
                .collect();

            if !db_tambahan.is_empty() {
                ui.add_space(4.0);
                ui.label(egui::RichText::new("Daftar DB tersimpan:").weak().small());
                for p in db_tambahan {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(KangajoDocsApp::label_db(&p))
                                .small(),
                        )
                        .on_hover_text(&p);
                        if ui
                            .small_button(ikon::X)
                            .on_hover_text("Hapus dari daftar pintasan (file tidak dihapus)")
                            .clicked()
                        {
                            app.hapus_dari_daftar_db(&p);
                        }
                    });
                }
            }

            if !app.status_db.is_empty() {
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(&app.status_db)
                        .color(egui::Color32::from_rgb(130, 210, 160))
                        .small(),
                );
            }
        });
    }

    ui.add_space(6.0);

    // Kotak Pencarian (Judul & Keyword)
    ui.horizontal(|ui| {
        ui.label(ikon::MAGNIFYING_GLASS);
        let lebar_input = if app.kata_cari.is_empty() {
            ui.available_width()
        } else {
            ui.available_width() - 28.0
        };
        ui.add_sized(
            [lebar_input, 24.0],
            egui::TextEdit::singleline(&mut app.kata_cari)
                .hint_text("Cari judul atau keyword..."),
        );
        if !app.kata_cari.is_empty() && ui.button(ikon::X).clicked() {
            app.kata_cari.clear();
        }
    });

    ui.add_space(6.0);

    // Tombol Aksi Utama
    ui.horizontal_wrapped(|ui| {
        if ui
            .button(format!("{} Catatan", ikon::PLUS))
            .on_hover_text("Tambah catatan baru")
            .clicked()
        {
            app.mulai_tambah_baru(ui.ctx());
        }
        if ui
            .button(format!("{} Folder", ikon::FOLDER_PLUS))
            .on_hover_text("Tambah kategori / sub-kategori")
            .clicked()
        {
            app.tampil_form_kategori = !app.tampil_form_kategori;
            app.konfirmasi_hapus_folder = false;
        }
        if app.kategori_aktif_id.is_some() {
            if ui
                .button(ikon::TRASH)
                .on_hover_text(format!("Hapus folder '{}'", app.nama_kategori_aktif()))
                .clicked()
            {
                app.konfirmasi_hapus_folder = !app.konfirmasi_hapus_folder;
                app.tampil_form_kategori = false;
            }
            if ui
                .button(format!("{} Semua Root", ikon::HOUSE))
                .on_hover_text("Kembali ke tampilan semua folder utama")
                .clicked()
            {
                app.kategori_aktif_id = None;
                app.filter_huruf = None;
                app.konfirmasi_hapus_folder = false;
            }
        }
    });

    // Bilah Filter Abjad A-Z (Responsif membungkus ke samping)
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(3.0, 3.0);

        let aktif_semua = app.filter_huruf.is_none();
        if ui.selectable_label(aktif_semua, "Semua").clicked() {
            app.filter_huruf = None;
        }

        for huruf in ('A'..='Z').chain(std::iter::once('#')) {
            let terpilih = app.filter_huruf == Some(huruf);
            if ui.selectable_label(terpilih, huruf.to_string()).clicked() {
                app.filter_huruf = if terpilih { None } else { Some(huruf) };
            }
        }
    });

    // Indikator cakupan filter aktif
    if let Some(huruf) = app.filter_huruf {
        ui.add_space(2.0);
        let cakupan = if let Some(kat_id) = app.kategori_aktif_id {
            format!(
                "Filter huruf '{}' di dalam: {}",
                huruf,
                app.path_kategori(kat_id)
            )
        } else {
            format!("Filter folder utama berawalan '{}'", huruf)
        };
        ui.label(
            egui::RichText::new(cakupan)
                .color(egui::Color32::from_rgb(130, 190, 255))
                .small(),
        );
    }

    // Form Tambah Folder / Sub-folder
    if app.tampil_form_kategori {
        ui.add_space(4.0);
        ui.group(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut app.input_nama_kategori)
                    .hint_text("Nama kategori/sub baru..."),
            );
            ui.horizontal(|ui| {
                if ui.button("Kategori Utama").clicked() {
                    app.tambah_kategori(false);
                }
                if app.kategori_aktif_id.is_some() && ui.button("Sub-kategori").clicked() {
                    app.tambah_kategori(true);
                }
            });
        });
    }

    // Kotak Konfirmasi Hapus Folder & Seluruh Isinya
    if app.konfirmasi_hapus_folder && app.kategori_aktif_id.is_some() {
        ui.add_space(4.0);
        ui.group(|ui| {
            ui.label(
                egui::RichText::new(format!(
                    "Hapus folder '{}' beserta seluruh sub-folder dan catatannya?",
                    app.nama_kategori_aktif()
                ))
                .color(egui::Color32::from_rgb(245, 110, 110))
                .small(),
            );
            ui.horizontal(|ui| {
                if ui
                    .button(format!("{} Ya, Hapus Semua", ikon::TRASH))
                    .clicked()
                {
                    app.hapus_kategori_aktif(ui.ctx());
                }
                if ui.button("Batal").clicked() {
                    app.konfirmasi_hapus_folder = false;
                }
            });
        });
    }

    ui.separator();

    let cari = app.kata_cari.trim().to_lowercase();

    // 1. Mode Pencarian Teks (Judul & Keyword, urut A-Z & grid responsif)
    if !cari.is_empty() {
        let hasil: Vec<Catatan> = app
            .semua_catatan
            .iter()
            .filter(|c| {
                c.judul.to_lowercase().contains(&cari) || c.keyword.to_lowercase().contains(&cari)
            })
            .cloned()
            .collect();

        ui.label(
            egui::RichText::new(format!("Hasil Pencarian ({} item, urut A-Z):", hasil.len()))
                .weak()
                .small(),
        );
        ui.add_space(4.0);

        if hasil.is_empty() {
            ui.label(egui::RichText::new("Tidak ditemukan.").weak());
        } else {
            render_grid_catatan_virtual(app, ui, &hasil, true);
        }
        return;
    }

    // 2. Mode Filter Huruf (A-Z / #) pada Root atau di dalam Folder Aktif
    if let Some(huruf) = app.filter_huruf {
        let mut daftar_hasil: Vec<ItemFilter> = Vec::new();

        for kat in &app.semua_kategori {
            if kat.parent_id == app.kategori_aktif_id
                && KangajoDocsApp::cocok_huruf(&kat.nama, huruf)
            {
                daftar_hasil.push(ItemFilter::Folder(kat.clone()));
            }
        }

        if let Some(kat_id) = app.kategori_aktif_id {
            for cat in &app.semua_catatan {
                if cat.kategori_id == kat_id && KangajoDocsApp::cocok_huruf(&cat.judul, huruf) {
                    daftar_hasil.push(ItemFilter::File(cat.clone()));
                }
            }
        }

        if daftar_hasil.is_empty() {
            ui.label(
                egui::RichText::new(format!("Tidak ada folder/file berawalan '{}'.", huruf))
                    .weak(),
            );
        } else {
            ui.label(
                egui::RichText::new(format!("Ditemukan {} item (urut A-Z):", daftar_hasil.len()))
                    .weak()
                    .small(),
            );
            ui.add_space(4.0);
            render_grid_campuran_virtual(app, ui, &daftar_hasil);
        }
        return;
    }

    // 3. Mode Normal: Tampilan Pohon A-Z + Grid Multi-Kolom Responsif
    egui::ScrollArea::vertical().show(ui, |ui| {
        if app.semua_kategori.is_empty() {
            ui.label(
                egui::RichText::new("Belum ada folder. Klik '+ Folder' untuk membuat.")
                    .weak()
                    .small(),
            );
        } else {
            render_cabang_pohon_responsif(app, ui, None, 0);
        }
    });
}

fn hitung_jumlah_kolom(lebar_tersedia: f32) -> usize {
    ((lebar_tersedia / 220.0).floor() as usize).max(1)
}

fn render_grid_catatan_virtual(
    app: &mut KangajoDocsApp,
    ui: &mut egui::Ui,
    daftar: &[Catatan],
    tampilkan_folder: bool,
) {
    let lebar_total = ui.available_width();
    let kolom = hitung_jumlah_kolom(lebar_total);
    let lebar_kartu =
        ((lebar_total - ((kolom.saturating_sub(1)) as f32 * 6.0)) / kolom as f32).max(140.0);
    let total_baris = daftar.len().div_ceil(kolom);

    egui::ScrollArea::vertical().show_rows(ui, 28.0, total_baris, |ui, range_baris| {
        for baris in range_baris {
            ui.horizontal(|ui| {
                for k in 0..kolom {
                    let idx = baris * kolom + k;
                    if let Some(item) = daftar.get(idx) {
                        let teks = if tampilkan_folder {
                            format!("{} [{}] {}", ikon::FILE_CODE, item.nama_kategori, item.judul)
                        } else {
                            format!("{} {}", ikon::FILE_CODE, item.judul)
                        };
                        let terpilih =
                            app.catatan_terpilih_id == Some(item.id) && app.detail_terbuka;
                        let resp = ui.add_sized(
                            [lebar_kartu, 24.0],
                            egui::Button::selectable(terpilih, teks),
                        );
                        if resp.clicked() {
                            app.buka_detail_catatan(item, ui.ctx());
                        }
                    }
                }
            });
        }
    });
}

fn render_grid_campuran_virtual(
    app: &mut KangajoDocsApp,
    ui: &mut egui::Ui,
    daftar: &[ItemFilter],
) {
    let lebar_total = ui.available_width();
    let kolom = hitung_jumlah_kolom(lebar_total);
    let lebar_kartu =
        ((lebar_total - ((kolom.saturating_sub(1)) as f32 * 6.0)) / kolom as f32).max(140.0);
    let total_baris = daftar.len().div_ceil(kolom);

    egui::ScrollArea::vertical().show_rows(ui, 28.0, total_baris, |ui, range_baris| {
        for baris in range_baris {
            ui.horizontal(|ui| {
                for k in 0..kolom {
                    let idx = baris * kolom + k;
                    if let Some(item) = daftar.get(idx) {
                        match item {
                            ItemFilter::Folder(kat) => {
                                let aktif = app.kategori_aktif_id == Some(kat.id);
                                let resp = ui.add_sized(
                                    [lebar_kartu, 24.0],
                                    egui::Button::selectable(
                                        aktif,
                                        format!("{} {}", ikon::FOLDER, kat.nama),
                                    ),
                                );
                                if resp.clicked() {
                                    app.kategori_aktif_id = Some(kat.id);
                                    app.kategori_terbuka.insert(kat.id);
                                    app.filter_huruf = None;
                                }
                            }
                            ItemFilter::File(cat) => {
                                let terpilih =
                                    app.catatan_terpilih_id == Some(cat.id) && app.detail_terbuka;
                                let resp = ui.add_sized(
                                    [lebar_kartu, 24.0],
                                    egui::Button::selectable(
                                        terpilih,
                                        format!("{} {}", ikon::FILE_CODE, cat.judul),
                                    ),
                                );
                                if resp.clicked() {
                                    app.buka_detail_catatan(cat, ui.ctx());
                                }
                            }
                        }
                    }
                }
            });
        }
    });
}

fn render_cabang_pohon_responsif(
    app: &mut KangajoDocsApp,
    ui: &mut egui::Ui,
    parent_id: Option<i32>,
    kedalaman: usize,
) {
    let daftar_kat: Vec<Kategori> = app
        .semua_kategori
        .iter()
        .filter(|k| k.parent_id == parent_id)
        .cloned()
        .collect();

    if parent_id.is_none() && ui.available_width() >= 460.0 {
        let lebar_total = ui.available_width();
        let kolom = hitung_jumlah_kolom(lebar_total);
        let lebar_kartu =
            ((lebar_total - ((kolom.saturating_sub(1)) as f32 * 8.0)) / kolom as f32).max(180.0);

        ui.horizontal_wrapped(|ui| {
            for kat in daftar_kat {
                let terbuka = app.kategori_terbuka.contains(&kat.id);
                let aktif = app.kategori_aktif_id == Some(kat.id);
                let panah = if terbuka {
                    ikon::CARET_DOWN
                } else {
                    ikon::CARET_RIGHT
                };
                let folder = if terbuka {
                    ikon::FOLDER_OPEN
                } else {
                    ikon::FOLDER
                };

                let resp = ui.add_sized(
                    [lebar_kartu, 26.0],
                    egui::Button::selectable(aktif, format!("{} {} {}", panah, folder, kat.nama)),
                );
                if resp.clicked() {
                    app.kategori_aktif_id = Some(kat.id);
                    app.konfirmasi_hapus_folder = false;
                    if terbuka {
                        app.kategori_terbuka.remove(&kat.id);
                    } else {
                        app.kategori_terbuka.insert(kat.id);
                    }
                }
            }
        });

        let kat_terbuka_root: Vec<Kategori> = app
            .semua_kategori
            .iter()
            .filter(|k| k.parent_id.is_none() && app.kategori_terbuka.contains(&k.id))
            .cloned()
            .collect();

        for kat in kat_terbuka_root {
            ui.add_space(6.0);
            ui.group(|ui| {
                ui.label(
                    egui::RichText::new(format!("{} {}", ikon::FOLDER_OPEN, kat.nama)).strong(),
                );
                render_cabang_pohon_responsif(app, ui, Some(kat.id), 1);
                render_isi_catatan_responsif(app, ui, kat.id, 1);
            });
        }
        return;
    }

    for kat in daftar_kat {
        let terbuka = app.kategori_terbuka.contains(&kat.id);
        let aktif = app.kategori_aktif_id == Some(kat.id);
        let panah = if terbuka {
            ikon::CARET_DOWN
        } else {
            ikon::CARET_RIGHT
        };
        let folder = if terbuka {
            ikon::FOLDER_OPEN
        } else {
            ikon::FOLDER
        };

        ui.horizontal(|ui| {
            if kedalaman > 0 {
                ui.add_space((kedalaman as f32) * 14.0);
            }
            let label = format!("{} {} {}", panah, folder, kat.nama);
            if ui.selectable_label(aktif, label).clicked() {
                app.kategori_aktif_id = Some(kat.id);
                app.konfirmasi_hapus_folder = false;
                if terbuka {
                    app.kategori_terbuka.remove(&kat.id);
                } else {
                    app.kategori_terbuka.insert(kat.id);
                }
            }
        });

        if terbuka {
            render_cabang_pohon_responsif(app, ui, Some(kat.id), kedalaman + 1);
            render_isi_catatan_responsif(app, ui, kat.id, kedalaman + 1);
        }
    }
}

fn render_isi_catatan_responsif(
    app: &mut KangajoDocsApp,
    ui: &mut egui::Ui,
    kategori_id: i32,
    kedalaman: usize,
) {
    let catatan_di_sini: Vec<Catatan> = app
        .semua_catatan
        .iter()
        .filter(|c| c.kategori_id == kategori_id)
        .cloned()
        .collect();

    if catatan_di_sini.is_empty() {
        return;
    }

    let indent = (kedalaman as f32) * 14.0 + 6.0;
    let lebar_tersedia = (ui.available_width() - indent).max(160.0);
    let kolom = hitung_jumlah_kolom(lebar_tersedia);

    if kolom > 1 {
        let lebar_kartu =
            ((lebar_tersedia - ((kolom - 1) as f32 * 6.0)) / kolom as f32).max(150.0);
        ui.horizontal(|ui| {
            ui.add_space(indent);
            ui.horizontal_wrapped(|ui| {
                for item in &catatan_di_sini {
                    let terpilih = app.catatan_terpilih_id == Some(item.id) && app.detail_terbuka;
                    if ui
                        .add_sized(
                            [lebar_kartu, 24.0],
                            egui::Button::selectable(
                                terpilih,
                                format!("{} {}", ikon::FILE_CODE, item.judul),
                            ),
                        )
                        .clicked()
                    {
                        app.buka_detail_catatan(item, ui.ctx());
                    }
                }
            });
        });
    } else {
        for item in &catatan_di_sini {
            ui.horizontal(|ui| {
                ui.add_space(indent);
                let terpilih = app.catatan_terpilih_id == Some(item.id) && app.detail_terbuka;
                if ui
                    .selectable_label(terpilih, format!("{} {}", ikon::FILE_CODE, item.judul))
                    .clicked()
                {
                    app.buka_detail_catatan(item, ui.ctx());
                }
            });
        }
    }
}

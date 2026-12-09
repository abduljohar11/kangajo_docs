use crate::db::Database;
use crate::models::{Catatan, Kategori};
use crate::{ui_detail, ui_menu, ui_widget};
use eframe::egui;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

const FILE_KONFIG_DB: &str = "kangajo_db_list.txt";
const DB_UTAMA_DEFAULT: &str = "db_kangajo.db";

pub struct KangajoDocsApp {
    pub db: Database,
    pub daftar_db: Vec<String>,
    pub tampil_panel_db: bool,
    pub status_db: String,

    pub semua_kategori: Vec<Kategori>,
    pub semua_catatan: Vec<Catatan>,

    pub widget_terbuka: bool,
    pub detail_terbuka: bool,
    pub kategori_terbuka: HashSet<i32>,
    pub drag_offset: Option<egui::Vec2>,

    pub kategori_aktif_id: Option<i32>,
    pub filter_huruf: Option<char>,
    pub kata_cari: String,
    pub input_nama_kategori: String,
    pub tampil_form_kategori: bool,
    pub konfirmasi_hapus_folder: bool,

    pub catatan_terpilih_id: Option<i32>,
    pub mode_edit: bool,
    pub input_judul: String,
    pub input_keyword: String,
    pub input_penjelasan: String,
    pub input_kode: String,
    pub status: String,
    pub pesan_alert: Option<String>,
}

impl KangajoDocsApp {
    fn normalisasi_path(path: &str) -> String {
        let p = Path::new(path);
        if p.is_absolute() {
            p.to_string_lossy().to_string()
        } else if let Ok(cwd) = std::env::current_dir() {
            cwd.join(p).to_string_lossy().to_string()
        } else {
            path.to_string()
        }
    }

    fn path_db_utama() -> String {
        Self::normalisasi_path(DB_UTAMA_DEFAULT)
    }

    fn muat_konfig_db() -> (String, Vec<String>) {
        let utama = Self::path_db_utama();
        let mut daftar = vec![utama.clone()];

        // Jika ada database lama kangajo_docs.db, ikut daftarkan agar tidak hilang
        let lama = Self::normalisasi_path("kangajo_docs.db");
        if Path::new(&lama).exists() && !daftar.contains(&lama) {
            daftar.push(lama);
        }

        let mut aktif = utama.clone();

        if let Ok(isi) = fs::read_to_string(FILE_KONFIG_DB) {
            let baris: Vec<String> = isi
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect();

            if let Some(pertama) = baris.first() {
                aktif = Self::normalisasi_path(pertama);
            }
            for b in baris.into_iter().skip(1) {
                let norm = Self::normalisasi_path(&b);
                if !daftar.contains(&norm) {
                    daftar.push(norm);
                }
            }
        }

        if !daftar.contains(&aktif) {
            daftar.push(aktif.clone());
        }

        (aktif, daftar)
    }

    fn simpan_konfig_db(&self) {
        let mut baris = Vec::with_capacity(self.daftar_db.len() + 1);
        baris.push(self.db.path.clone());
        for d in &self.daftar_db {
            baris.push(d.clone());
        }
        let _ = fs::write(FILE_KONFIG_DB, baris.join("\n"));
    }

    pub fn label_db(path: &str) -> String {
        let nama = Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(path);
        if path == Self::path_db_utama() {
            format!("{} (Utama)", nama)
        } else {
            nama.to_string()
        }
    }

    pub fn new() -> rusqlite::Result<Self> {
        let (aktif_path, daftar_db) = Self::muat_konfig_db();
        let db = match Database::buka(&aktif_path) {
            Ok(d) => d,
            Err(_) => Database::buka(&Self::path_db_utama())?,
        };

        let mut app = Self {
            db,
            daftar_db,
            tampil_panel_db: false,
            status_db: String::new(),
            semua_kategori: Vec::new(),
            semua_catatan: Vec::new(),
            widget_terbuka: false,
            detail_terbuka: false,
            kategori_terbuka: HashSet::new(),
            drag_offset: None,
            kategori_aktif_id: None,
            filter_huruf: None,
            kata_cari: String::new(),
            input_nama_kategori: String::new(),
            tampil_form_kategori: false,
            konfirmasi_hapus_folder: false,
            catatan_terpilih_id: None,
            mode_edit: false,
            input_judul: String::new(),
            input_keyword: String::new(),
            input_penjelasan: String::new(),
            input_kode: String::new(),
            status: String::from("Siap."),
            pesan_alert: None,
        };

        app.simpan_konfig_db();
        app.muat_ulang_data();
        Ok(app)
    }

    pub fn ganti_database(&mut self, target_path: &str, ctx: &egui::Context) {
        let norm = Self::normalisasi_path(target_path);
        match Database::buka(&norm) {
            Ok(db_baru) => {
                self.db = db_baru;
                if !self.daftar_db.contains(&norm) {
                    self.daftar_db.push(norm.clone());
                }
                self.simpan_konfig_db();

                // Reset state UI untuk DB baru
                self.kategori_terbuka.clear();
                self.kategori_aktif_id = None;
                self.filter_huruf = None;
                self.kata_cari.clear();
                self.konfirmasi_hapus_folder = false;
                self.tutup_detail(ctx);
                self.muat_ulang_data();
                self.status_db = format!("Aktif: {}", Self::label_db(&norm));
            }
            Err(e) => {
                self.status_db = format!("Gagal membuka DB: {}", e);
            }
        }
    }

    pub fn buat_db_baru(&mut self, ctx: &egui::Context) {
        if let Some(mut path) = rfd::FileDialog::new()
            .set_title("Buat Database SQLite Baru")
            .add_filter("SQLite Database", &["db", "sqlite"])
            .set_file_name("catatan_baru.db")
            .save_file()
        {
            if path.extension().is_none() {
                path.set_extension("db");
            }
            let path_str = path.to_string_lossy().to_string();
            self.ganti_database(&path_str, ctx);
            self.status_db = format!("DB baru dibuat: {}", Self::label_db(&path_str));
        }
    }

    pub fn buka_db_eksternal(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Pilih File Database SQLite (.db)")
            .add_filter("SQLite Database", &["db", "sqlite", "sqlite3"])
            .pick_file()
        {
            let path_str = path.to_string_lossy().to_string();
            self.ganti_database(&path_str, ctx);
        }
    }

    pub fn ekspor_db_full(&mut self) {
        let default_nama = format!(
            "backup_{}",
            Path::new(&self.db.path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("db_kangajo.db")
        );

        if let Some(mut path) = rfd::FileDialog::new()
            .set_title("Ekspor Full Database (Utuh 100%)")
            .add_filter("SQLite Database", &["db"])
            .set_file_name(&default_nama)
            .save_file()
        {
            if path.extension().is_none() {
                path.set_extension("db");
            }
            let tujuan = path.to_string_lossy().to_string();
            if tujuan == self.db.path {
                self.status_db = String::from("Pilih nama file berbeda untuk ekspor.");
                return;
            }

            match self.db.ekspor_full(&tujuan) {
                Ok(_) => {
                    self.status_db = format!(
                        "Ekspor full sukses ({} folder, {} catatan) -> {}",
                        self.semua_kategori.len(),
                        self.semua_catatan.len(),
                        path.file_name().and_then(|n| n.to_str()).unwrap_or(&tujuan)
                    );
                }
                Err(e) => {
                    self.status_db = format!("Gagal ekspor: {}", e);
                }
            }
        }
    }

    pub fn impor_isi_db(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Impor & Gabung Isi dari File DB Lain")
            .add_filter("SQLite Database", &["db", "sqlite", "sqlite3"])
            .pick_file()
        {
            let sumber = path.to_string_lossy().to_string();
            if Self::normalisasi_path(&sumber) == self.db.path {
                self.status_db = String::from("Tidak bisa mengimpor dari DB yang sedang aktif.");
                return;
            }

            match self.db.impor_dari_db(&sumber) {
                Ok((jml_kat, jml_cat)) => {
                    self.muat_ulang_data();
                    self.status_db = format!(
                        "Impor selesai: +{} folder & +{} catatan digabungkan.",
                        jml_kat, jml_cat
                    );
                }
                Err(e) => {
                    self.status_db = format!("Gagal impor DB: {}", e);
                }
            }
        }
    }

    pub fn hapus_dari_daftar_db(&mut self, target: &str) {
        if target == Self::path_db_utama() || target == self.db.path {
            return;
        }
        self.daftar_db.retain(|p| p != target);
        self.simpan_konfig_db();
        self.status_db = String::from("DB dihapus dari daftar pilihan (file asli tetap aman).");
    }

    pub fn muat_ulang_data(&mut self) {
        self.semua_kategori = self.db.ambil_semua_kategori();
        self.semua_catatan = self.db.ambil_semua_catatan();
    }

    pub fn atur_ukuran_jendela(&self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));

        if !self.widget_terbuka {
            ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(76.0, 76.0)));
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                egui::WindowLevel::AlwaysOnTop,
            ));
        } else if self.detail_terbuka {
            ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(920.0, 620.0)));
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                egui::WindowLevel::AlwaysOnTop,
            ));
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(540.0, 620.0)));
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                egui::WindowLevel::AlwaysOnTop,
            ));
        }
    }

    pub fn nama_kategori_aktif(&self) -> String {
        if let Some(id) = self.kategori_aktif_id {
            if let Some(kat) = self.semua_kategori.iter().find(|k| k.id == id) {
                return kat.nama.clone();
            }
        }
        String::from("-")
    }

    pub fn path_kategori(&self, kategori_id: i32) -> String {
        let mut bagian = Vec::new();
        let mut curr = Some(kategori_id);
        while let Some(id) = curr {
            if let Some(k) = self.semua_kategori.iter().find(|item| item.id == id) {
                bagian.push(k.nama.clone());
                curr = k.parent_id;
            } else {
                break;
            }
        }
        bagian.reverse();
        bagian.join(" > ")
    }

    pub fn cocok_huruf(teks: &str, huruf: char) -> bool {
        let pertama = teks.trim().chars().next().map(|c| c.to_ascii_uppercase());
        match pertama {
            Some(c) if huruf == '#' => !c.is_ascii_alphabetic(),
            Some(c) => c == huruf,
            None => false,
        }
    }

    pub fn tambah_kategori(&mut self, sebagai_sub: bool) {
        let nama = self.input_nama_kategori.trim().to_string();
        if nama.is_empty() {
            self.status = String::from("Nama kategori belum diisi.");
            return;
        }
        let parent_id = if sebagai_sub {
            self.kategori_aktif_id
        } else {
            None
        };

        if let Ok(id_baru) = self.db.tambah_kategori(parent_id, &nama) {
            if let Some(pid) = parent_id {
                self.kategori_terbuka.insert(pid);
            }
            self.kategori_terbuka.insert(id_baru);
            self.kategori_aktif_id = Some(id_baru);
            self.filter_huruf = None;
            self.input_nama_kategori.clear();
            self.tampil_form_kategori = false;
            self.muat_ulang_data();
            self.status = format!("Folder '{}' dibuat.", nama);
        }
    }

    pub fn hapus_kategori_aktif(&mut self, ctx: &egui::Context) {
        if let Some(id) = self.kategori_aktif_id {
            if self.db.hapus_kategori(id).is_ok() {
                self.kategori_terbuka.remove(&id);
                self.konfirmasi_hapus_folder = false;
                self.muat_ulang_data();

                self.kategori_aktif_id = self.semua_kategori.first().map(|k| k.id);

                if let Some(cat_id) = self.catatan_terpilih_id {
                    let masih_ada = self.semua_catatan.iter().any(|c| c.id == cat_id);
                    if !masih_ada {
                        self.tutup_detail(ctx);
                    }
                }
                self.status = String::from("Folder dan seluruh isinya dihapus.");
            }
        }
    }

    pub fn buka_detail_catatan(&mut self, item: &Catatan, ctx: &egui::Context) {
        self.catatan_terpilih_id = Some(item.id);
        self.kategori_aktif_id = Some(item.kategori_id);
        self.input_judul = item.judul.clone();
        self.input_keyword = item.keyword.clone();
        self.input_penjelasan = item.penjelasan.clone();
        self.input_kode = item.kode.clone();
        self.mode_edit = false;
        self.detail_terbuka = true;
        self.status = String::from("Siap.");
        self.pesan_alert = None;
        self.atur_ukuran_jendela(ctx);
    }

    pub fn mulai_tambah_baru(&mut self, ctx: &egui::Context) {
        if self.semua_kategori.is_empty() {
            self.tampil_form_kategori = true;
            self.status = String::from("Buat folder terlebih dahulu.");
            return;
        }
        self.catatan_terpilih_id = None;
        self.input_judul.clear();
        self.input_keyword.clear();
        self.input_penjelasan.clear();
        self.input_kode.clear();
        self.mode_edit = true;
        self.detail_terbuka = true;
        self.pesan_alert = None;
        self.status = format!("Menambah di {}", self.nama_kategori_aktif());
        self.atur_ukuran_jendela(ctx);
    }

    pub fn tutup_detail(&mut self, ctx: &egui::Context) {
        self.detail_terbuka = false;
        self.mode_edit = false;
        self.catatan_terpilih_id = None;
        self.pesan_alert = None;
        self.atur_ukuran_jendela(ctx);
    }

    pub fn simpan_catatan(&mut self) {
        let judul_kosong = self.input_judul.trim().is_empty();
        let keyword_kosong = self.input_keyword.trim().is_empty();

        if judul_kosong && keyword_kosong {
            self.pesan_alert = Some(String::from("Peringatan: Judul dan Keyword wajib diisi!"));
            return;
        } else if judul_kosong {
            self.pesan_alert = Some(String::from("Peringatan: Judul wajib diisi!"));
            return;
        } else if keyword_kosong {
            self.pesan_alert = Some(String::from("Peringatan: Keyword wajib diisi!"));
            return;
        }

        self.pesan_alert = None;

        if let Some(id) = self.catatan_terpilih_id {
            match self.db.perbarui_catatan(
                id,
                &self.input_judul,
                &self.input_keyword,
                &self.input_penjelasan,
                &self.input_kode,
            ) {
                Ok(_) => {
                    self.mode_edit = false;
                    self.status = String::from("Perubahan disimpan.");
                }
                Err(e) => {
                    self.status = format!("Gagal update: {}", e);
                    return;
                }
            }
        } else {
            match self.db.tambah_catatan(
                self.kategori_aktif_id,
                &self.input_judul,
                &self.input_keyword,
                &self.input_penjelasan,
                &self.input_kode,
            ) {
                Ok((id_baru, kat_valid)) => {
                    self.catatan_terpilih_id = Some(id_baru);
                    self.kategori_aktif_id = Some(kat_valid);
                    self.kategori_terbuka.insert(kat_valid);
                    self.mode_edit = false;
                    self.status = String::from("Catatan baru tersimpan.");
                }
                Err(e) => {
                    self.status = format!("Gagal simpan: {}", e);
                    return;
                }
            }
        }
        self.muat_ulang_data();
    }

    pub fn hapus_catatan(&mut self, ctx: &egui::Context) {
        if let Some(id) = self.catatan_terpilih_id {
            if self.db.hapus_catatan(id).is_ok() {
                self.muat_ulang_data();
                self.tutup_detail(ctx);
                self.status = String::from("Catatan dihapus.");
            }
        }
    }
}

impl eframe::App for KangajoDocsApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if !self.widget_terbuka {
            ui_widget::render_widget_bulat(self, ui);
            return;
        }

        if ui
            .ctx()
            .input(|i| i.key_pressed(egui::Key::F11) || i.key_pressed(egui::Key::Escape))
        {
            let sedang_fullscreen = ui
                .ctx()
                .input(|i| i.viewport().fullscreen.unwrap_or(false));
            if sedang_fullscreen {
                self.atur_ukuran_jendela(ui.ctx());
            } else if ui.ctx().input(|i| i.key_pressed(egui::Key::F11)) {
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
            }
        }

        if !self.detail_terbuka {
            egui::CentralPanel::default().show(ui, |ui| {
                ui_menu::render_menu_navigasi(self, ui);
            });
            return;
        }

        egui::Panel::left("panel_menu_kd")
            .default_size(360.0)
            .min_size(260.0)
            .resizable(true)
            .show(ui, |ui| {
                ui_menu::render_menu_navigasi(self, ui);
            });

        ui_detail::render_panel_detail(self, ui);
    }
}

# Kangajo Docs (KD)

**Kangajo Docs** adalah aplikasi manajemen catatan dan potongan kode (_snippet manager_) berbasis desktop yang ringan, cepat, dan portabel. Dibangun menggunakan **Rust (`eframe`/`egui`)** dan **SQLite**, aplikasi ini hadir sebagai _floating widget_ yang dapat dikecilkan menjadi ikon bulat di layar dan dibuka kapan saja tanpa mengganggu alur kerja.

---

## Fitur Utama

- **Mode Floating Widget & Panel Penuh:** Dapat dikecilkan menjadi tombol bulat melayang (`KD`) di atas jendela lain (_Always on Top_) atau diperluas menjadi tampilan daftar dan editor catatan.
- **Struktur Folder Bertingkat:** Mendukung pembuatan kategori utama dan sub-kategori tanpa batas untuk mengelompokkan dokumentasi maupun _snippet_ kode.
- **Pencarian Cepat & Filter Abjad:** Cari catatan berdasarkan judul atau _keyword_, serta saring daftar folder dan file secara instan menggunakan bilah indeks `A–Z` dan `#`.
- **Manajemen Multi-Database SQLite:**
  - Mendukung penyimpanan terpisah antara aplikasi dan file database (`.db`), sehingga aman diletakkan di folder sinkronisasi cloud seperti **Google Drive** atau **OneDrive**.
  - Menggunakan mode jurnal tunggal (`PRAGMA journal_mode = DELETE`) untuk mencegah konflik file sementara (`-wal` / `-shm`) saat sinkronisasi cloud.
  - **Kelola DB Lengkap:** Buat database baru, buka database eksternal, pindah antar-database lewat menu _dropdown_, **Ekspor Full** (salinan utuh 100% via `VACUUM INTO`), dan **Impor Isi DB** (menggabungkan struktur folder dan catatan dari file `.db` lain).

---

## Cara Menggunakan

### 1. Melalui File Rilis (Direkomendasikan)

Unduh file rilis terbaru untuk sistem operasi Anda dari halaman **[Releases](../../releases)**:

- **Linux (Debian / Ubuntu):**
  Unduh paket `.deb` (atau file biner `kangajo_docs`), lalu instal melalui pengelola paket atau terminal:
  ```bash
  sudo apt install ./kangajo_docs_*.deb
  ```

````

Aplikasi **Kangajo Docs** beserta ikon **KD** akan langsung muncul di menu aplikasi tanpa membuka jendela terminal.

* **Windows:**
Unduh file installer `.msi` atau `kangajo_docs.exe`, lalu jalankan seperti aplikasi desktop biasa.

### 2. Menggunakan Database di Google Drive / Cloud

1. Buka aplikasi **Kangajo Docs**, lalu klik tombol **Kelola DB**.
2. Pilih **DB Baru** untuk membuat file `.db` langsung di dalam folder Google Drive Anda, atau pilih **Buka DB** untuk membuka file `.db` yang sudah ada.
3. Saat berpindah ke komputer lain, cukup unduh aplikasi rilis dan arahkan kembali lewat **Buka DB** ke file `.db` di folder Google Drive Anda.

---

## Kompilasi dari Kode Sumber (*Build from Source*)

Pastikan **Rust & Cargo** sudah terpasang di sistem Anda:

```bash
# Clone repositori
git clone [https://github.com/abduljohar11/kangajo_docs.git](https://github.com/abduljohar11/kangajo_docs.git)
cd kangajo_docs

# Jalankan mode pengembangan
cargo run

# Atau kompilasi rilis optimal
cargo build --release

````

Untuk pemasangan otomatis ke menu aplikasi di Linux (beserta ikon **KD**), jalankan skrip instalasi yang tersedia:

```bash
chmod +x install_linux.sh
./install_linux.sh

```

---

## Lisensi

Proyek ini dilisensikan di bawah [MIT License](https://www.google.com/search?q=LICENSE).
EOF

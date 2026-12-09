use crate::models::{Catatan, Kategori};
use rusqlite::{params, Connection, Result};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub struct Database {
    conn: Connection,
    pub path: String,
}

impl Database {
    pub fn buka(path: &str) -> Result<Self> {
        if let Some(parent) = Path::new(path).parent() {
            if !parent.as_os_str().is_empty() {
                let _ = fs::create_dir_all(parent);
            }
        }

        let conn = Connection::open(path)?;
        conn.execute_batch(
            "PRAGMA journal_mode = DELETE;
             PRAGMA synchronous = FULL;
             PRAGMA foreign_keys = ON;

             CREATE TABLE IF NOT EXISTS kategori (
                 id        INTEGER PRIMARY KEY AUTOINCREMENT,
                 parent_id INTEGER REFERENCES kategori(id) ON DELETE CASCADE,
                 nama      TEXT NOT NULL
             );

             CREATE TABLE IF NOT EXISTS catatan (
                 id          INTEGER PRIMARY KEY AUTOINCREMENT,
                 kategori_id INTEGER NOT NULL REFERENCES kategori(id) ON DELETE CASCADE,
                 judul       TEXT NOT NULL,
                 keyword     TEXT NOT NULL,
                 penjelasan  TEXT NOT NULL DEFAULT '',
                 kode        TEXT NOT NULL DEFAULT ''
             );

             CREATE INDEX IF NOT EXISTS idx_catatan_kategori ON catatan(kategori_id);
             CREATE INDEX IF NOT EXISTS idx_catatan_keyword  ON catatan(keyword);",
        )?;

        let _ = conn.execute(
            "ALTER TABLE catatan ADD COLUMN penjelasan TEXT NOT NULL DEFAULT ''",
            [],
        );
        let _ = conn.execute(
            "ALTER TABLE catatan ADD COLUMN kode TEXT NOT NULL DEFAULT ''",
            [],
        );

        let punya_kolom_isi: i32 = conn
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('catatan') WHERE name = 'isi'",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);

        if punya_kolom_isi > 0 {
            conn.execute_batch(
                "PRAGMA foreign_keys = OFF;
                 BEGIN TRANSACTION;
                 CREATE TABLE catatan_baru (
                     id          INTEGER PRIMARY KEY AUTOINCREMENT,
                     kategori_id INTEGER NOT NULL REFERENCES kategori(id) ON DELETE CASCADE,
                     judul       TEXT NOT NULL,
                     keyword     TEXT NOT NULL,
                     penjelasan  TEXT NOT NULL DEFAULT '',
                     kode        TEXT NOT NULL DEFAULT ''
                 );
                 INSERT INTO catatan_baru (id, kategori_id, judul, keyword, penjelasan, kode)
                 SELECT id, kategori_id, judul, keyword, penjelasan,
                        CASE WHEN kode = '' THEN COALESCE(isi, '') ELSE kode END
                 FROM catatan;
                 DROP TABLE catatan;
                 ALTER TABLE catatan_baru RENAME TO catatan;
                 CREATE INDEX IF NOT EXISTS idx_catatan_kategori ON catatan(kategori_id);
                 CREATE INDEX IF NOT EXISTS idx_catatan_keyword  ON catatan(keyword);
                 COMMIT;
                 PRAGMA foreign_keys = ON;",
            )?;
        }

        Ok(Self {
            conn,
            path: path.to_string(),
        })
    }

    /// Ekspor database 100% utuh ke file .db baru menggunakan VACUUM INTO
    pub fn ekspor_full(&self, tujuan_path: &str) -> Result<()> {
        if Path::new(tujuan_path).exists() {
            let _ = fs::remove_file(tujuan_path);
        }
        let _ = self.conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
        let escaped = tujuan_path.replace('\'', "''");
        let sql = format!("VACUUM INTO '{}';", escaped);
        self.conn.execute_batch(&sql)?;
        Ok(())
    }

    /// Impor seluruh folder, sub-folder, dan catatan dari file .db lain ke database aktif
    pub fn impor_dari_db(&mut self, sumber_path: &str) -> Result<(usize, usize)> {
        let sumber = Database::buka(sumber_path)?;
        let kat_sumber = sumber.ambil_semua_kategori();
        let cat_sumber = sumber.ambil_semua_catatan();

        let tx = self.conn.transaction()?;
        let mut peta_kat: HashMap<i32, i32> = HashMap::new();
        let mut sisa: Vec<Kategori> = kat_sumber;

        // Sisipkan kategori bertahap dari root ke sub-kategori agar parent_id tetap utuh
        while !sisa.is_empty() {
            let mut belum_diproses = Vec::new();
            let mut ada_kemajuan = false;

            for k in sisa {
                match k.parent_id {
                    None => {
                        tx.execute(
                            "INSERT INTO kategori (parent_id, nama) VALUES (NULL, ?1)",
                            params![k.nama],
                        )?;
                        peta_kat.insert(k.id, tx.last_insert_rowid() as i32);
                        ada_kemajuan = true;
                    }
                    Some(pid) => {
                        if let Some(&pid_baru) = peta_kat.get(&pid) {
                            tx.execute(
                                "INSERT INTO kategori (parent_id, nama) VALUES (?1, ?2)",
                                params![pid_baru, k.nama],
                            )?;
                            peta_kat.insert(k.id, tx.last_insert_rowid() as i32);
                            ada_kemajuan = true;
                        } else {
                            belum_diproses.push(k);
                        }
                    }
                }
            }

            if !ada_kemajuan {
                // Fallback jika ada parent yatim
                for k in belum_diproses {
                    tx.execute(
                        "INSERT INTO kategori (parent_id, nama) VALUES (NULL, ?1)",
                        params![k.nama],
                    )?;
                    peta_kat.insert(k.id, tx.last_insert_rowid() as i32);
                }
                break;
            }
            sisa = belum_diproses;
        }

        let mut jumlah_catatan = 0usize;
        for c in &cat_sumber {
            if let Some(&kat_baru) = peta_kat.get(&c.kategori_id) {
                tx.execute(
                    "INSERT INTO catatan (kategori_id, judul, keyword, penjelasan, kode) VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![kat_baru, c.judul, c.keyword, c.penjelasan, c.kode],
                )?;
                jumlah_catatan += 1;
            }
        }

        tx.commit()?;
        Ok((peta_kat.len(), jumlah_catatan))
    }

    pub fn ambil_semua_kategori(&self) -> Vec<Kategori> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, parent_id, nama FROM kategori ORDER BY nama COLLATE NOCASE ASC")
            .unwrap();
        let rows = stmt
            .query_map([], |row| {
                Ok(Kategori {
                    id: row.get(0)?,
                    parent_id: row.get(1)?,
                    nama: row.get(2)?,
                })
            })
            .unwrap();
        let mut list: Vec<Kategori> = rows.filter_map(|r| r.ok()).collect();
        list.sort_by(|a, b| a.nama.to_lowercase().cmp(&b.nama.to_lowercase()));
        list
    }

    pub fn ambil_semua_catatan(&self) -> Vec<Catatan> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT c.id, c.kategori_id, k.nama, c.judul, c.keyword, c.penjelasan, c.kode
                 FROM catatan c
                 JOIN kategori k ON c.kategori_id = k.id
                 ORDER BY c.judul COLLATE NOCASE ASC",
            )
            .unwrap();
        let rows = stmt
            .query_map([], |row| {
                Ok(Catatan {
                    id: row.get(0)?,
                    kategori_id: row.get(1)?,
                    nama_kategori: row.get(2)?,
                    judul: row.get(3)?,
                    keyword: row.get(4)?,
                    penjelasan: row.get(5)?,
                    kode: row.get(6)?,
                })
            })
            .unwrap();
        let mut list: Vec<Catatan> = rows.filter_map(|r| r.ok()).collect();
        list.sort_by(|a, b| a.judul.to_lowercase().cmp(&b.judul.to_lowercase()));
        list
    }

    pub fn pastikan_kategori_valid(&self, kandidat_id: Option<i32>) -> Result<i32> {
        if let Some(id) = kandidat_id {
            let ada: i32 = self.conn.query_row(
                "SELECT COUNT(*) FROM kategori WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )?;
            if ada > 0 {
                return Ok(id);
            }
        }

        self.conn.query_row(
            "SELECT id FROM kategori ORDER BY nama COLLATE NOCASE ASC LIMIT 1",
            [],
            |row| row.get(0),
        )
    }

    pub fn tambah_kategori(&self, parent_id: Option<i32>, nama: &str) -> Result<i32> {
        self.conn.execute(
            "INSERT INTO kategori (parent_id, nama) VALUES (?1, ?2)",
            params![parent_id, nama],
        )?;
        Ok(self.conn.last_insert_rowid() as i32)
    }

    pub fn hapus_kategori(&self, id: i32) -> Result<()> {
        self.conn.execute("PRAGMA foreign_keys = ON;", [])?;
        self.conn
            .execute("DELETE FROM kategori WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn tambah_catatan(
        &self,
        kategori_id: Option<i32>,
        judul: &str,
        keyword: &str,
        penjelasan: &str,
        kode: &str,
    ) -> Result<(i32, i32)> {
        let kat_valid = self.pastikan_kategori_valid(kategori_id)?;
        self.conn.execute(
            "INSERT INTO catatan (kategori_id, judul, keyword, penjelasan, kode) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![kat_valid, judul, keyword, penjelasan, kode],
        )?;
        Ok((self.conn.last_insert_rowid() as i32, kat_valid))
    }

    pub fn perbarui_catatan(
        &self,
        id: i32,
        judul: &str,
        keyword: &str,
        penjelasan: &str,
        kode: &str,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE catatan SET judul = ?1, keyword = ?2, penjelasan = ?3, kode = ?4 WHERE id = ?5",
            params![judul, keyword, penjelasan, kode, id],
        )?;
        Ok(())
    }

    pub fn hapus_catatan(&self, id: i32) -> Result<()> {
        self.conn
            .execute("DELETE FROM catatan WHERE id = ?1", params![id])?;
        Ok(())
    }
}

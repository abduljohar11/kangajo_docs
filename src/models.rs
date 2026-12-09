#[derive(Clone)]
pub struct Kategori {
    pub id: i32,
    pub parent_id: Option<i32>,
    pub nama: String,
}

#[derive(Clone)]
pub struct Catatan {
    pub id: i32,
    pub kategori_id: i32,
    pub nama_kategori: String,
    pub judul: String,
    pub keyword: String,
    pub penjelasan: String,
    pub kode: String,
}

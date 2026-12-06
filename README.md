# Rust CRUD API — Arsitektur MVC (No ORM / Raw SQL)

Projek ini adalah referensi belajar membangun REST API CRUD menggunakan bahasa pemrograman **Rust** dengan arsitektur **MVC (Model-View-Controller)** dan **tanpa ORM** (menggunakan Raw SQL melalui crate `sqlx` + database SQLite).

## Teknologi yang Digunakan

- **Web Framework**: `axum` (0.7) + `tokio`
- **Database & Raw SQL**: `sqlx` (0.8) dengan driver `sqlite` (tanpa ORM, query SQL ditulis langsung)
- **Serialisasi JSON**: `serde` & `serde_json`
- **Konfigurasi & Logging**: `dotenvy`, `tracing`, `tracing-subscriber`

## Struktur Folder (MVC)

```text
├── Cargo.toml                        # Daftar dependensi & metadata projek
├── .env.example                      # Contoh environment variables
├── migrations/
│   └── 001_create_products.sql       # Skema tabel SQLite (Raw SQL)
└── src/
    ├── main.rs                       # Entrypoint aplikasi & setup server
    ├── config/
    │   ├── mod.rs
    │   └── database.rs               # Connection pool SQLite & eksekusi skema awal
    ├── models/                       # [M] MODEL: Struct data & Raw SQL queries
    │   ├── mod.rs
    │   └── product.rs
    ├── views/                        # [V] VIEW: Formatter respons JSON yang konsisten
    │   ├── mod.rs
    │   └── response.rs
    ├── controllers/                  # [C] CONTROLLER: Handler HTTP & validasi input
    │   ├── mod.rs
    │   └── product_controller.rs
    ├── routes/
    │   └── mod.rs                    # Pemetaan URL/method ke fungsi Controller
    └── errors/
        ├── mod.rs
        └── app_error.rs              # Penanganan error terpusat (IntoResponse)
```

### Penjelasan Alur MVC pada REST API

1. **Routes** (`src/routes/mod.rs`) menerima request HTTP dan meneruskannya ke **Controller**.
2. **Controller** (`src/controllers/product_controller.rs`) memvalidasi input request, memanggil method di **Model**, lalu membungkus hasilnya menggunakan **View**.
3. **Model** (`src/models/product.rs`) mengeksekusi query **Raw SQL** (`SELECT`, `INSERT`, `UPDATE`, `DELETE`) langsung ke SQLite via `sqlx::query` / `sqlx::query_as` dengan parameter binding (`?`) untuk mencegah SQL Injection.
4. **View** (`src/views/response.rs`) memformat output menjadi struktur JSON standar (`{ success, message, data }`).

## Cara Menjalankan

### 1. Pastikan Rust & Cargo sudah terinstal
Jika belum terinstal, instal melalui [rustup.rs](https://rustup.rs/) atau via terminal Windows (`winget`):
```powershell
winget install Rustlang.Rustup
```
Setelah instalasi selesai, buka ulang terminal lalu cek:
```powershell
rustc --version
cargo --version
```

### 2. Salin file `.env` (opsional)
```powershell
Copy-Item .env.example .env
```
*(Jika tidak disalin, aplikasi tetap berjalan dengan default `sqlite://data.db?mode=rwc` pada port `3000`.)*

### 3. Jalankan server
```powershell
cargo run
```
Server akan aktif di `http://localhost:3000` dan file database `data.db` otomatis dibuat.

## Daftar Endpoint & Contoh Uji Coba (`curl`)

| Method | Endpoint | Deskripsi |
| :--- | :--- | :--- |
| `GET` | `/health` | Cek status server |
| `GET` | `/api/products` | Ambil semua produk |
| `GET` | `/api/products/:id` | Ambil detail produk berdasarkan ID |
| `POST` | `/api/products` | Tambah produk baru |
| `PUT` | `/api/products/:id` | Update produk berdasarkan ID |
| `DELETE` | `/api/products/:id` | Hapus produk berdasarkan ID |

### Contoh Request (PowerShell / curl.exe)

**1. Tambah Produk (`POST /api/products`)**
```powershell
curl.exe -X POST http://localhost:3000/api/products `
  -H "Content-Type: application/json" `
  -d '{"name":"Keyboard Mechanical","description":"Switch tactile","price":750000,"stock":15}'
```

**2. Lihat Semua Produk (`GET /api/products`)**
```powershell
curl.exe http://localhost:3000/api/products
```

**3. Lihat Detail Produk (`GET /api/products/1`)**
```powershell
curl.exe http://localhost:3000/api/products/1
```

**4. Update Produk (`PUT /api/products/1`)**
```powershell
curl.exe -X PUT http://localhost:3000/api/products/1 `
  -H "Content-Type: application/json" `
  -d '{"price":725000,"stock":12}'
```

**5. Hapus Produk (`DELETE /api/products/1`)**
```powershell
curl.exe -X DELETE http://localhost:3000/api/products/1
```

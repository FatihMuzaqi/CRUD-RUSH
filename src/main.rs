mod config;
mod controllers;
mod errors;
mod models;
mod routes;
mod views;

use std::env;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    // Muat variabel lingkungan dari file .env jika tersedia
    dotenvy::dotenv().ok();

    // Inisialisasi logger
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rust_mvc_crud=debug,info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let database_url =
        env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://data.db?mode=rwc".to_string());
    let port = env::var("SERVER_PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("0.0.0.0:{port}");

    // Inisialisasi koneksi SQLite dan jalankan migrasi awal
    let pool = config::database::init_db(&database_url)
        .await
        .expect("Gagal menghubungkan ke database SQLite");

    let app = routes::create_router(pool);

    tracing::info!("Server berjalan di http://localhost:{port}");

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Gagal melakukan bind ke alamat server");

    axum::serve(listener, app)
        .await
        .expect("Server berhenti karena error");
}

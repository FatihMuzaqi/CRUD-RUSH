use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};

/// Membuat connection pool ke SQLite dan menjalankan skema awal (tanpa ORM).
pub async fn init_db(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;

    // Jalankan SQL migrasi awal langsung saat aplikasi startup
    let migration_sql = include_str!("../../migrations/001_create_products.sql");
    sqlx::query(migration_sql).execute(&pool).await?;

    Ok(pool)
}

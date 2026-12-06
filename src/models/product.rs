use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

/// Model Product: merepresentasikan baris pada tabel `products` sekaligus
/// menampung query SQL mentah (Raw SQL) tanpa ORM.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub price: f64,
    pub stock: i64,
    pub created_at: String,
    pub updated_at: String,
}

/// Payload JSON untuk membuat produk baru (POST /api/products).
#[derive(Debug, Deserialize)]
pub struct CreateProductPayload {
    pub name: String,
    pub description: Option<String>,
    pub price: f64,
    pub stock: i64,
}

/// Payload JSON untuk memperbarui produk (PUT /api/products/:id).
/// Semua field opsional agar mendukung update sebagian maupun penuh.
#[derive(Debug, Deserialize)]
pub struct UpdateProductPayload {
    pub name: Option<String>,
    pub description: Option<String>,
    pub price: Option<f64>,
    pub stock: Option<i64>,
}

impl Product {
    /// Mengambil seluruh data produk dari database.
    pub async fn find_all(pool: &SqlitePool) -> Result<Vec<Self>, sqlx::Error> {
        let sql = "
            SELECT id, name, description, price, stock, created_at, updated_at
            FROM products
            ORDER BY id DESC
        ";

        sqlx::query_as::<_, Self>(sql).fetch_all(pool).await
    }

    /// Mengambil satu produk berdasarkan ID.
    pub async fn find_by_id(pool: &SqlitePool, id: i64) -> Result<Option<Self>, sqlx::Error> {
        let sql = "
            SELECT id, name, description, price, stock, created_at, updated_at
            FROM products
            WHERE id = ?
        ";

        sqlx::query_as::<_, Self>(sql)
            .bind(id)
            .fetch_optional(pool)
            .await
    }

    /// Menyimpan produk baru ke database dan mengembalikan data yang baru dibuat.
    pub async fn create(
        pool: &SqlitePool,
        payload: CreateProductPayload,
    ) -> Result<Self, sqlx::Error> {
        let sql = "
            INSERT INTO products (name, description, price, stock)
            VALUES (?, ?, ?, ?)
        ";

        let result = sqlx::query(sql)
            .bind(payload.name.trim())
            .bind(payload.description)
            .bind(payload.price)
            .bind(payload.stock)
            .execute(pool)
            .await?;

        let new_id = result.last_insert_rowid();

        Self::find_by_id(pool, new_id)
            .await?
            .ok_or(sqlx::Error::RowNotFound)
    }

    /// Memperbarui data produk berdasarkan ID. Mengembalikan `None` jika ID tidak ditemukan.
    pub async fn update(
        pool: &SqlitePool,
        id: i64,
        payload: UpdateProductPayload,
    ) -> Result<Option<Self>, sqlx::Error> {
        let Some(existing) = Self::find_by_id(pool, id).await? else {
            return Ok(None);
        };

        let name = payload
            .name
            .map(|n| n.trim().to_string())
            .unwrap_or(existing.name);
        let description = payload.description.or(existing.description);
        let price = payload.price.unwrap_or(existing.price);
        let stock = payload.stock.unwrap_or(existing.stock);

        let sql = "
            UPDATE products
            SET name = ?,
                description = ?,
                price = ?,
                stock = ?,
                updated_at = datetime('now')
            WHERE id = ?
        ";

        sqlx::query(sql)
            .bind(name)
            .bind(description)
            .bind(price)
            .bind(stock)
            .bind(id)
            .execute(pool)
            .await?;

        Self::find_by_id(pool, id).await
    }

    /// Menghapus produk berdasarkan ID. Mengembalikan `true` jika ada baris yang terhapus.
    pub async fn delete(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
        let sql = "DELETE FROM products WHERE id = ?";

        let result = sqlx::query(sql).bind(id).execute(pool).await?;

        Ok(result.rows_affected() > 0)
    }
}

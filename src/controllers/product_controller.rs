use axum::{
    extract::{Path, State},
    response::IntoResponse,
    Json,
};
use sqlx::SqlitePool;

use crate::{
    errors::AppError,
    models::product::{CreateProductPayload, Product, UpdateProductPayload},
    views::response,
};

/// GET /api/products - Menampilkan semua produk.
pub async fn index(State(pool): State<SqlitePool>) -> Result<impl IntoResponse, AppError> {
    let products = Product::find_all(&pool).await?;
    Ok(response::ok("Berhasil mengambil daftar produk", products))
}

/// GET /api/products/:id - Menampilkan detail satu produk berdasarkan ID.
pub async fn show(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    let product = Product::find_by_id(&pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Produk dengan ID {id} tidak ditemukan")))?;

    Ok(response::ok("Berhasil mengambil detail produk", product))
}

/// POST /api/products - Menambahkan produk baru.
pub async fn store(
    State(pool): State<SqlitePool>,
    Json(payload): Json<CreateProductPayload>,
) -> Result<impl IntoResponse, AppError> {
    if payload.name.trim().is_empty() {
        return Err(AppError::BadRequest("Nama produk wajib diisi".to_string()));
    }
    if payload.price < 0.0 {
        return Err(AppError::BadRequest(
            "Harga produk tidak boleh negatif".to_string(),
        ));
    }
    if payload.stock < 0 {
        return Err(AppError::BadRequest(
            "Stok produk tidak boleh negatif".to_string(),
        ));
    }

    let product = Product::create(&pool, payload).await?;
    Ok(response::created("Produk berhasil ditambahkan", product))
}

/// PUT /api/products/:id - Memperbarui data produk.
pub async fn update(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateProductPayload>,
) -> Result<impl IntoResponse, AppError> {
    if let Some(ref name) = payload.name {
        if name.trim().is_empty() {
            return Err(AppError::BadRequest(
                "Nama produk tidak boleh kosong".to_string(),
            ));
        }
    }
    if let Some(price) = payload.price {
        if price < 0.0 {
            return Err(AppError::BadRequest(
                "Harga produk tidak boleh negatif".to_string(),
            ));
        }
    }
    if let Some(stock) = payload.stock {
        if stock < 0 {
            return Err(AppError::BadRequest(
                "Stok produk tidak boleh negatif".to_string(),
            ));
        }
    }

    let updated = Product::update(&pool, id, payload)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Produk dengan ID {id} tidak ditemukan")))?;

    Ok(response::ok("Produk berhasil diperbarui", updated))
}

/// DELETE /api/products/:id - Menghapus produk berdasarkan ID.
pub async fn destroy(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    let deleted = Product::delete(&pool, id).await?;
    if !deleted {
        return Err(AppError::NotFound(format!(
            "Produk dengan ID {id} tidak ditemukan"
        )));
    }

    Ok(response::ok_empty("Produk berhasil dihapus"))
}

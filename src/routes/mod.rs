use axum::{routing::get, Router};
use sqlx::SqlitePool;

use crate::{controllers::product_controller, views::response};

/// Mendaftarkan seluruh route API dan menghubungkannya dengan Controller.
pub fn create_router(pool: SqlitePool) -> Router {
    Router::new()
        .route("/health", get(|| async { response::ok_empty("Server berjalan normal") }))
        .route(
            "/api/products",
            get(product_controller::index).post(product_controller::store),
        )
        .route(
            "/api/products/:id",
            get(product_controller::show)
                .put(product_controller::update)
                .delete(product_controller::destroy),
        )
        .with_state(pool)
}

mod admin_page;
mod check_password;
mod delete_file;
mod is_safe_name;
mod list_files;
mod upload_file;

use std::sync::Arc;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::middleware;
use axum::routing::{delete, get};
use tower_http::services::ServeDir;

/// Dossier où sont rangés les livrets (PDF + couvertures JPG).
pub const PDF_DIR: &str = "templates/pdf";

/// Taille max d'un envoi depuis la page admin (50 Mo).
const MAX_UPLOAD: usize = 50 * 1024 * 1024;

#[tokio::main]
async fn main() {
    let password = std::env::var("ADMIN_PASSWORD").unwrap_or_default();
    if password.trim().is_empty() {
        eprintln!("ADMIN_PASSWORD n'est pas défini : arrêt.");
        std::process::exit(1);
    }
    let password: Arc<str> = Arc::from(password.trim());

    // Tout ce qui est sous /admin passe par le mot de passe.
    let admin = Router::new()
        .route("/admin", get(admin_page::admin_page))
        .route(
            "/admin/files",
            get(list_files::list_files).post(upload_file::upload_file),
        )
        .route("/admin/files/{name}", delete(delete_file::delete_file))
        .layer(DefaultBodyLimit::max(MAX_UPLOAD))
        .route_layer(middleware::from_fn_with_state(
            password,
            check_password::check_password,
        ));

    // Le reste : le site public.
    // templates/ est servi à la racine (/, /eleve.html, /pdf/...)
    // et static/ sous /static (les "../static/..." des pages y arrivent).
    let app = Router::new()
        .merge(admin)
        .nest_service("/static", ServeDir::new("static"))
        .fallback_service(ServeDir::new("templates"));

    // 127.0.0.1 : joignable seulement depuis le VPS lui-même (donc via Caddy).
    let address = std::env::var("ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
    let listener = tokio::net::TcpListener::bind(&address)
        .await
        .expect("impossible d'ouvrir le port");
    println!("Serveur lancé sur http://{address}");
    axum::serve(listener, app).await.expect("le serveur s'est arrêté");
}

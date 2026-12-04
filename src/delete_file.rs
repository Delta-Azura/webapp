use axum::extract::Path;
use axum::http::StatusCode;

use crate::PDF_DIR;
use crate::is_safe_name::is_safe_name;

/// Supprime un fichier du dossier des livrets.
pub async fn delete_file(Path(name): Path<String>) -> Result<String, (StatusCode, String)> {
    if !is_safe_name(&name) {
        return Err((StatusCode::BAD_REQUEST, format!("Nom refusé : {name}")));
    }
    tokio::fs::remove_file(format!("{PDF_DIR}/{name}"))
        .await
        .map_err(|e| (StatusCode::NOT_FOUND, e.to_string()))?;
    Ok(format!("Supprimé : {name}"))
}

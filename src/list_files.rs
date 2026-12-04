use axum::http::StatusCode;

use crate::PDF_DIR;

/// Renvoie les noms des fichiers du dossier des livrets, un par ligne.
pub async fn list_files() -> Result<String, (StatusCode, String)> {
    let mut entries = tokio::fs::read_dir(PDF_DIR)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let mut names = Vec::new();
    while let Ok(Some(entry)) = entries.next_entry().await {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with('.') {
            names.push(name);
        }
    }
    names.sort();
    Ok(names.join("\n"))
}

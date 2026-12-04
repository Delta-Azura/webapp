use axum::extract::Multipart;
use axum::http::StatusCode;

use crate::PDF_DIR;
use crate::is_safe_name::is_safe_name;

/// Reçoit un ou plusieurs fichiers depuis la page admin.
/// Même nom qu'un fichier existant = il est remplacé.
pub async fn upload_file(mut multipart: Multipart) -> Result<String, (StatusCode, String)> {
    let mut saved = Vec::new();

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?
    {
        let Some(name) = field.file_name().map(str::to_string) else {
            continue;
        };
        if !is_safe_name(&name) {
            return Err((StatusCode::BAD_REQUEST, format!("Nom refusé : {name}")));
        }
        let data = field
            .bytes()
            .await
            .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

        // On écrit dans un fichier temporaire puis on renomme :
        // si l'envoi plante au milieu, l'ancien livret reste intact.
        let temporary = format!("{PDF_DIR}/.{name}.tmp");
        let target = format!("{PDF_DIR}/{name}");
        let error = |e: std::io::Error| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
        tokio::fs::write(&temporary, &data).await.map_err(error)?;
        tokio::fs::rename(&temporary, &target).await.map_err(error)?;

        saved.push(name);
    }

    if saved.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Aucun fichier reçu".to_string()));
    }
    Ok(format!("Enregistré : {}", saved.join(", ")))
}

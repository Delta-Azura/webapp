use axum::response::Html;

/// La page admin est intégrée au binaire : elle n'est pas dans templates/,
/// donc impossible de l'ouvrir sans passer par le mot de passe.
pub async fn admin_page() -> Html<&'static str> {
    Html(include_str!("../admin/index.html"))
}

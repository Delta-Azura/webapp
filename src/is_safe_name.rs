/// Accepte seulement des noms simples : lettres, chiffres, - _ .
/// pas de "/" ni de nom caché, et une extension pdf / jpg / jpeg / png.
/// Ça empêche d'écrire ou supprimer en dehors de templates/pdf.
pub fn is_safe_name(name: &str) -> bool {
    let allowed = name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.');
    let lower = name.to_ascii_lowercase();
    let good_extension = [".pdf", ".jpg", ".jpeg", ".png"]
        .iter()
        .any(|ext| lower.ends_with(ext));

    allowed && good_extension && !name.starts_with('.') && name.len() <= 120
}

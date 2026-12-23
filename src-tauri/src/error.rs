use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("La nota ya no existe")]
    NoteNotFound,
    #[error("{0}")]
    Invalid(String),
    #[error("No se pudo guardar en el disco: {0}")]
    Io(#[from] std::io::Error),
    #[error("No se pudieron preparar los datos: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Error de ventana: {0}")]
    Window(#[from] tauri::Error),
    #[error("No se pudo cambiar el inicio automático: {0}")]
    Autostart(String),
}

pub type Result<T> = std::result::Result<T, AppError>;

// Tauri devuelve los errores al frontend serializados: basta con el mensaje.
impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

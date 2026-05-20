use std::collections::HashMap;
use std::sync::OnceLock;

/// Diccionario global de nombres inmutables extraídos del XML de BO2.
/// Se carga una sola vez y permanece en memoria para consultas O(1) de Identifiers (i32) a Nombres (String).
static NAMES_DB: OnceLock<HashMap<i32, String>> = OnceLock::new();

/// Inicializa o retorna la DB de nombres cargando el JSON incrustado.
pub fn get_names_db() -> &'static HashMap<i32, String> {
    NAMES_DB.get_or_init(|| {
        let json_bytes = include_bytes!("../assets/names.json");
        serde_json::from_slice(json_bytes).unwrap_or_else(|_| HashMap::new())
    })
}

/// Obtiene el nombre real de un identifier dado.
pub fn get_name_for_id(identifier: i32) -> Option<String> {
    let db = get_names_db();
    db.get(&identifier).cloned()
}

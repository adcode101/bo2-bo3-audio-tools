/// Módulo `format` — Core de lectura/escritura de archivos SABS/SABL.
///
/// Estructura de módulos:
/// - `constants`: Constantes del formato binario (magic, versiones, tamaños).
/// - `types`: Estructuras de datos (SndAliasBank, SndAssetBankEntry, AudioFormat).
/// - `error`: Tipos de error específicos del formato.
/// - `reader`: Lector binario (parsing de SABS/SABL).
/// - `writer`: Escritor binario (serialización de SABS/SABL).

pub mod constants;
pub mod error;
pub mod types;
pub mod reader;
pub mod writer;

// Re-exportar los tipos más usados para acceso ergonómico
pub use types::{SndAliasBank, SndAssetBankEntry, AudioFormat, AudioData, GameVersion};
pub use error::{SndError, SndResult};

/// Módulo `replacement` — Lógica de reemplazo de audio (individual y por lotes).
///
/// Estructura:
/// - `single`: Reemplazo individual (traduce la lógica de MainForm.ReplaceAudio de C#)
/// - `batch`: Reemplazo por lotes con emparejamiento por orden (NUEVA FEATURE)

pub mod single;
pub mod batch;

pub use single::{replace_single_audio, ReplacementResult};
pub use batch::{
    replace_batch_audio, create_batch_replacements,
    BatchReplacement, BatchEntryResult, BatchResult, WriteMode,
};

/// Tipos de error para operaciones de lectura/escritura del formato SndAliasBank
/// y conversión/reemplazo de audio.
use thiserror::Error;

/// Errores que pueden ocurrir al parsear o escribir archivos SABS/SABL.
#[derive(Debug, Error)]
pub enum SndError {
    /// El archivo es más pequeño que el tamaño mínimo del header (0x800 bytes).
    #[error("El archivo es más pequeño que el tamaño del header ({size} < 0x800)")]
    FileTooSmall { size: u64 },

    /// El magic number no coincide con el esperado (0x23585532).
    #[error("Magic inválido: esperado 0x23585532, encontrado 0x{found:08X}")]
    InvalidMagic { found: u32 },

    /// La versión del archivo no es soportada.
    #[error("Versión no soportada: 0x{found:02X} (soportadas: T6=0x0E, T7=0x0F, IW7=0x04)")]
    UnsupportedVersion { found: u32 },

    /// El tamaño de entrada de audio del header no coincide con el esperado para la versión.
    #[error("Tamaño de entrada de audio inválido: esperado {expected}, encontrado {found}")]
    InvalidAudioEntrySize { expected: u32, found: u32 },

    /// El tamaño de entrada de checksum del header no coincide con el esperado (0x10).
    #[error("Tamaño de entrada de checksum inválido: esperado {expected}, encontrado {found}")]
    InvalidChecksumEntrySize { expected: u32, found: u32 },

    /// El tamaño de entrada de dependencia no coincide con el esperado (0x40).
    #[error("Tamaño de entrada de dependencia inválido: esperado {expected}, encontrado {found}")]
    InvalidDependencyEntrySize { expected: u32, found: u32 },

    /// Los offsets o longitudes del header apuntan fuera del archivo.
    #[error("Offset/longitud fuera de rango: {field} = {value}, tamaño del archivo = {file_size}")]
    OffsetOutOfRange {
        field: &'static str,
        value: i64,
        file_size: u64,
    },

    /// Formato de audio desconocido en una entrada.
    #[error("Formato de audio desconocido: 0x{found:02X}")]
    UnknownAudioFormat { found: u8 },

    /// Flag de sample rate fuera del rango válido (0-8).
    #[error("Flag de sample rate inválido: {flag} (debe ser 0-8)")]
    InvalidSampleRateFlag { flag: u8 },

    // ─── Errores de conversión (FFmpeg) ──────────────────────────────────────

    /// FFmpeg no fue encontrado en la ruta especificada.
    #[error("FFmpeg no encontrado en: {path}")]
    FfmpegNotFound { path: String },

    /// FFmpeg terminó con un código de error no-cero.
    #[error("FFmpeg falló (exit code {exit_code}): {stderr}")]
    FfmpegFailed { exit_code: i32, stderr: String },

    /// No se pudo parsear la duración del output de FFmpeg.
    #[error("No se pudo determinar la duración del audio")]
    DurationParseError,

    /// Formato de audio no soportado para reemplazo (ej: XMA4).
    #[error("Reemplazo de audio no soportado para formato: {format}")]
    UnsupportedFormatForReplacement { format: String },

    // ─── Errores de reemplazo ────────────────────────────────────────────────

    /// Índice de entrada fuera de rango.
    #[error("Índice de entrada {index} fuera de rango (total: {total})")]
    EntryIndexOutOfRange { index: usize, total: usize },

    /// Cantidad de archivos no coincide con cantidad de entries seleccionadas.
    #[error("Cantidad de archivos ({files}) no coincide con entries seleccionadas ({entries})")]
    BatchCountMismatch { files: usize, entries: usize },

    /// El audio convertido excede el tamaño del slot original (modo InPlace).
    #[error("Audio ({new_size} bytes) excede el slot original ({slot_size} bytes) para entry {entry_id}")]
    AudioExceedsSlot {
        entry_id: i32,
        new_size: usize,
        slot_size: usize,
    },

    /// Error de I/O subyacente.
    #[error("Error de I/O: {0}")]
    Io(#[from] std::io::Error),
}

/// Alias de Result que usa `SndError` como tipo de error.
pub type SndResult<T> = Result<T, SndError>;

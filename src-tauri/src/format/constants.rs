/// Constantes del formato binario SndAliasBank.
///
/// Traducción directa de `SndAliasConstants.cs`.
/// Todos los valores son idénticos al original en C# para garantizar
/// compatibilidad binaria byte-a-byte.

/// Magic number que identifica archivos SABS/SABL válidos.
/// En ASCII corresponde a "U2X#" (little-endian).
pub const MAGIC: u32 = 0x2358_5532;

// ─── Versiones de juegos soportadas ───────────────────────────────────────────

/// Call of Duty: Black Ops II (Treyarch engine T6)
pub const VERSION_T6: u32 = 0x0E;
/// Call of Duty: Black Ops III (Treyarch engine T7)
pub const VERSION_T7: u32 = 0x0F;
/// Call of Duty: Infinite Warfare (Infinity Ward engine IW7)
pub const VERSION_IW7: u32 = 0x04;

// ─── Tamaños de estructuras serializadas (en bytes) ──────────────────────────

/// Tamaño de un `SndAssetBankEntry` en formato T6.
/// Campos: identifier(4) + size(4) + offset(4) + sample_count(4)
///       + sample_rate_flag(1) + channel_count(1) + loop_flag(1) + format(1) = 20 bytes
pub const SIZE_OF_AUDIO_ENTRY_T6: u32 = 0x14;

/// Tamaño de un `SndAssetBankEntry` en formato T7.
/// Extiende T6 con pad(4) + unknown(8) y usa offset de 8 bytes = 36 bytes
pub const SIZE_OF_AUDIO_ENTRY_T7: u32 = 0x24;

/// Tamaño de un `SndAssetBankEntry` en formato IW7.
/// Estructura con campos desconocidos propios de IW engine = 44 bytes
pub const SIZE_OF_AUDIO_ENTRY_IW7: u32 = 0x2C;

/// Tamaño de una entrada de checksum MD5 (128 bits = 16 bytes).
pub const SIZE_OF_HASH_ENTRY: u32 = 0x10;

/// Tamaño de una entrada de dependencia/referencia (string fija de 64 bytes).
pub const SIZE_OF_STRING_ENTRY: u32 = 0x40;

/// Número máximo de Asset References (como #include directives).
pub const MAX_REFERENCE_COUNT: usize = 30;

/// Tamaño mínimo del header antes de la data de audio (alineado a 0x800).
pub const HEADER_ALIGNMENT: u64 = 0x800;

/// Tabla de sample rates indexada por flag (usada en T6/T7).
/// El byte `SampleRateFlag` es un índice en esta tabla.
pub const SAMPLE_RATE_TABLE: [u32; 9] = [
    8000, 12000, 16000, 24000, 32000, 44100, 48000, 96000, 192000,
];

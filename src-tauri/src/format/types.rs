/// Tipos de datos de las entradas de audio y el banco.
///
/// Traducción de `SndAssetBankEntry.cs`, `SndAliasBank.cs`, y `AudioFormat.cs`.
/// Se usa un diseño de enum con variantes tipadas en lugar de herencia de clases C#.
use serde::{Deserialize, Serialize};

use super::constants::SAMPLE_RATE_TABLE;

// ─── AudioFormat ─────────────────────────────────────────────────────────────
// Traducción exacta del enum C# `AudioFormat : byte`

/// Formato de codificación del audio empaquetado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum AudioFormat {
    /// PCM signed 16-bit little-endian
    Pcms16 = 0x00,
    /// XMA version 4 (Xbox)
    Xma4 = 0x04,
    /// MPEG Layer-3
    Mp3 = 0x05,
    /// Free Lossless Audio Codec
    Flac = 0x08,
}

impl AudioFormat {
    /// Crea un `AudioFormat` a partir de su valor de byte crudo.
    /// Retorna `None` si el valor no corresponde a un formato conocido.
    pub fn from_byte(value: u8) -> Option<Self> {
        match value {
            0x00 => Some(Self::Pcms16),
            0x04 => Some(Self::Xma4),
            0x05 => Some(Self::Mp3),
            0x08 => Some(Self::Flac),
            _ => None,
        }
    }
}

// ─── SampleRate helpers ──────────────────────────────────────────────────────

/// Convierte un flag de sample rate (índice 0-8) al valor real en Hz.
///
/// Equivalente a `SndAssetBankEntryT6.SampleRate { get }`.
pub fn sample_rate_from_flag(flag: u8) -> Option<u32> {
    SAMPLE_RATE_TABLE.get(flag as usize).copied()
}

/// Convierte un sample rate en Hz al flag/índice correspondiente.
///
/// Equivalente a `SndAssetBankEntryT6.SampleRate { set }`.
pub fn sample_rate_to_flag(sample_rate: u32) -> Option<u8> {
    SAMPLE_RATE_TABLE
        .iter()
        .position(|&sr| sr == sample_rate)
        .map(|i| i as u8)
}

// ─── AudioData ───────────────────────────────────────────────────────────────
// Reemplazo de la interfaz `IAudioData` y clase `AudioDataStream` de C#.
// En lugar de lectura lazy desde un Stream, usamos datos en memoria (`Vec<u8>`).
// Esto simplifica enormemente la lógica y evita problemas de lifetime con streams.

/// Datos de audio en memoria.
///
/// Reemplaza `IAudioData` / `AudioDataStream` de C#. En Rust manejamos
/// los datos como un `Vec<u8>` owned. La lectura lazy del archivo se
/// realiza durante el parsing (una sola vez) y luego todo vive en RAM.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AudioData {
    /// Bytes crudos del audio. Puede estar vacío si aún no se ha cargado.
    data: Vec<u8>,
}

impl AudioData {
    /// Crea un `AudioData` con los bytes proporcionados.
    pub fn new(data: Vec<u8>) -> Self {
        Self { data }
    }

    /// Crea un `AudioData` vacío.
    pub fn empty() -> Self {
        Self { data: Vec::new() }
    }

    /// Obtiene una referencia a los bytes de audio.
    pub fn get(&self) -> &[u8] {
        &self.data
    }

    /// Obtiene los bytes de audio de forma owned (consume el AudioData).
    pub fn into_inner(self) -> Vec<u8> {
        self.data
    }

    /// Reemplaza los datos de audio internos.
    pub fn replace(&mut self, new_data: Vec<u8>) {
        self.data = new_data;
    }

    /// Longitud en bytes de los datos de audio.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Indica si no hay datos de audio cargados.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

// ─── SndAssetBankEntry ───────────────────────────────────────────────────────
// Traducción de la jerarquía de clases C#:
//   SndAssetBankEntry (base) → SndAssetBankEntryT6 → SndAssetBankEntryT7
//                             → SndAssetBankEntryIW7
//
// En Rust, en lugar de herencia, usamos un enum `EntryVersion` para los campos
// específicos de cada versión, y un struct `SndAssetBankEntry` con los campos
// comunes + el enum de versión.

/// Campos específicos de la versión T6 (Black Ops II).
///
/// Layout binario (0x14 = 20 bytes):
/// ```text
/// [identifier: i32][size: i32][offset: i32][sample_count: i32]
/// [sample_rate_flag: u8][channel_count: u8][loop: u8][format: u8]
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntryFieldsT6 {
    /// Índice en `SAMPLE_RATE_TABLE`. Se convierte a Hz con `sample_rate_from_flag`.
    pub sample_rate_flag: u8,
}

/// Campos específicos de la versión T7 (Black Ops III).
/// Extiende T6 con campos adicionales.
///
/// Layout binario (0x24 = 36 bytes):
/// ```text
/// [identifier: i32][size: i32][sample_count: i32][pad: i32]
/// [offset: i64]
/// [sample_rate_flag: u8][channel_count: u8][loop: u8][format: u8]
/// [unknown: i64]
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntryFieldsT7 {
    /// Índice en `SAMPLE_RATE_TABLE`.
    pub sample_rate_flag: u8,
    /// Padding de 4 bytes leído justo después de sample_count.
    pub pad: i32,
    /// Campo no documentado de 8 bytes al final de la entrada.
    pub unknown: i64,
}

/// Campos específicos de la versión IW7 (Infinite Warfare).
///
/// Layout binario (0x2C = 44 bytes):
/// ```text
/// [identifier: i32][size: i32][unknown: i32][sample_count: i32]
/// [unknown2: i32][offset: i64]
/// [sample_rate: i32][channel_count: u8][loop: u8][format: u8]
/// [unknown3: 9 bytes]
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntryFieldsIW7 {
    /// Campo desconocido leído después de size.
    pub unknown: i32,
    /// Campo desconocido leído después de sample_count.
    pub unknown2: i32,
    /// 9 bytes desconocidos al final de la entrada.
    pub unknown3: [u8; 9],
    /// Sample rate directo en Hz (NO usa la tabla de flags como T6/T7).
    pub sample_rate: u32,
}

/// Variante que encapsula los campos específicos de cada versión del motor.
///
/// Reemplaza la jerarquía de herencia de C#:
/// - `SndAssetBankEntryT6 : SndAssetBankEntry`
/// - `SndAssetBankEntryT7 : SndAssetBankEntryT6`
/// - `SndAssetBankEntryIW7 : SndAssetBankEntry`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EntryVersion {
    T6(EntryFieldsT6),
    T7(EntryFieldsT7),
    IW7(EntryFieldsIW7),
}

/// Entrada de audio individual dentro de un SndAliasBank.
///
/// Equivale a `SndAssetBankEntry` (+ subclases) de C#.
/// Los campos comunes a todas las versiones están en el nivel superior,
/// y los campos específicos de cada versión están en `version_data`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SndAssetBankEntry {
    /// Identificador único de la entrada de audio.
    pub identifier: i32,

    /// Tamaño en bytes de los datos de audio.
    pub size: i32,

    /// Offset (posición en bytes) donde comienzan los datos de audio en el archivo.
    /// En T6 se almacena como i32, en T7/IW7 como i64.
    pub offset: i64,

    /// Número total de samples de audio.
    pub sample_count: i32,

    /// Número de canales de audio (1=mono, 2=stereo, etc.)
    pub channel_count: u8,

    /// Si el audio está en loop.
    pub loop_flag: bool,

    /// Formato de codificación del audio.
    pub format: AudioFormat,

    /// Campos específicos de la versión del motor.
    pub version_data: EntryVersion,

    /// Datos de audio en memoria (bytes crudos).
    /// Se usa `#[serde(skip)]` para no serializar los datos binarios
    /// pesados cuando se envían al frontend.
    #[serde(skip)]
    pub data: AudioData,
}

impl SndAssetBankEntry {
    /// Obtiene el sample rate en Hz, independientemente de la versión.
    ///
    /// - T6/T7: usa la tabla de sample rates indexada por flag.
    /// - IW7: usa el valor directo almacenado en la entrada.
    pub fn sample_rate(&self) -> Option<u32> {
        match &self.version_data {
            EntryVersion::T6(fields) => sample_rate_from_flag(fields.sample_rate_flag),
            EntryVersion::T7(fields) => sample_rate_from_flag(fields.sample_rate_flag),
            EntryVersion::IW7(fields) => Some(fields.sample_rate),
        }
    }

    /// Calcula la duración del audio en milisegundos.
    ///
    /// Equivalente a `SndAssetBankEntry.Duration { get }` de C#:
    /// `TimeSpan.FromMilliseconds(1000 * (float)SampleCount / SampleRate)`
    pub fn duration_ms(&self) -> Option<f64> {
        self.sample_rate()
            .map(|sr| 1000.0 * self.sample_count as f64 / sr as f64)
    }

    /// Establece la duración recalculando el sample count.
    ///
    /// Equivalente a `SndAssetBankEntry.Duration { set }`:
    /// `SampleCount = (int)(value.TotalMilliseconds * SampleRate / 1000)`
    pub fn set_duration_ms(&mut self, duration_ms: f64) {
        if let Some(sr) = self.sample_rate() {
            self.sample_count = (duration_ms * sr as f64 / 1000.0) as i32;
        }
    }
}

// ─── SndAliasBank ────────────────────────────────────────────────────────────
// Traducción de `SndAliasBank.cs` — el contenedor principal de todo el archivo.

/// Versión del motor (derivada del campo version del header).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameVersion {
    /// Black Ops II (Treyarch T6) — version 0x0E
    T6,
    /// Black Ops III (Treyarch T7) — version 0x0F
    T7,
    /// Infinite Warfare (IW7) — version 0x04
    IW7,
}

impl GameVersion {
    /// Crea un `GameVersion` a partir del valor crudo del header.
    pub fn from_raw(version: u32) -> Option<Self> {
        match version {
            super::constants::VERSION_T6 => Some(Self::T6),
            super::constants::VERSION_T7 => Some(Self::T7),
            super::constants::VERSION_IW7 => Some(Self::IW7),
            _ => None,
        }
    }

    /// Devuelve el valor crudo para escritura en el header.
    pub fn to_raw(self) -> u32 {
        match self {
            Self::T6 => super::constants::VERSION_T6,
            Self::T7 => super::constants::VERSION_T7,
            Self::IW7 => super::constants::VERSION_IW7,
        }
    }

    /// Devuelve el tamaño esperado de cada entrada de audio para esta versión.
    pub fn audio_entry_size(self) -> u32 {
        match self {
            Self::T6 => super::constants::SIZE_OF_AUDIO_ENTRY_T6,
            Self::T7 => super::constants::SIZE_OF_AUDIO_ENTRY_T7,
            Self::IW7 => super::constants::SIZE_OF_AUDIO_ENTRY_IW7,
        }
    }
}

/// Contenedor principal que representa un archivo SABS/SABL en memoria.
///
/// Equivalente a `SndAliasBank` de C#. Contiene toda la información
/// necesaria para leer, modificar y volver a escribir el archivo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SndAliasBank {
    /// Magic number (debe ser `MAGIC` = 0x23585532).
    pub magic: u32,

    /// Versión del motor de juego.
    pub version: GameVersion,

    /// Tamaño reportado de cada entrada de audio (validado contra la versión).
    pub size_of_audio_entry: u32,

    /// Tamaño de cada entrada de checksum (debe ser 0x10).
    pub size_of_checksum_entry: u32,

    /// Tamaño de cada entrada de dependencia/referencia (debe ser 0x40).
    pub size_of_dependency_entry: u32,

    /// Lista de entradas de audio.
    pub entries: Vec<SndAssetBankEntry>,

    /// Checksums MD5 (16 bytes cada uno) — uno por entrada.
    pub checksums: Vec<[u8; 16]>,

    /// Longitud total del archivo reportada en el header.
    pub length: i64,

    /// Offset al array de entries.
    pub offset_of_entries: i64,

    /// Offset al array de checksums.
    pub offset_of_checksums: i64,

    /// Identificador de enlace de assets (16 bytes).
    pub asset_link_identifier: [u8; 16],

    /// Referencias a otros bancos de assets (como #include).
    /// Máximo `MAX_REFERENCE_COUNT` entradas.
    pub asset_references: Vec<Option<String>>,

    /// Ruta del archivo fuente (para operaciones de guardado).
    #[serde(skip)]
    pub source_path: Option<String>,
}

impl SndAliasBank {
    /// Crea un `SndAliasBank` nuevo y vacío, típicamente llenado por el reader.
    pub fn new(version: GameVersion) -> Self {
        Self {
            magic: super::constants::MAGIC,
            version,
            size_of_audio_entry: version.audio_entry_size(),
            size_of_checksum_entry: super::constants::SIZE_OF_HASH_ENTRY,
            size_of_dependency_entry: super::constants::SIZE_OF_STRING_ENTRY,
            entries: Vec::new(),
            checksums: Vec::new(),
            length: 0,
            offset_of_entries: 0,
            offset_of_checksums: 0,
            asset_link_identifier: [0u8; 16],
            asset_references: Vec::new(),
            source_path: None,
        }
    }
}

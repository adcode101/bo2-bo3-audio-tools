/// Comandos Tauri — Puente entre frontend (React/TS) y backend (Rust).
///
/// Cada función `#[tauri::command]` es invocable desde JavaScript mediante
/// `invoke('command_name', { args })`.
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use serde::{Deserialize, Serialize};

use crate::converter::ffmpeg::FfmpegConverter;
use crate::format::reader;
use crate::format::writer;
use crate::format::types::{SndAliasBank, SndAssetBankEntry};
use crate::replacement::batch::{self, WriteMode};
use crate::replacement::single;
use crate::names;

// ─── Estado global de la aplicación ─────────────────────────────────────────

/// Estado compartido del banco de audio actualmente abierto.
/// Protegido por Mutex para acceso thread-safe desde comandos Tauri.
pub struct AppState {
    /// Banco de audio actualmente cargado.
    pub bank: Arc<Mutex<Option<SndAliasBank>>>,
    /// Ruta personalizada a FFmpeg (None = búsqueda automática).
    pub ffmpeg_custom_path: Mutex<Option<PathBuf>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            bank: Arc::new(Mutex::new(None)),
            ffmpeg_custom_path: Mutex::new(None),
        }
    }
}

// ─── DTOs para comunicación con el frontend ─────────────────────────────────

/// Información de una entry para mostrar en la UI.
#[derive(Debug, Serialize, Deserialize)]
pub struct EntryInfo {
    pub index: usize,
    pub identifier: i32,
    pub name: String,
    pub size: i32,
    pub offset: i64,
    pub format: String,
    pub sample_rate: Option<u32>,
    pub channel_count: u8,
    pub loop_flag: bool,
    pub duration_ms: Option<f64>,
    pub checksum: String,
}

/// Información del header del banco.
#[derive(Debug, Serialize, Deserialize)]
pub struct BankInfo {
    pub magic: String,
    pub version: String,
    pub entry_count: usize,
    pub file_path: Option<String>,
    pub entries: Vec<EntryInfo>,
    pub asset_references: Vec<String>,
}

/// Resultado de un reemplazo batch para el frontend.
#[derive(Debug, Serialize, Deserialize)]
pub struct BatchResultDto {
    pub total_processed: usize,
    pub warnings_count: usize,
    pub results: Vec<BatchEntryResultDto>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BatchEntryResultDto {
    pub entry_index: usize,
    pub identifier: i32,
    pub original_size: i32,
    pub new_size: i32,
    pub duration_mismatch: bool,
    pub warning: Option<String>,
}

// ─── Comandos Tauri ─────────────────────────────────────────────────────────

/// Abre y parsea un archivo SABS/SABL.
#[tauri::command]
pub fn open_bank(path: String, state: tauri::State<'_, AppState>) -> Result<BankInfo, String> {
    let bank = reader::read_from_file(&path).map_err(|e| e.to_string())?;
    let info = bank_to_info(&bank);
    *state.bank.lock().unwrap() = Some(bank);
    Ok(info)
}

/// Guarda el banco actualmente cargado al mismo archivo.
#[tauri::command]
pub fn save_bank(fix_hashes: bool, state: tauri::State<'_, AppState>) -> Result<(), String> {
    let mut bank_guard = state.bank.lock().unwrap(); // Cambiado a mut
    let bank = bank_guard.as_mut().ok_or("No hay banco abierto")?;
    
    // Clonamos el path para no pelear con el borrow checker
    let path = bank.source_path.clone().ok_or("No se conoce la ruta del archivo")?;

    // Usamos 'true' porque el recalculate ya es perfecto
    writer::write_to_file(bank, &path, true, fix_hashes).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_bank_as(
    path: String,
    fix_hashes: bool,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let mut bank_guard = state.bank.lock().unwrap(); // Cambiado a mut
    let bank = bank_guard.as_mut().ok_or("No hay banco abierto")?;

    writer::write_to_file(bank, &path, true, fix_hashes).map_err(|e| e.to_string())
}

/// Obtiene los datos de audio de una entry específica (para exportar/reproducir).
#[tauri::command]
pub fn get_entry_audio(
    entry_index: usize,
    state: tauri::State<'_, AppState>,
) -> Result<Vec<u8>, String> {
    let bank_guard = state.bank.lock().unwrap();
    let bank = bank_guard.as_ref().ok_or("No hay banco abierto")?;

    if entry_index >= bank.entries.len() {
        return Err(format!(
            "Índice {} fuera de rango (total: {})",
            entry_index,
            bank.entries.len()
        ));
    }

    Ok(bank.entries[entry_index].data.get().to_vec())
}

// ─── Helpers de Reconstrucción de Audio ───────────────────────────────────────

pub fn wrap_pcm_as_wav(data: &[u8], channels: u8, sample_rate: u32) -> Vec<u8> {
    let mut vec = Vec::with_capacity(44 + data.len());
    
    vec.extend_from_slice(b"RIFF");
    vec.extend_from_slice(&((36 + data.len()) as u32).to_le_bytes());
    vec.extend_from_slice(b"WAVE");
    vec.extend_from_slice(b"fmt ");
    vec.extend_from_slice(&16u32.to_le_bytes()); // Subchunk1Size
    vec.extend_from_slice(&1u16.to_le_bytes()); // AudioFormat (PCM)
    vec.extend_from_slice(&(channels as u16).to_le_bytes()); // NumChannels
    vec.extend_from_slice(&sample_rate.to_le_bytes()); // SampleRate
    
    let byte_rate = sample_rate * (channels as u32) * 2;
    vec.extend_from_slice(&byte_rate.to_le_bytes()); // ByteRate
    
    let block_align = (channels as u16) * 2;
    vec.extend_from_slice(&block_align.to_le_bytes()); // BlockAlign
    vec.extend_from_slice(&16u16.to_le_bytes()); // BitsPerSample
    
    vec.extend_from_slice(b"data");
    vec.extend_from_slice(&(data.len() as u32).to_le_bytes()); // Subchunk2Size
    
    vec.extend_from_slice(data);
    vec
}

fn reconstruct_flac_header(entry: &SndAssetBankEntry) -> Vec<u8> {
    let mut vec = Vec::new();
    vec.extend_from_slice(b"fLaC");
    vec.push(128); // Last metadata block, type STREAMINFO
    vec.extend_from_slice(&[0, 0, 34]); // size: 34 (24-bit big endian)

    vec.extend_from_slice(&0x400u16.to_be_bytes()); // Min block size
    vec.extend_from_slice(&0x400u16.to_be_bytes()); // Max block size
    vec.extend_from_slice(&[0, 0, 0]); // Min frame size
    vec.extend_from_slice(&[0, 0, 0]); // Max frame size
    
    let sample_rate = entry.sample_rate().unwrap_or(48000) as u64;
    let channel_count = entry.channel_count as u64;
    let sample_count = entry.sample_count as u64;
    
    let mut data_info: u64 = sample_rate << 44;
    data_info += (channel_count - 1) << 41;
    data_info += 15 << 36; // 16 bits per sample (15 + 1)
    data_info += sample_count & 0x0FFFFFFFFF; // 36 bits for sample count

    vec.extend_from_slice(&data_info.to_be_bytes());
    vec.extend_from_slice(&0u64.to_be_bytes()); // MD5 lower
    vec.extend_from_slice(&0u64.to_be_bytes()); // MD5 upper

    vec
}

pub fn wrap_flac(entry: &SndAssetBankEntry, data: &[u8]) -> Vec<u8> {
    if data.starts_with(b"fLaC") {
        return data.to_vec();
    }
    
    let mut header = reconstruct_flac_header(entry);
    // Como strip_flac_header ahora es perfecto, data contiene SOLO frames válidos.
    // Simplemente los anexamos a la cabecera falsa para que React los pueda reproducir.
    header.extend_from_slice(data);
    
    header
}

/// Exporta el audio de una entry a un archivo.
#[tauri::command]
pub fn export_entry(
    entry_index: usize,
    output_path: String,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let bank_guard = state.bank.lock().unwrap();
    let bank = bank_guard.as_ref().ok_or("No hay banco abierto")?;

    if entry_index >= bank.entries.len() {
        return Err(format!(
            "Índice {} fuera de rango (total: {})",
            entry_index,
            bank.entries.len()
        ));
    }

    let entry = &bank.entries[entry_index];
let raw_data = entry.data.get();

// Reconstruir cabecera según formato, igual que hace el C# original al exportar
let exportable_data = match entry.format {
    crate::format::AudioFormat::Flac => wrap_flac(entry, raw_data),
    crate::format::AudioFormat::Pcms16 => {
        let sr = entry.sample_rate().unwrap_or(48000);
        wrap_pcm_as_wav(raw_data, entry.channel_count, sr)
    },
    // MP3, XMA: se escriben tal cual, ya tienen su propia estructura
    _ => raw_data.to_vec(),
};

std::fs::write(&output_path, &exportable_data).map_err(|e| e.to_string())
}

/// Helper: resuelve el nombre de archivo para exportar una entry.
/// SIEMPRE concatena la extensión real del formato al final.
/// Aplana cualquier ruta embebida en el nombre del diccionario
/// (ej. "en\vox\castle\audio.snd" → "audio.snd.flac") para evitar OS Error 3.
fn resolve_export_filename(entry: &SndAssetBankEntry, index: usize) -> String {
    let ext = match entry.format {
        crate::format::AudioFormat::Flac   => "flac",
        crate::format::AudioFormat::Pcms16 => "wav",
        crate::format::AudioFormat::Mp3    => "mp3",
        crate::format::AudioFormat::Xma4   => "xma",
    };
    let base = match names::get_name_for_id(entry.identifier) {
        Some(name) if !name.is_empty() => {
            // Aislar únicamente el nombre de archivo, ignorando subdirectorios embebidos
            // que puedan venir del names.json (ej. "en\vox\scripted\castle\audio.snd")
            std::path::Path::new(&name)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(&name)
                .to_string()
        }
        _ => format!("Sound #{}", index + 1),
    };
    format!("{}.{}", base, ext)
}

/// Exporta múltiples entries a un directorio dado.
/// Nombra cada archivo usando el diccionario de nombres o "Sound #N.ext".
#[tauri::command]
pub fn export_batch(
    entry_indices: Vec<usize>,
    output_dir: String,
    state: tauri::State<'_, AppState>,
) -> Result<usize, String> {
    let bank_guard = state.bank.lock().unwrap();
    let bank = bank_guard.as_ref().ok_or("No hay banco abierto")?;

    let output_dir = std::path::Path::new(&output_dir);
    let mut exported = 0usize;

    for &index in &entry_indices {
        if index >= bank.entries.len() {
            return Err(format!(
                "Índice {} fuera de rango (total: {})",
                index, bank.entries.len()
            ));
        }

        let entry = &bank.entries[index];
        let raw_data = entry.data.get();

        let exportable_data = match entry.format {
            crate::format::AudioFormat::Flac => wrap_flac(entry, raw_data),
            crate::format::AudioFormat::Pcms16 => {
                let sr = entry.sample_rate().unwrap_or(48000);
                wrap_pcm_as_wav(raw_data, entry.channel_count, sr)
            }
            _ => raw_data.to_vec(),
        };

        let filename = resolve_export_filename(entry, index);
        let dest = output_dir.join(&filename);
        std::fs::write(&dest, &exportable_data).map_err(|e| {
            format!("Error escribiendo '{}': {}", filename, e)
        })?;
        exported += 1;
    }

    Ok(exported)
}

/// Reemplaza el audio de UNA entry.
#[tauri::command]
pub fn replace_single(
    entry_index: usize,
    input_path: String,
    state: tauri::State<'_, AppState>,
) -> Result<BatchEntryResultDto, String> {
    let ffmpeg = get_ffmpeg(&state)?;

    let mut bank_guard = state.bank.lock().unwrap();
    let bank = bank_guard.as_mut().ok_or("No hay banco abierto")?;

    let result = single::replace_single_audio(
        bank,
        entry_index,
        &PathBuf::from(&input_path),
        &ffmpeg,
    )
    .map_err(|e| e.to_string())?;

    Ok(BatchEntryResultDto {
        entry_index: result.entry_index,
        identifier: bank.entries[result.entry_index].identifier,
        original_size: result.original_size,
        new_size: result.new_size,
        duration_mismatch: result.duration_mismatch,
        warning: if result.duration_mismatch {
            Some("La duración del nuevo audio difiere significativamente del original".to_string())
        } else {
            None
        },
    })
}

/// Reemplaza múltiples audios en lote (BATCH REPLACEMENT).
/// Hilo separado para no bloquear la interfaz.
#[tauri::command]
pub async fn replace_batch(
    entry_indices: Vec<usize>,
    input_paths: Vec<String>,
    in_place: bool,
    state: tauri::State<'_, AppState>,
) -> Result<BatchResultDto, String> {
    let ffmpeg = get_ffmpeg(&state)?;

    let paths: Vec<PathBuf> = input_paths.iter().map(PathBuf::from).collect();
    let replacements =
        batch::create_batch_replacements(&entry_indices, &paths).map_err(|e| e.to_string())?;

    let mode = if in_place {
        WriteMode::InPlace
    } else {
        WriteMode::Recalculate
    };

    let bank_arc = state.bank.clone();

    println!("[Backend] Iniciando reemplazo batch de {} entradas...", input_paths.len());

    let result = tauri::async_runtime::spawn_blocking(move || {
        let mut bank_guard = bank_arc.lock().unwrap();
        let bank = match bank_guard.as_mut() {
            Some(b) => b,
            None => return Err(crate::format::error::SndError::Io(std::io::Error::new(std::io::ErrorKind::NotFound, "No hay banco abierto")).to_string()),
        };

        match batch::replace_batch_audio(bank, &replacements, &ffmpeg, mode) {
            Ok(res) => Ok(res),
            Err(e) => Err(e.to_string())
        }
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())?;

    Ok(BatchResultDto {
        total_processed: result.total_processed,
        warnings_count: result.warnings_count,
        results: result
            .results
            .into_iter()
            .map(|r| BatchEntryResultDto {
                entry_index: r.entry_index,
                identifier: r.identifier,
                original_size: r.original_size,
                new_size: r.new_size,
                duration_mismatch: r.duration_mismatch,
                warning: r.warning,
            })
            .collect(),
    })
}

/// Configura una ruta personalizada para FFmpeg.
#[tauri::command]
pub fn set_ffmpeg_path(path: String, state: tauri::State<'_, AppState>) -> Result<bool, String> {
    let ffmpeg_path = PathBuf::from(&path);
    let ffmpeg = FfmpegConverter::new(ffmpeg_path.clone()).map_err(|e| e.to_string())?;
    let can_convert = ffmpeg.can_convert();

    if can_convert {
        *state.ffmpeg_custom_path.lock().unwrap() = Some(ffmpeg_path);
    }

    Ok(can_convert)
}

/// Verifica si FFmpeg está disponible.
#[tauri::command]
pub fn check_ffmpeg(state: tauri::State<'_, AppState>) -> Result<bool, String> {
    match get_ffmpeg(&state) {
        Ok(ffmpeg) => Ok(ffmpeg.can_convert()),
        Err(_) => Ok(false),
    }
}

/// Obtiene información del banco actualmente cargado (refresh).
#[tauri::command]
pub fn get_bank_info(state: tauri::State<'_, AppState>) -> Result<Option<BankInfo>, String> {
    let bank_guard = state.bank.lock().unwrap();
    Ok(bank_guard.as_ref().map(bank_to_info))
}

// ─── Helpers internos ───────────────────────────────────────────────────────

/// Obtiene el FfmpegConverter usando la ruta personalizada o búsqueda automática.
fn get_ffmpeg(state: &tauri::State<'_, AppState>) -> Result<FfmpegConverter, String> {
    let custom_path = state.ffmpeg_custom_path.lock().unwrap();
    let custom_ref = custom_path.as_deref();
    FfmpegConverter::find(custom_ref).map_err(|e| e.to_string())
}

/// Convierte un SndAliasBank a un BankInfo DTO para el frontend.
fn bank_to_info(bank: &SndAliasBank) -> BankInfo {
    let entries: Vec<EntryInfo> = bank
        .entries
        .iter()
        .enumerate()
        .map(|(i, entry)| {
            let checksum = if i < bank.checksums.len() {
                bank.checksums[i]
                    .iter()
                    .map(|b| format!("{:02X}", b))
                    .collect::<String>()
            } else {
                String::new()
            };

            let format_name = match entry.format {
                crate::format::AudioFormat::Pcms16 => "PCM",
                crate::format::AudioFormat::Xma4 => "XMA",
                crate::format::AudioFormat::Mp3 => "MP3",
                crate::format::AudioFormat::Flac => "FLAC",
            };
            
            let resolved_name = names::get_name_for_id(entry.identifier)
                .unwrap_or_else(|| "".to_string());

            EntryInfo {
                index: i,
                identifier: entry.identifier,
                name: resolved_name,
                size: entry.size,
                offset: entry.offset,
                format: format_name.to_string(),
                sample_rate: entry.sample_rate(),
                channel_count: entry.channel_count,
                loop_flag: entry.loop_flag,
                duration_ms: entry.duration_ms(),
                checksum,
            }
        })
        .collect();

    let version_name = match bank.version {
        crate::format::GameVersion::T6 => "T6 (Black Ops II)",
        crate::format::GameVersion::T7 => "T7 (Black Ops III)",
        crate::format::GameVersion::IW7 => "IW7 (Infinite Warfare)",
    };

    let asset_references: Vec<String> = bank
        .asset_references
        .iter()
        .filter_map(|r| r.clone())
        .collect();

    BankInfo {
        magic: format!("0x{:08X}", bank.magic),
        version: version_name.to_string(),
        entry_count: bank.entries.len(),
        file_path: bank.source_path.clone(),
        entries,
        asset_references,
    }
}

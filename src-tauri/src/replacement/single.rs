/// Reemplazo de audio individual.
///
/// Traducción de `MainForm.ReplaceAudio()` + `OnAudioReplaced()` de C#.
/// Convierte un archivo de audio al formato de la entry destino y reemplaza
/// los datos binarios, actualizando duración/sample_count.
use std::path::Path;

use crate::converter::ffmpeg::{ConvertOptions, FfmpegConverter};
use crate::format::error::{SndError, SndResult};
use crate::format::types::{AudioData, AudioFormat, SndAliasBank, SndAssetBankEntry};

/// Resultado de un reemplazo individual.
#[derive(Debug)]
pub struct ReplacementResult {
    /// Índice de la entry reemplazada.
    pub entry_index: usize,
    /// Tamaño original en bytes.
    pub original_size: i32,
    /// Tamaño nuevo en bytes.
    pub new_size: i32,
    /// Duración original en ms.
    pub original_duration_ms: Option<f64>,
    /// Duración nueva en ms.
    pub new_duration_ms: Option<f64>,
    /// Si hubo un mismatch de duración significativo (>1 segundo).
    pub duration_mismatch: bool,
}

/// Reemplaza el audio de UNA entrada del banco.
///
/// Flujo (idéntico al C# original):
/// 1. Verifica que el formato NO sea XMA4 (no soportado, como en C#)
/// 2. Convierte el archivo de entrada al formato de la entry destino (FFmpeg)
/// 3. Actualiza `entry.data` con los nuevos bytes
/// 4. Calcula la nueva duración y actualiza `entry.sample_count`
/// 5. Advierte si la duración cambió >1 segundo (como en C# línea 531-544)
///
/// NOTA: Los offsets y sizes se recalculan al GUARDAR, no aquí.
/// Como el C# original: `entry.Data = new AudioDataStream(newData, newData.Length)`
pub fn replace_single_audio(
    bank: &mut SndAliasBank,
    entry_index: usize,
    input_path: &Path,
    ffmpeg: &FfmpegConverter,
) -> SndResult<ReplacementResult> {
    // Validar índice
    if entry_index >= bank.entries.len() {
        return Err(SndError::EntryIndexOutOfRange {
            index: entry_index,
            total: bank.entries.len(),
        });
    }

    let entry = &bank.entries[entry_index];

    // Verificar que el formato soporta reemplazo (C# línea 586-591)
    if entry.format == AudioFormat::Xma4 {
        return Err(SndError::UnsupportedFormatForReplacement {
            format: "XMA4".to_string(),
        });
    }

    // Preparar opciones de conversión (C# línea 570)
    let sample_rate = entry.sample_rate().unwrap_or(48000);
    let options = ConvertOptions {
        channels: entry.channel_count,
        sample_rate,
    };

    // Convertir al formato correcto (C# línea 571 — ConvertProgressForm.Convert)
    let new_data = ffmpeg.convert_to_format(input_path, entry.format, &options)?;

    if new_data.is_empty() {
        return Err(SndError::FfmpegFailed {
            exit_code: -1,
            stderr: "La conversión produjo un archivo vacío".to_string(),
        });
    }

    // Calcular duración original
    let original_duration_ms = entry.duration_ms();
    let original_size = entry.size;

    // Calcular nueva duración (C# líneas 527-552)
    let new_duration_ms = calculate_new_duration(
        &bank.entries[entry_index],
        &new_data,
        input_path,
        ffmpeg,
    )?;

    // Verificar mismatch de duración (C# líneas 531-544)
    let duration_mismatch = if let (Some(orig_ms), Some(new_ms)) = (original_duration_ms, Some(new_duration_ms)) {
        let diff_seconds = (new_ms - orig_ms).abs() / 1000.0;
        new_ms > orig_ms && diff_seconds >= 1.0
    } else {
        false
    };

    // Actualizar entry (C# línea 554)
    let entry = &mut bank.entries[entry_index];
    let new_size = new_data.len() as i32;
    entry.data = AudioData::new(new_data);
    entry.size = new_size; // Actualizar tamaño visualmente en UI

    // Actualizar sample_count basado en nueva duración
    entry.set_duration_ms(new_duration_ms);

    Ok(ReplacementResult {
        entry_index,
        original_size,
        new_size,
        original_duration_ms,
        new_duration_ms: Some(new_duration_ms),
        duration_mismatch,
    })
}

/// Calcula la nueva duración del audio después de la conversión.
///
/// Equivalente a la lógica en `OnAudioReplaced` de C# (líneas 527-552):
/// - Para PCMS16: calcula directamente desde los bytes (samples = len / (channels * 2))
/// - Para otros formatos: usa FFmpeg para parsear la duración
fn calculate_new_duration(
    entry: &SndAssetBankEntry,
    new_data: &[u8],
    input_path: &Path,
    ffmpeg: &FfmpegConverter,
) -> SndResult<f64> {
    let sample_rate = entry.sample_rate().unwrap_or(48000);

    if entry.format == AudioFormat::Pcms16 {
        // Para PCM: duración directa desde bytes (C# líneas 529-530)
        // sampleCount = newData.Length / (channelCount * 2)  [16-bit = 2 bytes]
        // duration = 1000 * sampleCount / sampleRate
        let sample_count = new_data.len() as f64 / (entry.channel_count as f64 * 2.0);
        Ok(1000.0 * sample_count / sample_rate as f64)
    } else {
        // Para FLAC/MP3: usar FFmpeg (C# líneas 550-551)
        let ext = match entry.format {
            AudioFormat::Flac => "flac",
            AudioFormat::Mp3 => "mp3",
            _ => "bin",
        };

        // Intentar primero con el archivo original (más preciso)
        match ffmpeg.get_duration_ms(input_path) {
            Ok(ms) => Ok(ms),
            Err(_) => {
                // Fallback: parsear desde los bytes convertidos
                ffmpeg.get_duration_ms_from_bytes(new_data, ext)
            }
        }
    }
}

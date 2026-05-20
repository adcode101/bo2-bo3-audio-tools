use std::path::{Path, PathBuf};

use crate::converter::ffmpeg::{ConvertOptions, FfmpegConverter};
use crate::format::error::{SndError, SndResult};
use crate::format::types::{AudioData, AudioFormat, SndAliasBank};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteMode {
    Recalculate,
    InPlace,
}

#[derive(Debug, Clone)]
pub struct BatchReplacement {
    pub entry_index: usize,
    pub input_path: PathBuf,
}

#[derive(Debug, Clone)]
pub struct BatchEntryResult {
    pub entry_index: usize,
    pub identifier: i32,
    pub original_size: i32,
    pub new_size: i32,
    pub duration_mismatch: bool,
    pub warning: Option<String>,
}

#[derive(Debug)]
pub struct BatchResult {
    pub mode: WriteMode,
    pub results: Vec<BatchEntryResult>,
    pub total_processed: usize,
    pub warnings_count: usize,
}

pub fn replace_batch_audio(
    bank: &mut SndAliasBank,
    replacements: &[BatchReplacement],
    ffmpeg: &FfmpegConverter,
    mode: WriteMode,
) -> SndResult<BatchResult> {
    for rep in replacements {
        if rep.entry_index >= bank.entries.len() {
            return Err(SndError::EntryIndexOutOfRange {
                index: rep.entry_index,
                total: bank.entries.len(),
            });
        }
    }

    let mut results = Vec::with_capacity(replacements.len());

    for rep in replacements {
        let entry_result =
            replace_single_in_batch(bank, rep.entry_index, &rep.input_path, ffmpeg, mode)?;
        results.push(entry_result);
    }

    let warnings_count = results.iter().filter(|r| r.warning.is_some()).count();
    let total_processed = results.len();

    Ok(BatchResult {
        mode,
        results,
        total_processed,
        warnings_count,
    })
}

pub fn create_batch_replacements(
    entry_indices: &[usize],
    input_paths: &[PathBuf],
) -> SndResult<Vec<BatchReplacement>> {
    if entry_indices.len() != input_paths.len() {
        return Err(SndError::BatchCountMismatch {
            files: input_paths.len(),
            entries: entry_indices.len(),
        });
    }

    Ok(entry_indices
        .iter()
        .zip(input_paths.iter())
        .map(|(&index, path)| BatchReplacement {
            entry_index: index,
            input_path: path.clone(),
        })
        .collect())
}

fn replace_single_in_batch(
    bank: &mut SndAliasBank,
    entry_index: usize,
    input_path: &Path,
    ffmpeg: &FfmpegConverter,
    mode: WriteMode,
) -> SndResult<BatchEntryResult> {
    let entry = &bank.entries[entry_index];

    if entry.format == AudioFormat::Xma4 {
        return Err(SndError::UnsupportedFormatForReplacement {
            format: "XMA4".to_string(),
        });
    }

    let identifier = entry.identifier;
    let original_size = entry.size;
    let sample_rate = entry.sample_rate().unwrap_or(48000);

    let options = ConvertOptions {
        channels: entry.channel_count,
        sample_rate,
    };

    let mut new_data = ffmpeg.convert_to_format(input_path, entry.format, &options)?;

    if new_data.is_empty() {
        return Err(SndError::FfmpegFailed {
            exit_code: -1,
            stderr: "La conversión produjo un archivo vacío".to_string(),
        });
    }

    let mut warning = None;

    match mode {
        WriteMode::Recalculate => {}
        WriteMode::InPlace => {
            let slot_size = original_size as usize;
            if new_data.len() <= slot_size {
                new_data.resize(slot_size, 0x00);
            } else {
                match ffmpeg.recompress_flac_to_fit(input_path, slot_size, &options)? {
                    Some(mut recompressed) => {
                        recompressed.resize(slot_size, 0x00);
                        new_data = recompressed;
                        warning = Some(format!(
                            "Audio re-comprimido para caber en {} bytes (original: {} bytes)",
                            slot_size, original_size
                        ));
                    }
                    None => {
                        return Err(SndError::AudioExceedsSlot {
                            entry_id: identifier,
                            new_size: new_data.len(),
                            slot_size,
                        });
                    }
                }
            }
        }
    }

    let original_duration_ms = bank.entries[entry_index].duration_ms();

    let new_duration_ms = if bank.entries[entry_index].format == AudioFormat::Pcms16 {
        let sample_count =
            new_data.len() as f64 / (bank.entries[entry_index].channel_count as f64 * 2.0);
        1000.0 * sample_count / sample_rate as f64
    } else {
        ffmpeg
            .get_duration_ms(input_path)
            .unwrap_or_else(|_| original_duration_ms.unwrap_or(0.0))
    };

    let duration_mismatch = if let Some(orig_ms) = original_duration_ms {
        let diff_seconds = (new_duration_ms - orig_ms).abs() / 1000.0;
        new_duration_ms > orig_ms && diff_seconds >= 1.0
    } else {
        false
    };

    if duration_mismatch && warning.is_none() {
        warning = Some(format!(
            "Duración cambió: {:.1}s → {:.1}s",
            original_duration_ms.unwrap_or(0.0) / 1000.0,
            new_duration_ms / 1000.0
        ));
    }

    let new_size = new_data.len() as i32;
    let entry = &mut bank.entries[entry_index];
    entry.data = AudioData::new(new_data);
    entry.set_duration_ms(new_duration_ms);

    Ok(BatchEntryResult {
        entry_index,
        identifier,
        original_size,
        new_size,
        duration_mismatch,
        warning,
    })
}

/// Lector binario de archivos SABS/SABL.
///
/// Traducción directa de `SndAliasBankReader.cs`.
/// Reemplaza `BinaryReader` de C# con `byteorder::ReadBytesExt` + `std::io::Cursor`.
use std::io::{Read, Seek, SeekFrom, Cursor};
use byteorder::{LittleEndian, ReadBytesExt};

use super::constants::*;
use super::error::{SndError, SndResult};
use super::types::*;

/// Lee un archivo SABS/SABL desde un path y retorna un `SndAliasBank` completo.
///
/// Equivalente a `SndAliasBankReader.Read(string path)` de C#.
pub fn read_from_file(path: &str) -> SndResult<SndAliasBank> {
    let data = std::fs::read(path)?;
    let mut bank = read_from_bytes(&data)?;
    bank.source_path = Some(path.to_string());
    Ok(bank)
}

/// Lee un `SndAliasBank` desde un slice de bytes en memoria.
///
/// Equivalente a `SndAliasBankReader.Read(byte[] data)` / `Read(Stream)` de C#.
pub fn read_from_bytes(data: &[u8]) -> SndResult<SndAliasBank> {
    let mut cursor = Cursor::new(data);
    read_from_cursor(&mut cursor, data)
}

/// Core del reader. Lee secuencialmente el header, entries, checksums y datos de audio.
///
/// Sigue exactamente el mismo orden de lectura que `SndAliasBankReader.Read()` en C#.
fn read_from_cursor(cursor: &mut Cursor<&[u8]>, raw_data: &[u8]) -> SndResult<SndAliasBank> {
    let file_size = raw_data.len() as u64;

    // ─── Validar tamaño mínimo (C# línea 25-26) ─────────────────────────────
    // "The specified data is smaller than the size of the header."
    if file_size < HEADER_ALIGNMENT {
        return Err(SndError::FileTooSmall { size: file_size });
    }

    // ─── Leer y validar Magic (C# línea 28-30) ──────────────────────────────
    let magic = cursor.read_u32::<LittleEndian>()?;
    if magic != MAGIC {
        return Err(SndError::InvalidMagic { found: magic });
    }

    // ─── Leer y validar Version (C# línea 32-35) ────────────────────────────
    let version_raw = cursor.read_u32::<LittleEndian>()?;
    let version = GameVersion::from_raw(version_raw)
        .ok_or(SndError::UnsupportedVersion { found: version_raw })?;

    let expected_entry_size = version.audio_entry_size();

    // ─── Leer y validar tamaños de estructura (C# líneas 37-59) ─────────────
    let size_of_audio_entry = cursor.read_u32::<LittleEndian>()?;
    if size_of_audio_entry != expected_entry_size {
        return Err(SndError::InvalidAudioEntrySize {
            expected: expected_entry_size,
            found: size_of_audio_entry,
        });
    }

    let size_of_checksum_entry = cursor.read_u32::<LittleEndian>()?;
    if size_of_checksum_entry != SIZE_OF_HASH_ENTRY {
        return Err(SndError::InvalidChecksumEntrySize {
            expected: SIZE_OF_HASH_ENTRY,
            found: size_of_checksum_entry,
        });
    }

    let size_of_dependency_entry = cursor.read_u32::<LittleEndian>()?;
    if size_of_dependency_entry != SIZE_OF_STRING_ENTRY {
        return Err(SndError::InvalidDependencyEntrySize {
            expected: SIZE_OF_STRING_ENTRY,
            found: size_of_dependency_entry,
        });
    }

    // ─── Número de entries y dependencies (C# líneas 62-63) ─────────────────
    let entry_count = cursor.read_u32::<LittleEndian>()? as usize;
    let dependency_count = cursor.read_u32::<LittleEndian>()? as usize;

    // ─── Padding de 4 bytes (C# línea 66) ───────────────────────────────────
    cursor.seek(SeekFrom::Current(4))?;

    // ─── Offsets y longitud (C# líneas 69-71) ───────────────────────────────
    let length = cursor.read_i64::<LittleEndian>()?;
    let offset_of_entries = cursor.read_i64::<LittleEndian>()?;
    let offset_of_checksums = cursor.read_i64::<LittleEndian>()?;

    // ─── Validar offsets (C# líneas 74-81) ──────────────────────────────────
    if length as u64 > file_size {
        return Err(SndError::OffsetOutOfRange {
            field: "length",
            value: length,
            file_size,
        });
    }
    if offset_of_entries as u64 > file_size {
        return Err(SndError::OffsetOutOfRange {
            field: "offset_of_entries",
            value: offset_of_entries,
            file_size,
        });
    }
    if offset_of_checksums as u64 > file_size {
        return Err(SndError::OffsetOutOfRange {
            field: "offset_of_checksums",
            value: offset_of_checksums,
            file_size,
        });
    }

    // ─── Asset Link Identifier — 16 bytes (C# línea 86) ────────────────────
    let mut asset_link_identifier = [0u8; 16];
    cursor.read_exact(&mut asset_link_identifier)?;

    // ─── Asset References (C# líneas 91-98) ─────────────────────────────────
    let mut asset_references = Vec::with_capacity(MAX_REFERENCE_COUNT);
    for i in 0..MAX_REFERENCE_COUNT {
        if i < dependency_count {
            let mut buf = vec![0u8; SIZE_OF_STRING_ENTRY as usize];
            cursor.read_exact(&mut buf)?;
            // Encontrar el primer byte nulo para truncar el string
            let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
            let name = String::from_utf8_lossy(&buf[..end]).to_string();
            asset_references.push(Some(name));
        } else {
            asset_references.push(None);
        }
    }

    // ─── Leer Audio Entries (C# líneas 100-108) ─────────────────────────────
    cursor.seek(SeekFrom::Start(offset_of_entries as u64))?;
    let entries = match version {
        GameVersion::T6 => read_entries_t6(cursor, raw_data, entry_count)?,
        GameVersion::T7 => read_entries_t7(cursor, raw_data, entry_count)?,
        GameVersion::IW7 => read_entries_iw7(cursor, raw_data, entry_count)?,
    };

    // ─── Leer Checksums MD5 (C# líneas 111-115) ────────────────────────────
    cursor.seek(SeekFrom::Start(offset_of_checksums as u64))?;
    let mut checksums = Vec::with_capacity(entry_count);
    for _ in 0..entry_count {
        let mut hash = [0u8; 16];
        cursor.read_exact(&mut hash)?;
        checksums.push(hash);
    }

    // ─── Construir el banco (C# líneas 106-110 en SndAliasBank.cs) ──────────
    Ok(SndAliasBank {
        magic,
        version,
        size_of_audio_entry,
        size_of_checksum_entry,
        size_of_dependency_entry,
        entries,
        checksums,
        length,
        offset_of_entries,
        offset_of_checksums,
        asset_link_identifier,
        asset_references,
        source_path: None,
    })
}

// ─── ReadEntriesT6 ──────────────────────────────────────────────────────────
// Traducción directa de `ReadEntriesT6(int entryCount)` (líneas 223-241)
// Layout: identifier(i32) + size(i32) + offset(i32) + sample_count(i32)
//       + sample_rate_flag(u8) + channel_count(u8) + loop(u8) + format(u8)

fn read_entries_t6(
    cursor: &mut Cursor<&[u8]>,
    raw_data: &[u8],
    entry_count: usize,
) -> SndResult<Vec<SndAssetBankEntry>> {
    let mut entries = Vec::with_capacity(entry_count);

    for _ in 0..entry_count {
        let identifier = cursor.read_i32::<LittleEndian>()?;
        let size = cursor.read_i32::<LittleEndian>()?;
        let offset = cursor.read_i32::<LittleEndian>()? as i64; // T6 usa offset de 32 bits
        let sample_count = cursor.read_i32::<LittleEndian>()?;
        let sample_rate_flag = cursor.read_u8()?;
        let channel_count = cursor.read_u8()?;
        let loop_flag = cursor.read_u8()? != 0;
        let format_byte = cursor.read_u8()?;
        let format = AudioFormat::from_byte(format_byte)
            .ok_or(SndError::UnknownAudioFormat { found: format_byte })?;

        // Leer datos de audio desde el offset
        let audio_data = extract_audio_data(raw_data, offset as u64, size as u64);

        entries.push(SndAssetBankEntry {
            identifier,
            size,
            offset,
            sample_count,
            channel_count,
            loop_flag,
            format,
            version_data: EntryVersion::T6(EntryFieldsT6 { sample_rate_flag }),
            data: AudioData::new(audio_data),
        });
    }

    Ok(entries)
}

// ─── ReadEntriesT7 ──────────────────────────────────────────────────────────
// Traducción directa de `ReadEntriesT7(int entryCount)` (líneas 201-221)
// Layout: identifier(i32) + size(i32) + sample_count(i32) + pad(i32)
//       + offset(i64) + sample_rate_flag(u8) + channel_count(u8)
//       + loop(u8) + format(u8) + unknown(i64)

fn read_entries_t7(
    cursor: &mut Cursor<&[u8]>,
    raw_data: &[u8],
    entry_count: usize,
) -> SndResult<Vec<SndAssetBankEntry>> {
    let mut entries = Vec::with_capacity(entry_count);

    for _ in 0..entry_count {
        let identifier = cursor.read_i32::<LittleEndian>()?;
        let size = cursor.read_i32::<LittleEndian>()?;
        let sample_count = cursor.read_i32::<LittleEndian>()?;
        let pad = cursor.read_i32::<LittleEndian>()?;
        let offset = cursor.read_i64::<LittleEndian>()?; // T7 usa offset de 64 bits
        let sample_rate_flag = cursor.read_u8()?;
        let channel_count = cursor.read_u8()?;
        let loop_flag = cursor.read_u8()? != 0;
        let format_byte = cursor.read_u8()?;
        let format = AudioFormat::from_byte(format_byte)
            .ok_or(SndError::UnknownAudioFormat { found: format_byte })?;
        let unknown = cursor.read_i64::<LittleEndian>()?;

        let audio_data = extract_audio_data(raw_data, offset as u64, size as u64);

        entries.push(SndAssetBankEntry {
            identifier,
            size,
            offset,
            sample_count,
            channel_count,
            loop_flag,
            format,
            version_data: EntryVersion::T7(EntryFieldsT7 {
                sample_rate_flag,
                pad,
                unknown,
            }),
            data: AudioData::new(audio_data),
        });
    }

    Ok(entries)
}

// ─── ReadEntriesIW7 ─────────────────────────────────────────────────────────
// Traducción directa de `ReadEntriesIW7(int entryCount)` (líneas 171-198)
// Layout: identifier(i32) + size(i32) + unknown(i32) + sample_count(i32)
//       + unknown2(i32) + offset(i64) + sample_rate(i32)
//       + channel_count(u8) + loop(u8) + format(u8) + unknown3(9 bytes)

fn read_entries_iw7(
    cursor: &mut Cursor<&[u8]>,
    raw_data: &[u8],
    entry_count: usize,
) -> SndResult<Vec<SndAssetBankEntry>> {
    let mut entries = Vec::with_capacity(entry_count);

    for _ in 0..entry_count {
        let identifier = cursor.read_i32::<LittleEndian>()?;
        let size = cursor.read_i32::<LittleEndian>()?;
        let unknown = cursor.read_i32::<LittleEndian>()?;
        let sample_count = cursor.read_i32::<LittleEndian>()?;
        let unknown2 = cursor.read_i32::<LittleEndian>()?;
        let offset = cursor.read_i64::<LittleEndian>()?;
        let sample_rate = cursor.read_u32::<LittleEndian>()?;
        let channel_count = cursor.read_u8()?;
        let loop_flag = cursor.read_u8()? != 0;
        let format_byte = cursor.read_u8()?;
        let format = AudioFormat::from_byte(format_byte)
            .ok_or(SndError::UnknownAudioFormat { found: format_byte })?;
        let mut unknown3 = [0u8; 9];
        cursor.read_exact(&mut unknown3)?;

        // Para FLAC headerless en IW7, los datos se extraen igual.
        // La reconstrucción del header FLAC se manejará en el módulo de exportación.
        let audio_data = extract_audio_data(raw_data, offset as u64, size as u64);

        entries.push(SndAssetBankEntry {
            identifier,
            size,
            offset,
            sample_count,
            channel_count,
            loop_flag,
            format,
            version_data: EntryVersion::IW7(EntryFieldsIW7 {
                unknown,
                unknown2,
                unknown3,
                sample_rate,
            }),
            data: AudioData::new(audio_data),
        });
    }

    Ok(entries)
}

// ─── Utilidad: Extracción de datos de audio ─────────────────────────────────

/// Extrae un slice de bytes del archivo crudo dado un offset y tamaño.
///
/// Reemplaza la lectura lazy de `AudioDataStream` de C#.
/// En el enfoque Rust, leemos todo a memoria durante el parsing.
fn extract_audio_data(raw_data: &[u8], offset: u64, size: u64) -> Vec<u8> {
    let start = offset as usize;
    let end = start + size as usize;
    if end <= raw_data.len() {
        raw_data[start..end].to_vec()
    } else {
        // Si el offset/size apunta fuera del archivo, retornar lo que se pueda
        // (equivale al comportamiento defensivo del BinaryReader de C#)
        let safe_end = raw_data.len().min(end);
        if start < safe_end {
            raw_data[start..safe_end].to_vec()
        } else {
            Vec::new()
        }
    }
}

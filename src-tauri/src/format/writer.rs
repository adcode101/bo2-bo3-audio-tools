use byteorder::{LittleEndian, WriteBytesExt};
use md5::{Digest, Md5};
/// Escritor binario de archivos SABS/SABL.
///
/// Traducción directa de `SndAliasBankWriter.cs`.
/// Reemplaza `BinaryWriter` de C# con `byteorder::WriteBytesExt` + `std::io::Cursor`.
use std::io::{Cursor, Seek, SeekFrom, Write};

use super::constants::*;
use super::error::SndResult;
use super::types::*;

/// Escribe un `SndAliasBank` a un archivo en disco.
///
/// Equivalente a `SndAliasBank.Save(string path, ...)` de C#.
pub fn write_to_file(
    bank: &mut SndAliasBank,
    path: &str,
    auto_calculate: bool,
    fix_hashes: bool,
) -> SndResult<()> {
    let data = write_to_bytes(bank, auto_calculate, fix_hashes)?;
    std::fs::write(path, data)?;
    Ok(())
}

/// Escribe un `SndAliasBank` a un `Vec<u8>` en memoria.
///
/// Equivalente a `SndAliasBankWriter.Write(Stream, ...)` de C#.
pub fn write_to_bytes(
    bank: &mut SndAliasBank,
    auto_calculate: bool,
    fix_hashes: bool,
) -> SndResult<Vec<u8>> {
    let mut buffer = Vec::new();
    let mut cursor = Cursor::new(&mut buffer);

    let asset_reference_count = bank
        .asset_references
        .iter()
        .take_while(|r| r.is_some())
        .count() as u32;

    cursor.write_u32::<LittleEndian>(bank.magic)?;
    cursor.write_u32::<LittleEndian>(bank.version.to_raw())?;
    cursor.write_u32::<LittleEndian>(bank.size_of_audio_entry)?;
    cursor.write_u32::<LittleEndian>(bank.size_of_checksum_entry)?;
    cursor.write_u32::<LittleEndian>(bank.size_of_dependency_entry)?;
    cursor.write_u32::<LittleEndian>(bank.entries.len() as u32)?;
    // ¡CRÍTICO! En C# `assetReferenceCount` es `long` (0L), así que
    // `BinaryWriter.Write(long)` escribe 8 bytes. El reader lee 4 bytes
    // como dependencyCount + 4 bytes de padding = 8 bytes total.
    cursor.write_i64::<LittleEndian>(asset_reference_count as i64)?;

    let length_and_offsets_position = cursor.position();
    cursor.write_i64::<LittleEndian>(bank.length)?;
    cursor.write_i64::<LittleEndian>(bank.offset_of_entries)?;
    cursor.write_i64::<LittleEndian>(bank.offset_of_checksums)?;

    cursor.write_all(&bank.asset_link_identifier)?;

    for i in 0..MAX_REFERENCE_COUNT {
        let value = bank
            .asset_references
            .get(i)
            .and_then(|r| r.as_deref())
            .unwrap_or("");
        let bytes = value.as_bytes();
        let len = bytes.len().min(SIZE_OF_STRING_ENTRY as usize);
        cursor.write_all(&bytes[..len])?;
        let padding = vec![0u8; SIZE_OF_STRING_ENTRY as usize - len];
        cursor.write_all(&padding)?;
    }

    let current_pos = cursor.position() as usize;
    if current_pos < HEADER_ALIGNMENT as usize {
        let align = vec![0u8; HEADER_ALIGNMENT as usize - current_pos];
        cursor.write_all(&align)?;
    }

    if auto_calculate {
        write_calculated_data_and_structures(
            &mut cursor,
            bank,
            length_and_offsets_position,
            fix_hashes,
        )?;
    } else {
        write_data_and_structures(&mut cursor, bank)?;
    }

    drop(cursor);
    Ok(buffer)
}

/// Escribe datos de audio y entries sin recalcular offsets.
///
/// Traducción de `WriteDataAndStructures(BinaryWriter)` (C# líneas 76-110).
/// Usa los offsets tal como están almacenados en el banco.
fn write_data_and_structures(
    cursor: &mut Cursor<&mut Vec<u8>>,
    bank: &SndAliasBank,
) -> SndResult<()> {
    // Asegurar que el buffer tenga al menos el tamaño indicado por length
    let target_len = bank.length as usize;
    let current_len = cursor.get_ref().len();
    if current_len < target_len {
        cursor.get_mut().resize(target_len, 0);
    }

    // Escribir entries en su posición (C# línea 83)
    cursor.seek(SeekFrom::Start(bank.offset_of_entries as u64))?;
    for entry in &bank.entries {
        write_entry_t6(cursor, entry)?;

        // Guardar posición, escribir datos de audio en su offset, restaurar (C# líneas 96-103)
        let pos = cursor.position();
        cursor.seek(SeekFrom::Start(entry.offset as u64))?;
        cursor.write_all(entry.data.get())?;
        cursor.seek(SeekFrom::Start(pos))?;
    }

    // Escribir checksums (C# líneas 107-109)
    cursor.seek(SeekFrom::Start(bank.offset_of_checksums as u64))?;
    for hash in &bank.checksums {
        cursor.write_all(hash)?;
    }

    Ok(())
}

/// Escribe datos de audio recalculando offsets, tamaños y hashes.
///
/// Traducción de `WriteCalculatedDataAndStructures(...)` (C# líneas 117-176).
/// Este es el modo principal de escritura: recalcula todo iterativamente.
/// Esencial para la nueva característica de Batch Replacement.
fn write_calculated_data_and_structures(
    cursor: &mut Cursor<&mut Vec<u8>>,
    bank: &mut SndAliasBank, // ¡Ahora es mutable!
    length_and_offsets_position: u64,
    fix_hashes: bool,
) -> SndResult<()> {
    // ─── Escribir datos de audio secuencialmente (C# líneas 122-138) ────────
    // NOTA: El C# original NO alinea cada entry individual a 0x800.
    // Los datos se escriben contiguamente uno tras otro.
    for (i, entry) in bank.entries.iter_mut().enumerate() {
        let data = entry.data.get();
        entry.offset = cursor.position() as i64;
        entry.size = data.len() as i32;

        // Calcular MD5 si se pide (C# líneas 133-134)
        if fix_hashes {
            let mut hasher = Md5::new();
            hasher.update(data);
            bank.checksums[i] = hasher.finalize().into();
        }

        cursor.write_all(data)?;
    }

    // ─── Alinear y escribir entries ────────
    let file_len = cursor.get_ref().len() as u64;
    let align_bytes = padding_align(file_len, HEADER_ALIGNMENT as usize);
    if align_bytes > 0 {
        cursor.write_all(&vec![0u8; align_bytes as usize])?;
    }

    let entries_offset = cursor.position() as i64;
    for entry in &bank.entries {
        write_entry_for_version(cursor, entry, bank.version)?;
    }

    // ─── Alinear y escribir checksums ────────
    let file_len = cursor.get_ref().len() as u64;
    let align_bytes = padding_align(file_len, HEADER_ALIGNMENT as usize);
    if align_bytes > 0 {
        cursor.write_all(&vec![0u8; align_bytes as usize])?;
    }

    let hashes_offset = cursor.position() as i64;
    for hash in &bank.checksums {
        cursor.write_all(hash)?;
    }

    // ─── Padding Final ────────
    let file_len = cursor.get_ref().len() as u64;
    let align_bytes = padding_align(file_len, HEADER_ALIGNMENT as usize);
    if align_bytes > 0 {
        cursor.write_all(&vec![0u8; align_bytes as usize])?;
    }

    // ─── Corregir headers y memoria de la App ────────
    let final_length = cursor.get_ref().len() as i64;
    cursor.seek(SeekFrom::Start(length_and_offsets_position))?;
    cursor.write_i64::<LittleEndian>(final_length)?;
    cursor.write_i64::<LittleEndian>(entries_offset)?;
    cursor.write_i64::<LittleEndian>(hashes_offset)?;

    // ¡EL FIX DE LA UI! Actualizamos el banco maestro para que React lo vea
    bank.length = final_length;
    bank.offset_of_entries = entries_offset;
    bank.offset_of_checksums = hashes_offset;

    Ok(())
}

// ─── Helpers de escritura de entries por versión ────────────────────────────

/// Escribe una entry en formato T6 (el formato del writer original de C#).
///
/// Traducción de las líneas 86-93 y 148-155 de C#.
/// NOTA: El writer original de C# solo escribía formato T6 explícitamente.
fn write_entry_t6(cursor: &mut Cursor<&mut Vec<u8>>, entry: &SndAssetBankEntry) -> SndResult<()> {
    cursor.write_i32::<LittleEndian>(entry.identifier)?;
    cursor.write_i32::<LittleEndian>(entry.size)?;
    cursor.write_i32::<LittleEndian>(entry.offset as i32)?; // T6 usa 32 bits para offset
    cursor.write_i32::<LittleEndian>(entry.sample_count)?;

    // Sample rate flag (del variant T6)
    let sample_rate_flag = match &entry.version_data {
        EntryVersion::T6(f) => f.sample_rate_flag,
        EntryVersion::T7(f) => f.sample_rate_flag,
        _ => 0, // Fallback, no debería ocurrir
    };
    cursor.write_u8(sample_rate_flag)?;
    cursor.write_u8(entry.channel_count)?;
    cursor.write_u8(if entry.loop_flag { 1 } else { 0 })?;
    cursor.write_u8(entry.format as u8)?;

    Ok(())
}

/// Escribe una entry en formato T7.
fn write_entry_t7(cursor: &mut Cursor<&mut Vec<u8>>, entry: &SndAssetBankEntry) -> SndResult<()> {
    cursor.write_i32::<LittleEndian>(entry.identifier)?;
    cursor.write_i32::<LittleEndian>(entry.size)?;
    cursor.write_i32::<LittleEndian>(entry.sample_count)?;

    let (pad, unknown, sample_rate_flag) = match &entry.version_data {
        EntryVersion::T7(f) => (f.pad, f.unknown, f.sample_rate_flag),
        _ => (0, 0, 0),
    };

    cursor.write_i32::<LittleEndian>(pad)?;
    cursor.write_i64::<LittleEndian>(entry.offset)?; // T7 usa 64 bits
    cursor.write_u8(sample_rate_flag)?;
    cursor.write_u8(entry.channel_count)?;
    cursor.write_u8(if entry.loop_flag { 1 } else { 0 })?;
    cursor.write_u8(entry.format as u8)?;
    cursor.write_i64::<LittleEndian>(unknown)?;

    Ok(())
}

/// Escribe una entry en formato IW7.
fn write_entry_iw7(cursor: &mut Cursor<&mut Vec<u8>>, entry: &SndAssetBankEntry) -> SndResult<()> {
    cursor.write_i32::<LittleEndian>(entry.identifier)?;
    cursor.write_i32::<LittleEndian>(entry.size)?;

    let (unknown, unknown2, unknown3, sample_rate) = match &entry.version_data {
        EntryVersion::IW7(f) => (f.unknown, f.unknown2, f.unknown3, f.sample_rate),
        _ => (0, 0, [0u8; 9], 0),
    };

    cursor.write_i32::<LittleEndian>(unknown)?;
    cursor.write_i32::<LittleEndian>(entry.sample_count)?;
    cursor.write_i32::<LittleEndian>(unknown2)?;
    cursor.write_i64::<LittleEndian>(entry.offset)?;
    cursor.write_u32::<LittleEndian>(sample_rate)?;
    cursor.write_u8(entry.channel_count)?;
    cursor.write_u8(if entry.loop_flag { 1 } else { 0 })?;
    cursor.write_u8(entry.format as u8)?;
    cursor.write_all(&unknown3)?;

    Ok(())
}

/// Despacha la escritura de una entry al formato correcto según la versión del banco.
fn write_entry_for_version(
    cursor: &mut Cursor<&mut Vec<u8>>,
    entry: &SndAssetBankEntry,
    version: GameVersion,
) -> SndResult<()> {
    match version {
        GameVersion::T6 => write_entry_t6(cursor, entry),
        GameVersion::T7 => write_entry_t7(cursor, entry),
        GameVersion::IW7 => write_entry_iw7(cursor, entry),
    }
}

// ─── Utilidades ─────────────────────────────────────────────────────────────

/// Calcula los bytes necesarios para alinear `num` al múltiplo de `align_to`.
///
/// Traducción exacta de `PaddingAlign(long num, int alignTo)` (C# línea 112-115):
/// `num % alignTo == 0 ? num : alignTo - num % alignTo`
/// NOTA: En C# original retorna `num` si ya está alineado (posible bug).
/// Aquí retornamos 0 si ya está alineado (comportamiento correcto para padding).
fn padding_align(num: u64, align_to: usize) -> u64 {
    let align_to = align_to as u64;
    if num % align_to == 0 {
        0
    } else {
        align_to - (num % align_to)
    }
}

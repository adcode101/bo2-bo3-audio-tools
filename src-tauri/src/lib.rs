pub mod commands;
pub mod converter;
pub mod format;
pub mod names;
pub mod replacement;

use commands::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::open_bank,
            commands::save_bank,
            commands::save_bank_as,
            commands::get_entry_audio,
            commands::export_entry,
            commands::export_batch,
            commands::replace_single,
            commands::replace_batch,
            commands::set_ffmpeg_path,
            commands::check_ffmpeg,
            commands::get_bank_info,
        ])
        .register_uri_scheme_protocol("bo2", move |app, request| {
            let path = request.uri().path();

            if let Some(index_str) = path.strip_prefix("/audio/") {
                if let Ok(index) = index_str.parse::<usize>() {
                    use crate::format::types::AudioFormat;
                    use tauri::Manager;

                    let state = app.app_handle().state::<AppState>();
                    let bank_guard = state.bank.lock().unwrap();

                    if let Some(bank) = bank_guard.as_ref() {
                        if index < bank.entries.len() {
                            let entry = &bank.entries[index];
                            let data = entry.data.get();

                            let (mime, payload) = match entry.format {
                                AudioFormat::Pcms16 => {
                                    let sr = entry.sample_rate().unwrap_or(48000);
                                    (
                                        "audio/wav",
                                        commands::wrap_pcm_as_wav(data, entry.channel_count, sr),
                                    )
                                }
                                AudioFormat::Flac => {
                                    ("audio/flac", commands::wrap_flac(entry, data))
                                }
                                AudioFormat::Mp3 => ("audio/mpeg", data.to_vec()),
                                AudioFormat::Xma4 => ("application/octet-stream", vec![]),
                            };

                            let total = payload.len();

                            // Webview2 envía Range requests para audio — hay que responder con 206
                            let range_str = request
                                .headers()
                                .get("Range")
                                .and_then(|v| v.to_str().ok())
                                .map(|s| s.to_string());

                            if let Some(range) = range_str {
                                if let Some((start, end)) = parse_byte_range(&range, total) {
                                    let body = payload[start..=end].to_vec();
                                    return tauri::http::Response::builder()
                                        .status(206)
                                        .header("Content-Type", mime)
                                        .header(
                                            "Content-Range",
                                            format!("bytes {}-{}/{}", start, end, total),
                                        )
                                        .header("Content-Length", body.len().to_string())
                                        .header("Accept-Ranges", "bytes")
                                        .header("Access-Control-Allow-Origin", "*")
                                        .body(body)
                                        .unwrap();
                                }
                            }

                            return tauri::http::Response::builder()
                                .status(200)
                                .header("Content-Type", mime)
                                .header("Content-Length", total.to_string())
                                .header("Accept-Ranges", "bytes")
                                .header("Access-Control-Allow-Origin", "*")
                                .body(payload)
                                .unwrap();
                        }
                    }
                }
            }

            tauri::http::Response::builder()
                .status(404)
                .body(vec![])
                .unwrap()
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Parsea un header Range de HTTP ("bytes=start-end" o "bytes=start-").
/// Devuelve (start, end) inclusive, ambos dentro de [0, total_len-1].
fn parse_byte_range(range: &str, total_len: usize) -> Option<(usize, usize)> {
    let range = range.strip_prefix("bytes=")?;
    let mut parts = range.splitn(2, '-');
    let start: usize = parts.next()?.parse().ok()?;
    let end: usize = parts
        .next()
        .and_then(|s| if s.is_empty() { None } else { s.parse().ok() })
        .unwrap_or_else(|| total_len.saturating_sub(1));
    let end = end.min(total_len.saturating_sub(1));
    if start > end {
        return None;
    }
    Some((start, end))
}

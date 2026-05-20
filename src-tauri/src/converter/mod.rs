/// Módulo `converter` — Conversión de formatos de audio via FFmpeg.
///
/// Estructura:
/// - `ffmpeg`: Wrapper de FFmpeg con std::process::Command.

pub mod ffmpeg;

pub use ffmpeg::{FfmpegConverter, ConvertOptions};

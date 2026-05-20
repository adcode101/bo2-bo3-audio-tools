use regex::Regex;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::format::error::{SndError, SndResult};
use crate::format::types::AudioFormat;

// --- INICIO MODO SIGILO (Evita el parpadeo de CMD en Windows) ---
#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Crea un comando de sistema estricto sin ventana gráfica
fn make_hidden_command<S: AsRef<OsStr>>(program: S) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}
// --- FIN MODO SIGILO ---

/// Opciones de conversión equivalentes a `ConvertOptions` de C#.
#[derive(Debug, Clone)]
pub struct ConvertOptions {
    pub channels: u8,
    pub sample_rate: u32,
}

impl ConvertOptions {
    fn to_ffmpeg_args(&self) -> Vec<String> {
        vec![
            "-ac".to_string(),
            self.channels.to_string(),
            "-ar".to_string(),
            self.sample_rate.to_string(),
        ]
    }
}

#[derive(Debug, Clone)]
pub struct FfmpegConverter {
    ffmpeg_path: PathBuf,
}

impl FfmpegConverter {
    pub fn new(ffmpeg_path: PathBuf) -> SndResult<Self> {
        if !ffmpeg_path.exists() {
            return Err(SndError::FfmpegNotFound {
                path: ffmpeg_path.display().to_string(),
            });
        }
        Ok(Self { ffmpeg_path })
    }

    pub fn find(custom_path: Option<&Path>) -> SndResult<Self> {
        if let Some(path) = custom_path {
            if path.exists() {
                return Self::new(path.to_path_buf());
            }
        }

        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                let portable_path = exe_dir.join("bin").join(ffmpeg_binary_name());
                if portable_path.exists() {
                    return Self::new(portable_path);
                }
                let direct_path = exe_dir.join(ffmpeg_binary_name());
                if direct_path.exists() {
                    return Self::new(direct_path);
                }
            }
        }

        let path_name = ffmpeg_binary_name();
        if which_exists(&path_name) {
            return Ok(Self {
                ffmpeg_path: PathBuf::from(path_name),
            });
        }

        Err(SndError::FfmpegNotFound {
            path: "No se encontró FFmpeg en bin/, junto al ejecutable, ni en PATH".to_string(),
        })
    }

    pub fn can_convert(&self) -> bool {
        make_hidden_command(&self.ffmpeg_path)
            .arg("-version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    pub fn convert_to_flac(
        &self,
        input_path: &Path,
        options: &ConvertOptions,
    ) -> SndResult<Vec<u8>> {
        let mut args = vec![
            "-i".to_string(),
            input_path.display().to_string(),
            "-f".to_string(),
            "flac".to_string(),
            "-sample_fmt".to_string(),
            "s16".to_string(),
            "-compression_level".to_string(),
            "8".to_string(),
            "-frame_size".to_string(),
            "1024".to_string(),
            "-lpc_coeff_precision".to_string(),
            "10".to_string(),
            "-max_partition_order".to_string(),
            "5".to_string(),
            "-min_partition_order".to_string(),
            "0".to_string(),
            "-ch_mode".to_string(),
            "mid_side".to_string(),
            "-map_metadata".to_string(),
            "-1".to_string(),
            "-fflags".to_string(),
            "+bitexact".to_string(),
        ];

        args.extend(options.to_ffmpeg_args());
        args.extend(["-y".to_string(), "-".to_string()]);

        let raw_bytes = self.execute_to_bytes(&args)?;

        if let Some(headerless_bytes) = strip_flac_header(&raw_bytes) {
            Ok(headerless_bytes)
        } else {
            Ok(raw_bytes)
        }
    }

    pub fn convert_to_headerless_wav(
        &self,
        input_path: &Path,
        options: &ConvertOptions,
    ) -> SndResult<Vec<u8>> {
        let mut args = vec![
            "-i".to_string(),
            input_path.display().to_string(),
            "-f".to_string(),
            "s16le".to_string(),
        ];
        args.extend(options.to_ffmpeg_args());
        args.extend(["-y".to_string(), "-".to_string()]);

        self.execute_to_bytes(&args)
    }

    pub fn convert_to_mp3(
        &self,
        input_path: &Path,
        options: &ConvertOptions,
    ) -> SndResult<Vec<u8>> {
        let mut args = vec![
            "-i".to_string(),
            input_path.display().to_string(),
            "-f".to_string(),
            "mp3".to_string(),
        ];
        args.extend(options.to_ffmpeg_args());
        args.extend(["-y".to_string(), "-".to_string()]);

        self.execute_to_bytes(&args)
    }

    pub fn convert_to_format(
        &self,
        input_path: &Path,
        format: AudioFormat,
        options: &ConvertOptions,
    ) -> SndResult<Vec<u8>> {
        match format {
            AudioFormat::Flac => self.convert_to_flac(input_path, options),
            AudioFormat::Pcms16 => self.convert_to_headerless_wav(input_path, options),
            AudioFormat::Mp3 => self.convert_to_mp3(input_path, options),
            AudioFormat::Xma4 => Err(SndError::UnsupportedFormatForReplacement {
                format: "XMA4".to_string(),
            }),
        }
    }

    pub fn get_duration_ms(&self, input_path: &Path) -> SndResult<f64> {
        let output = make_hidden_command(&self.ffmpeg_path)
            .args(["-i", &input_path.display().to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()?;

        let stderr = String::from_utf8_lossy(&output.stderr);
        parse_duration_from_ffmpeg_output(&stderr)
    }

    pub fn get_duration_ms_from_bytes(&self, data: &[u8], extension: &str) -> SndResult<f64> {
        let temp_dir = std::env::temp_dir();
        let temp_path = temp_dir.join(format!("bo2ss_dur_{}.{}", std::process::id(), extension));

        std::fs::write(&temp_path, data)?;
        let result = self.get_duration_ms(&temp_path);
        let _ = std::fs::remove_file(&temp_path);

        result
    }

    pub fn recompress_flac_to_fit(
        &self,
        input_path: &Path,
        max_bytes: usize,
        options: &ConvertOptions,
    ) -> SndResult<Option<Vec<u8>>> {
        let result = self.convert_to_flac(input_path, options)?;
        if result.len() <= max_bytes {
            return Ok(Some(result));
        }

        let sample_rates_to_try = [44100u32, 32000, 24000, 16000, 12000, 8000];
        for &sr in &sample_rates_to_try {
            if sr >= options.sample_rate {
                continue;
            }
            let lower_options = ConvertOptions {
                channels: options.channels,
                sample_rate: sr,
            };
            let result = self.convert_to_flac(input_path, &lower_options)?;
            if result.len() <= max_bytes {
                return Ok(Some(result));
            }
        }
        Ok(None)
    }

    fn execute_to_bytes(&self, args: &[String]) -> SndResult<Vec<u8>> {
        let output = make_hidden_command(&self.ffmpeg_path)
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(SndError::FfmpegFailed {
                exit_code: output.status.code().unwrap_or(-1),
                stderr: stderr.chars().take(500).collect(),
            });
        }

        Ok(output.stdout)
    }
}

fn parse_duration_from_ffmpeg_output(output: &str) -> SndResult<f64> {
    let re = Regex::new(r"Duration:\s*(\d{2}):(\d{2}):(\d{2})\.(\d{2})").unwrap();

    if let Some(caps) = re.captures(output) {
        let hours: f64 = caps[1].parse().unwrap_or(0.0);
        let minutes: f64 = caps[2].parse().unwrap_or(0.0);
        let seconds: f64 = caps[3].parse().unwrap_or(0.0);
        let centiseconds: f64 = caps[4].parse().unwrap_or(0.0);

        let total_ms = (hours * 3600.0 + minutes * 60.0 + seconds) * 1000.0 + centiseconds * 10.0;
        Ok(total_ms)
    } else {
        Err(SndError::DurationParseError)
    }
}

fn ffmpeg_binary_name() -> String {
    if cfg!(target_os = "windows") {
        "ffmpeg.exe".to_string()
    } else {
        "ffmpeg".to_string()
    }
}

fn which_exists(name: &str) -> bool {
    let cmd = if cfg!(target_os = "windows") {
        make_hidden_command("where")
            .arg(name)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
    } else {
        make_hidden_command("which")
            .arg(name)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
    };

    cmd.map(|s| s.success()).unwrap_or(false)
}

fn strip_flac_header(flac_data: &[u8]) -> Option<Vec<u8>> {
    if !flac_data.starts_with(b"fLaC") {
        return None;
    }

    let mut offset = 4;
    while offset + 4 <= flac_data.len() {
        let header_byte = flac_data[offset];
        let is_last_block = (header_byte & 0x80) != 0;

        let block_length = ((flac_data[offset + 1] as usize) << 16)
            | ((flac_data[offset + 2] as usize) << 8)
            | (flac_data[offset + 3] as usize);

        offset += 4 + block_length;

        if is_last_block {
            if offset <= flac_data.len() {
                return Some(flac_data[offset..].to_vec());
            } else {
                return None;
            }
        }
    }
    None
}

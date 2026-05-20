# BO2 | BO3 Audio Tools

Audio editing tool for modding *Call of Duty: Black Ops II* and *Black Ops III*. Allows you to view, play, replace, and export (both individually and in batch) binary audio files (`.sabs` / `.sabl`) directly from a desktop interface, without needing advanced technical knowledge.

---

## What Is It?

BO2 and BO3 store their sound effects, music, and voice lines in proprietary audio bank files (`.sabs` and `.sabl`). This program acts as a visual editor for those files, replicating and extending the functionality of [Black Ops II Sound Studio](https://github.com/master131/Black-Ops-II-Sound-Studio.git) with performance improvements, internationalization, and batch export.

**Supported games:**
- Call of Duty: Black Ops II (T6 | `sabs` and `sabl` formats)
- Call of Duty: Black Ops III (T7 | `sabs` and `sabl` formats)

**Supported audio formats:** FLAC, PCM S16, MP3 (reading); FLAC, WAV, MP3 (writing/replacement).

> [!WARNING]
> Call of Duty: Infinite Warfare (T8 | `sabs` and `sabl` format) was not tested so its compatibility is not assured, but it should be since it uses the same engine as BO3.

---

> [!TIP]
> It is recommended to make a backup copy of the original file (`.sabs` or `.sabl`) before making any replacement.

## User Guide

### 1. Open an Audio Bank File

Click the **OPEN** button in the welcome section or in the top bar and select a `.sabs` or `.sabl` file from your game installation or modding project.

![Step 1: Open audio bank file](./public/img-en/welcome.png)

### 2. Browse and Preview Entries

The central table displays all audio entries in the bank. Click on an entry to select it. Press **space** or right-click → **Play** to preview the audio directly in the app.

![Step 2: Entry table and player](./public/img-en/options.png)

### 3. Replace a Single Audio Entry

Right-click on the entry you want to replace and select **Replace audio**. Choose your replacement file (`.flac`, `.wav`, `.mp3`, etc.) and the application will automatically convert it to the entry's original format.

![Step 3: Single replacement](./public/img-en/replace-1.png)

> **Requirement:** FFmpeg must be available and the save mode set to Recalculate. See the Configuration section.

> **Download FFmpeg:** [https://ffmpeg.org/releases/ffmpeg-8.1.1.tar.xz](https://ffmpeg.org/releases/ffmpeg-8.1.1.tar.xz) and in settings select the path where you saved ffmpeg.exe.

### 3.1 Export a Single Audio Entry

Right-click on the entry you want to export and select **Export audio**. Choose the destination folder and the application will automatically export it in the entry's original format.

![Step 3.1: Export audio](./public/img-en/export-1.png)

### 4. Batch Replacement and Export

Select multiple entries (click + drag, or click + Shift/Ctrl) and use the buttons that appear in the top bar:

- **⚡ BATCH REPLACE** — Replace multiple entries at once.
- **⬇ EXPORT** — Export selected audio to a folder of your choice.

Exported files use their internal game name if available in the name dictionary, or `Sound #N.ext` as a fallback.

![Step 4: Batch replacement and export](./public/img-en/batch.png)

### 5. Save the Modified File

- **SAVE** — Overwrites the original file.
- **SAVE AS** — Saves a copy to a new location (recommended to keep the original intact).

### 6. Configuration (FFmpeg and Language)

Open the configuration panel with the **⚙** button in the top bar.

- **FFmpeg:** Download ffmpeg and select `ffmpeg.exe` in the path where you saved it (you don't need to run ffmpeg.exe, just download it and select the path). The green indicator confirms it was detected correctly.
- **Save mode:** Choose between *Recalculate* (recommended) or *In-Place* (experimental).
- **Background music:** You can pause/resume and adjust the volume of the background audio.
- **Language:** Switch between Spanish and English without restarting the application.

![Step 5: Configuration panel with language selector](./public/img-en/settings.png)

---

---
## For Developers

### Technology Stack

| Layer | Technology |
|---|---|
| Frontend | React 19 + TypeScript + Vite |
| Styles | TailwindCSS v4 |
| Backend | Rust (binary format logic) |
| Bridge | Tauri v2 |
| Conversion | FFmpeg (external process) |
| i18n | react-i18next + i18next |

### Project Structure

```
bo2-sound-studio/
├── src/                     # React/TypeScript frontend
│   ├── components/          # UI components
│   ├── hooks/               # useTauriCommands (React↔Tauri bridge)
│   ├── locales/             # Translations (es.json, en.json)
│   └── i18n.ts              # i18next configuration
├── src-tauri/
│   ├── src/
│   │   ├── commands.rs      # Tauri commands (#[tauri::command])
│   │   ├── format/          # Binary reader/writer (.sabs/.sabl)
│   │   ├── replacement/     # Replacement logic (single/batch)
│   │   └── converter/       # FFmpeg bridge
│   └── binaries/            # Bundled FFmpeg (not included in the project)
└── tauri.conf.json
```

### Bundled FFmpeg Configuration

To distribute the app with FFmpeg included (zero-setup for the end user):

1. Get your system's target triple:
   ```bash
   rustc -Vv | grep host
   # Example: host: x86_64-pc-windows-msvc
   ```
2. Download `ffmpeg.exe` and rename it with the target triple:
   ```
   ffmpeg-x86_64-pc-windows-msvc.exe
   ```
3. Place it in `src-tauri/binaries/`.
4. The `tauri.conf.json` file is already configured with `externalBin: ["binaries/ffmpeg"]`.

In production, the executable is installed alongside the app and the backend detects it automatically in `bin/ffmpeg.exe` or directly in the executable directory (the final app size will be larger due to ffmpeg, which is why it's not included in the project).

### Build and Run

```bash
# Clone the repository
git clone https://github.com/adcode101/bo2-bo3-audio-tools.git
cd bo2-bo3-audio-tools

# Install Node dependencies
pnpm install

# Development mode (hot-reload)
pnpm tauri dev

# Production build (generates installer in src-tauri/target/release/bundle/)
# pnpm tauri build
```

**System requirements:**
- [Rust](https://rustup.rs/) (stable, 1.77+)
- [Node.js](https://nodejs.org/) (18+) + pnpm
- [FFmpeg](https://ffmpeg.org/) (for audio replacement)

---

## Credits

This project would not have been possible without the prior work of the community:

- To the **master131** team — [Black Ops II Sound Studio](https://github.com/master131/Black-Ops-II-Sound-Studio.git) original in C#. Their analysis of the binary `.sabs`/`.sabl` format is the foundation of all read/write logic in this project.
- **Black Ops II and III modding community** — For documenting the audio bank format, name dictionaries, and T6/T7 engine behavior over the years.
- **FFmpeg contributors** — For providing the free and open-source audio conversion tool on which the replacement engine is based.
- **Music:**
    - **Background music:** - Created by the sound and music team of the custom map [FARM SURVIVAL](https://steamcommunity.com/sharedfiles/filedetails/?id=3626955596&searchtext=farm)
    - **Original composition:** - Owned by Activision / Treyarch
- **Images:**
    - **Background image:** - Created by the user of reddit [r/CODZombies](https://www.reddit.com/r/CODZombies/), see at: (https://i.imgur.com/4louWCy.jpeg)
    - **Reference illustration** - Owned by Activision / Treyarch

---

## Legal Notice

This project is open-source, non-profit, developed for educational purposes and to facilitate the creation of mods for *Call of Duty* games.

**BO2 | BO3 Audio Tools** is not affiliated with, endorsed by, or approved by Activision Publishing, Inc. or Treyarch. All game names, logos, characters, audio names, and other assets from *Call of Duty: Black Ops II* and *Call of Duty: Black Ops III* are registered trademarks and intellectual property of their respective owners (Activision / Treyarch). This software does not distribute, extract, or reproduce any copyrighted assets; it solely provides a technical interface for users to manage files they already legally own.

The use of this software is the sole responsibility of the end user. The authors assume no liability for any misuse of the program.

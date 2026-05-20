import { useState, useCallback, useEffect } from "react";
import { useTauriCommands } from "./hooks/useTauriCommands";
import { HeaderBar } from "./components/HeaderBar";
import { AudioTable } from "./components/AudioTable";
import { WelcomeScreen } from "./components/WelcomeScreen";
import { StatusBar } from "./components/StatusBar";
import { SettingsPanel } from "./components/SettingsPanel";
import { Toaster } from "react-hot-toast";
import { useBackgroundMusic } from "./hooks/useBackgroundMusic";

function App() {
  const {
    bank,
    loading,
    error,
    clearError,
    openBank,
    saveBank,
    saveBankAs,
    exportEntry,
    exportBatch,
    replaceSingle,
    replaceBatch,
    checkFfmpeg,
    setFfmpegPath,
  } = useTauriCommands();

  const [selectedIndices, setSelectedIndices] = useState<Set<number>>(
    new Set()
  );
  const [modifiedIndices, setModifiedIndices] = useState<Set<number>>(
    new Set()
  );
  const [settingsOpen, setSettingsOpen] = useState(false);

  // UX Mejoras
  const [playingEntry, setPlayingEntry] = useState<{ index: number; format: string; url: string } | null>(null);

  /** Detiene el audio actual */
  const handleStopAudio = useCallback(() => {
    setPlayingEntry(null);
  }, []);

  /** Obtiene y reproduce el audio de una entry usando protocolo asset */
  const handlePlayAudio = useCallback((index: number) => {
    if (!bank) return;
    const entry = bank.entries[index];

    // En Tauri v2 Webview2 (Windows), el custom scheme se accede con http://{scheme}.localhost/
    // Añadimos cache-buster para forzar actualización tras reemplazo
    const url = `http://bo2.localhost/audio/${index}?t=${Date.now()}`;
    setPlayingEntry({ index, format: entry.format, url });
  }, [bank]);

  /** Global Hotkeys: Espacio (play/pause), Esc (stop) */
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      // Ignorar si el usuario está escribiendo en un input
      if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) {
        return;
      }

      if (e.key === "Escape") {
        handleStopAudio();
      } else if (e.key === " " && selectedIndices.size === 1) {
        e.preventDefault();
        const index = Array.from(selectedIndices)[0];
        // Si ya está sonando ese índice, el AudioPlayer interno ya maneja el toggle pause.
        // Si no está sonando, lo cargamos.
        if (!playingEntry || playingEntry.index !== index) {
          handlePlayAudio(index);
        }
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [selectedIndices, playingEntry, handleStopAudio, handlePlayAudio]);

  /** Exportar con nombre sugerido: nombre del diccionario o "Sound #N.ext" (igual que el C# original) */
  const handleExport = useCallback(
    async (index: number) => {
      if (!bank) return;
      const entry = bank.entries[index];
      const ext =
        entry.format === "FLAC" ? "flac"
          : entry.format === "MP3" ? "mp3"
            : entry.format === "PCM" ? "wav"
              : "bin";
      // SIEMPRE añade la extensión real al final del nombre base.
      // Aplana rutas embebidas del diccionario: "en\vox\audio.snd" → "audio.snd.flac"
      const rawName = entry.name && entry.name.trim().length > 0
        ? entry.name.trim()
        : `Sound #${index + 1}`;
      const baseName = rawName.split(/[/\\]/).pop() || rawName;
      const suggestedName = `${baseName}.${ext}`;
      await exportEntry(index, suggestedName);
    },
    [bank, exportEntry]
  );

  /** Exportar las entries seleccionadas a un directorio */
  const handleBatchExport = useCallback(async () => {
    if (selectedIndices.size === 0) return;
    const indices = Array.from(selectedIndices).sort((a, b) => a - b);
    await exportBatch(indices);
  }, [selectedIndices, exportBatch]);

  /** Reemplazo individual desde menú contextual */
  const handleReplaceSingle = useCallback(
    async (index: number) => {
      const res = await replaceSingle(index);
      if (res && res.result) {
        setModifiedIndices((prev) => new Set([...prev, index]));
      }
    },
    [replaceSingle]
  );

  /** Batch replacement con las entries seleccionadas */
  const handleBatchReplace = useCallback(async () => {
    if (selectedIndices.size === 0) return;
    const indices = Array.from(selectedIndices).sort((a, b) => a - b);
    const res = await replaceBatch(indices, false);
    if (res && res.result) {
      setModifiedIndices(
        (prev) => new Set([...prev, ...indices])
      );
    }
  }, [selectedIndices, replaceBatch]);

  const { fadeVolume, togglePlayPause, isPlaying, volume, setMusicVolume } = useBackgroundMusic();

  // Cuando se abre un banco, bajar volumen al 30% del actual (70% menos)
  const handleOpenWithFade = useCallback(async () => {
    await openBank();
    if (bank) { // openBank cambia el estado después, pero podemos ejecutar fade cuando bank no sea null
      // Mejor: detectar cambio de bank
    }
  }, [openBank]);

  // Efecto para detectar cuando bank cambia de null a algo
  // Efecto para controlar volumen según si hay banco cargado
  useEffect(() => {
    if (bank) {
      // Al abrir un archivo, bajar volumen al 30% (0.3) de forma gradual
      fadeVolume(0.15, 1500);
    } else {
      // Al volver a la pantalla de bienvenida, restaurar volumen al 100% (1.0)
      fadeVolume(0.8, 1500);
    }
  }, [bank, fadeVolume]);

  return (
    <div className="flex flex-col h-screen bg-bo-black">
      {/* Header */}
      <HeaderBar
        bank={bank}
        loading={loading}
        onOpen={openBank}
        onSave={saveBank}
        onSaveAs={saveBankAs}
        onSettings={() => setSettingsOpen(true)}
        selectedCount={selectedIndices.size}
        onBatchReplace={handleBatchReplace}
        onBatchExport={handleBatchExport}
      />

      {/* Main Content */}
      {bank ? (
        <AudioTable
          entries={bank.entries}
          selectedIndices={selectedIndices}
          modifiedIndices={modifiedIndices}
          onSelectionChange={setSelectedIndices}
          onExport={handleExport}
          onReplaceSingle={handleReplaceSingle}
          onPlayAudio={handlePlayAudio}
        />
      ) : (
        <WelcomeScreen onOpen={openBank} loading={loading} />
      )}

      {/* Status Bar */}
      <StatusBar
        bank={bank}
        loading={loading}
        error={error}
        selectedCount={selectedIndices.size}
        onClearError={clearError}
        playingEntry={playingEntry}
        onStopAudio={handleStopAudio}
      />

      {/* Settings Modal */}
      <SettingsPanel
        isOpen={settingsOpen}
        onClose={() => setSettingsOpen(false)}
        onCheckFfmpeg={checkFfmpeg}
        onSetFfmpegPath={setFfmpegPath}
        isMusicPlaying={isPlaying}
        musicVolume={volume}
        onToggleMusic={togglePlayPause}
        onMusicVolumeChange={setMusicVolume}
      />

      {/* Global Toasts */}
      <Toaster
        position="bottom-right"
        toastOptions={{
          style: {
            background: '#1a1a1a',
            color: '#d4d4d4',
            border: '1px solid #333333',
          },
        }}
      />
    </div>
  );
}

export default App;

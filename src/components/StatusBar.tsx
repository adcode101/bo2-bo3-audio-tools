import type { BankInfo } from "../types";
import { AudioPlayer } from "./AudioPlayer";
import { FiHardDrive, FiCheckCircle, FiAlertTriangle, FiX, FiInfo } from "react-icons/fi";
import { IoSkullOutline } from "react-icons/io5";

interface StatusBarProps {
  bank: BankInfo | null;
  loading: boolean;
  error: string | null;
  selectedCount: number;
  onClearError: () => void;
  playingEntry: { index: number; format: string; url: string } | null;
  onStopAudio: () => void;
}

export function StatusBar({
  bank,
  loading,
  error,
  selectedCount,
  onClearError,
  playingEntry,
  onStopAudio,
}: StatusBarProps) {
  return (
    <footer className="relative flex items-center justify-between px-4 py-1.5 bg-gradient-to-r from-bo-darker via-black to-bo-darker border-t-2 border-bo-orange/50 text-xs h-10 shadow-[0_-2px_10px_rgba(0,0,0,0.5)] overflow-hidden">
      {/* Textura de metal oxidado */}
      <div className="absolute inset-0 opacity-20 pointer-events-none"
        style={{
          backgroundImage: `repeating-linear-gradient(45deg, #2a2a2a 0px, #2a2a2a 2px, #1a1a1a 2px, #1a1a1a 8px)`
        }} />
      {/* Sangre goteando */}
      <div className="absolute top-0 left-10 w-0.5 h-full bg-red-800/30 animate-pulse"></div>
      <div className="absolute top-0 right-20 w-0.5 h-3/4 bg-red-800/20"></div>

      {/* Left: Status */}
      <div className="flex items-center gap-4 w-1/3 z-10">
        {loading && (
          <div className="flex items-center gap-2 text-bo-orange bg-black/40 px-2 py-0.5 rounded-sm">
            <div className="w-2 h-2 bg-bo-orange rounded-full animate-pulse" />
            <span className="tracking-wider">PROCESANDO...</span>
          </div>
        )}

        {error && (
          <div className="flex items-center gap-2 text-bo-red bg-black/60 px-2 py-0.5 rounded-sm max-w-[300px]">
            <IoSkullOutline className="text-bo-red animate-pulse" />
            <span className="truncate font-mono">{error}</span>
            <button
              onClick={onClearError}
              className="text-bo-text-dim hover:text-bo-orange shrink-0 ml-1"
            >
              <FiX />
            </button>
          </div>
        )}

        {!loading && !error && bank && (
          <div className="flex items-center gap-2 text-bo-text-dim bg-black/30 px-2 py-0.5 rounded-sm">
            <FiHardDrive className="text-bo-orange" />
            <span className="font-mono">
              {bank.entry_count} ENTRIES • {bank.version}
            </span>
          </div>
        )}
      </div>

      {/* Center: Audio Player */}
      <div className="flex-1 flex justify-center w-1/3 absolute left-1/2 -translate-x-1/2 z-20 bottom-0.5">
        {playingEntry && (
          <AudioPlayer
            key={playingEntry.url}
            entryIndex={playingEntry.index}
            format={playingEntry.format}
            audioUrl={playingEntry.url}
            onClose={onStopAudio}
          />
        )}
      </div>

      {/* Right: Selection info */}
      <div className="flex items-center justify-end gap-4 text-bo-text-dim w-1/3 ml-auto z-10">
        {selectedCount > 0 && (
          <div className="flex items-center gap-1 text-bo-orange bg-black/40 px-2 py-0.5 rounded-sm">
            <FiCheckCircle />
            <span>{selectedCount} SELECTED</span>
          </div>
        )}
        <div className="flex items-center gap-1 font-mono text-[10px]">
          <FiInfo />
          <span>BO2 | BO3 AUDIO TOOLS v0.1.0</span>
        </div>
      </div>
    </footer>
  );
}
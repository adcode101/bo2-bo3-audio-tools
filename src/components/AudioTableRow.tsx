import React from "react";
import type { EntryInfo } from "../types";
import { FiRepeat } from "react-icons/fi";

interface AudioTableRowProps {
  entry: EntryInfo;
  index: number;
  isSelected: boolean;
  isModified: boolean;
  showShortName: boolean;
  onRowClick: (index: number, e: React.MouseEvent) => void;
  onContextMenu: (index: number, e: React.MouseEvent) => void;
  onCheckboxChange: (index: number, e: React.ChangeEvent<HTMLInputElement>) => void;
}

function formatSize(bytes: number): string {
  if (bytes >= 1048576) return (bytes / 1048576).toFixed(2) + " MB";
  if (bytes >= 1024) return (bytes / 1024).toFixed(1) + " KB";
  return bytes + " B";
}

function formatDuration(ms: number | null): string {
  if (ms === null || ms <= 0) return "--:--";
  const totalSeconds = Math.floor(ms / 1000);
  const minutes = Math.floor(totalSeconds / 60);
  const seconds = totalSeconds % 60;
  return `${minutes.toString().padStart(2, "0")}:${seconds.toString().padStart(2, "0")}`;
}

function formatSampleRate(sr: number | null): string {
  if (sr === null) return "--";
  return (sr / 1000).toFixed(0) + " kHz";
}

export const AudioTableRow = React.memo(({
  entry,
  index,
  isSelected,
  isModified,
  showShortName,
  onRowClick,
  onContextMenu,
  onCheckboxChange,
}: AudioTableRowProps) => {
  const displayName = entry.name
    ? (showShortName ? (entry.name.split('\\').pop()?.split('/').pop() || entry.name) : entry.name)
    : "—";

  return (
    <tr
      data-index={index}
      onClick={(e) => onRowClick(index, e)}
      onContextMenu={(e) => onContextMenu(index, e)}
      className={`
        border-b border-bo-orange/10 cursor-pointer transition-colors duration-75
        ${isSelected ? "bg-bo-orange/20 shadow-[inset_0_0_0_1px_rgba(255,106,0,0.3)]" : ""}
        ${isModified && !isSelected ? "bg-bo-orange/5 border-l-2 border-l-bo-orange" : ""}
        ${!isSelected && !isModified ? "hover:bg-bo-mid/40" : ""}
      `}
    >
      <td className="px-2 text-center" onClick={(e) => e.stopPropagation()}>
        <input
          type="checkbox"
          checked={isSelected}
          onChange={(e) => onCheckboxChange(index, e)}
          className="w-3.5 h-3.5 accent-bo-orange rounded-sm"
        />
      </td>
      <td className="px-3 text-bo-text-dim font-mono text-xs">{index + 1}</td>
      <td className="px-1 font-mono text-xs text-bo-cyan break-words max-w-[80px]">
        0x{entry.identifier.toString(16).toUpperCase().padStart(8, "0")}
      </td>
      <td className="px-3">
        <span className={`
          inline-block px-2 rounded-sm text-[10px] font-heading font-semibold
          ${entry.format === "FLAC" ? "bg-bo-green/20 text-bo-green" : ""}
          ${entry.format === "PCM" ? "bg-bo-blue/20 text-bo-blue" : ""}
          ${entry.format === "MP3" ? "bg-bo-amber/20 text-bo-amber" : ""}
          ${entry.format === "XMA" ? "bg-bo-red/20 text-bo-red" : ""}
        `}>
          {entry.format}
        </span>
      </td>
      <td className="px-3 font-mono text-[11px] text-bo-text truncate max-w-[250px]" title={displayName}>
        <span className="block truncate">{displayName}</span>
      </td>
      <td className="px-3 text-right font-mono text-xs whitespace-nowrap">{formatSize(entry.size)}</td>
      <td className="px-3 text-right font-mono text-xs text-bo-text-dim whitespace-nowrap">0x{entry.offset.toString(16).toUpperCase()}</td>
      <td className="px-3 text-center font-mono text-xs whitespace-nowrap">{formatDuration(entry.duration_ms || null)}</td>
      <td className="px-3 text-center text-xs text-bo-text-dim whitespace-nowrap">{formatSampleRate(entry.sample_rate || null)}</td>
      <td className="px-3 text-center text-xs whitespace-nowrap">{entry.channel_count}</td>
      <td className="px-3 text-center whitespace-nowrap">
        {entry.loop_flag ? <FiRepeat className="text-bo-orange inline-block" size={12} /> : <span className="text-bo-text-muted">—</span>}
      </td>
      <td className="px-3 font-mono text-[10px] text-bo-text-muted truncate max-w-[120px]" title={entry.checksum || ""}>
        {entry.checksum ? entry.checksum.substring(0, 16) + "…" : ""}
      </td>
    </tr>
  );
});

AudioTableRow.displayName = "AudioTableRow";
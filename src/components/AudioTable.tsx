import { useState, useCallback, useEffect, useRef } from "react";
import { useVirtualizer } from "@tanstack/react-virtual";
import type { EntryInfo } from "../types";
import { AudioTableRow } from "./AudioTableRow";
import { FiPlay, FiRotateCcw, FiDownload } from "react-icons/fi";
import { useTranslation } from "react-i18next";

interface AudioTableProps {
  entries: EntryInfo[];
  selectedIndices: Set<number>;
  modifiedIndices: Set<number>;
  onSelectionChange: (indices: Set<number>) => void;
  onExport: (index: number) => void;
  onReplaceSingle: (index: number) => void;
  onPlayAudio: (index: number) => void;
}

export function AudioTable({
  entries,
  selectedIndices,
  modifiedIndices,
  onSelectionChange,
  onExport,
  onReplaceSingle,
  onPlayAudio,
}: AudioTableProps) {
  const { t } = useTranslation(); // <-- AGREGAR ESTA LÍNEA
  const [lastClickIndex, setLastClickIndex] = useState<number | null>(null);
  const [showShortName, setShowShortName] = useState(true);
  const [dragStart, setDragStart] = useState<{ x: number; y: number } | null>(null);
  const [dragCurrent, setDragCurrent] = useState<{ x: number; y: number } | null>(null);
  const [initialSelectState, setInitialSelectState] = useState<Set<number>>(new Set());
  const dragRaf = useRef<number | null>(null);
  const [contextMenu, setContextMenu] = useState<{ x: number; y: number; index: number } | null>(null);
  const tableRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const handleClick = () => setContextMenu(null);
    document.addEventListener("click", handleClick);
    return () => document.removeEventListener("click", handleClick);
  }, []);

  const handleTableMouseDown = useCallback((e: React.MouseEvent) => {
    if (e.button !== 0 || (e.target as HTMLElement).tagName === "INPUT" || (e.target as HTMLElement).tagName === "BUTTON") return;
    setDragStart({ x: e.clientX, y: e.clientY });
    setDragCurrent({ x: e.clientX, y: e.clientY });
    if (e.ctrlKey || e.metaKey || e.shiftKey) {
      setInitialSelectState(new Set(selectedIndices));
    } else {
      setInitialSelectState(new Set());
    }
  }, [selectedIndices]);

  const handleGlobalMouseMove = useCallback((e: MouseEvent) => {
    if (!dragStart) return;
    e.preventDefault();
    setDragCurrent({ x: e.clientX, y: e.clientY });
    if (dragRaf.current) cancelAnimationFrame(dragRaf.current);
    dragRaf.current = requestAnimationFrame(() => {
      const topY = Math.min(dragStart.y, e.clientY);
      const bottomY = Math.max(dragStart.y, e.clientY);
      const tableBody = tableRef.current?.querySelector("tbody");
      if (!tableBody) return;
      const newSelection = new Set(initialSelectState);
      Array.from(tableBody.children).forEach((tr) => {
        const rect = tr.getBoundingClientRect();
        if (rect.bottom > topY && rect.top < bottomY) {
          const idx = parseInt((tr as HTMLElement).dataset.index || "-1", 10);
          if (idx !== -1) newSelection.add(idx);
        }
      });
      onSelectionChange(newSelection);
    });
  }, [dragStart, initialSelectState, onSelectionChange]);

  const handleGlobalMouseUp = useCallback(() => {
    setDragStart(null);
    setDragCurrent(null);
    if (dragRaf.current) cancelAnimationFrame(dragRaf.current);
  }, []);

  useEffect(() => {
    if (dragStart) {
      window.addEventListener("mousemove", handleGlobalMouseMove);
      window.addEventListener("mouseup", handleGlobalMouseUp);
    }
    return () => {
      window.removeEventListener("mousemove", handleGlobalMouseMove);
      window.removeEventListener("mouseup", handleGlobalMouseUp);
    };
  }, [dragStart, handleGlobalMouseMove, handleGlobalMouseUp]);

  const handleRowClick = useCallback((index: number, e: React.MouseEvent) => {
    e.preventDefault();
    const newSelection = new Set(selectedIndices);
    if (e.shiftKey && lastClickIndex !== null) {
      const start = Math.min(lastClickIndex, index);
      const end = Math.max(lastClickIndex, index);
      for (let i = start; i <= end; i++) newSelection.add(i);
    } else if (e.ctrlKey || e.metaKey) {
      if (newSelection.has(index)) newSelection.delete(index);
      else newSelection.add(index);
    } else {
      newSelection.clear();
      newSelection.add(index);
    }
    setLastClickIndex(index);
    onSelectionChange(newSelection);
  }, [selectedIndices, lastClickIndex, onSelectionChange]);

  const handleCheckbox = useCallback((index: number, e: React.ChangeEvent<HTMLInputElement>) => {
    e.stopPropagation();
    const newSelection = new Set(selectedIndices);
    if (e.target.checked) newSelection.add(index);
    else newSelection.delete(index);
    onSelectionChange(newSelection);
  }, [selectedIndices, onSelectionChange]);

  const handleSelectAll = useCallback((e: React.ChangeEvent<HTMLInputElement>) => {
    if (e.target.checked) onSelectionChange(new Set(entries.map((_, i) => i)));
    else onSelectionChange(new Set());
  }, [entries, onSelectionChange]);

  const handleContextMenu = useCallback((index: number, e: React.MouseEvent) => {
    e.preventDefault();
    // Asegurar que el índice está seleccionado
    if (!selectedIndices.has(index)) {
      const newSelection = new Set(selectedIndices);
      newSelection.add(index);
      onSelectionChange(newSelection);
    }
    setContextMenu({ x: e.clientX, y: e.clientY, index });
  }, [selectedIndices, onSelectionChange]);

  const allSelected = entries.length > 0 && selectedIndices.size === entries.length;
  const someSelected = selectedIndices.size > 0 && !allSelected;

  const rowVirtualizer = useVirtualizer({
    count: entries.length,
    getScrollElement: () => tableRef.current,
    estimateSize: () => 36,
    overscan: 20,
  });

  const virtualItems = rowVirtualizer.getVirtualItems();
  const paddingTop = virtualItems.length > 0 ? virtualItems[0].start : 0;
  const paddingBottom = virtualItems.length > 0 ? rowVirtualizer.getTotalSize() - virtualItems[virtualItems.length - 1].end : 0;

  return (
    <div
      ref={tableRef}
      className="flex-1 min-h-0 relative select-none overflow-y-auto bg-gradient-to-b from-black/20 to-black/40"
      onMouseDown={handleTableMouseDown}
    >
      {dragStart && dragCurrent && (
        <div
          className="fixed bg-bo-orange/20 border border-bo-orange/60 pointer-events-none z-[100]"
          style={{
            left: Math.min(dragStart.x, dragCurrent.x),
            top: Math.min(dragStart.y, dragCurrent.y),
            width: Math.abs(dragCurrent.x - dragStart.x),
            height: Math.abs(dragCurrent.y - dragStart.y),
          }}
        />
      )}

      <img
        className="fixed top-1/2 left-1/2 transform -translate-x-1/2 -translate-y-1/2 w-auto h-full max-h-full object-contain opacity-10 pointer-events-none z-0"
        src="./BO2-BO3.webp"
        alt=""
      />

      <table className="w-full text-sm">
        <thead className="sticky top-0 z-10 bg-bo-darker/95 backdrop-blur-sm">
          <tr className="border-b-2 border-bo-orange/50 text-bo-text-dim uppercase text-xs font-heading tracking-wider">
            <th className="w-10 px-2 py-2.5 text-center">
              <input
                type="checkbox"
                checked={allSelected}
                ref={(el) => { if (el) el.indeterminate = someSelected; }}
                onChange={handleSelectAll}
                className="w-3.5 h-3.5 accent-bo-orange rounded-sm"
              />
            </th>
            <th className="w-14 px-3 py-2.5 text-left">{t("table.col.check")}</th>
            <th className="w-4 flex-wrap px-1 py-2.5 text-center">{t("table.col.index")}</th>
            <th className="w-20 px-3 py-2.5 text-left">{t("table.col.format")}</th>
            <th className="min-w-[150px] px-3 py-2.5 text-left truncate cursor-pointer hover:text-bo-orange transition-colors" onClick={() => setShowShortName(!showShortName)}>
              <span>{t("table.col.name")}</span>
              <span className="ml-2 text-[9px] px-1.5 py-0.5 rounded border border-bo-border text-bo-text-dim uppercase">
                {showShortName ? t("table.shortName") : t("table.fullName")}
              </span>
            </th>
            <th className="w-24 px-3 py-2.5 text-right">{t("table.col.size")}</th>
            <th className="w-28 px-3 py-2.5 text-right">{t("table.col.offset")}</th>
            <th className="w-20 px-3 py-2.5 text-center">{t("table.col.duration")}</th>
            <th className="w-20 px-3 py-2.5 text-center">{t("table.col.sampleRate")}</th>
            <th className="w-16 px-3 py-2.5 text-center">{t("table.col.channels")}</th>
            <th className="w-16 px-3 py-2.5 text-center">{t("table.col.loop")}</th>
            <th className="min-w-[100px] px-3 py-2.5 text-left">{t("table.col.checksum")}</th>
          </tr>
        </thead>
        <tbody>
          {paddingTop > 0 && <tr><td style={{ height: `${paddingTop}px` }} colSpan={12} /></tr>}
          {virtualItems.map((virtualRow) => {
            const entry = entries[virtualRow.index];
            return (
              <AudioTableRow
                key={virtualRow.key}
                entry={entry}
                index={virtualRow.index}
                isSelected={selectedIndices.has(virtualRow.index)}
                isModified={modifiedIndices.has(virtualRow.index)}
                showShortName={showShortName}
                onRowClick={handleRowClick}
                onContextMenu={handleContextMenu}
                onCheckboxChange={handleCheckbox}
              />
            );
          })}
          {paddingBottom > 0 && <tr><td style={{ height: `${paddingBottom}px` }} colSpan={12} /></tr>}
        </tbody>
      </table>

      {contextMenu && (
        <div
          className="fixed z-50 bg-black/90 border border-bo-orange/70 rounded-sm shadow-2xl py-1 min-w-[180px] backdrop-blur-sm"
          style={{ left: contextMenu.x, top: contextMenu.y }}
          onClick={(e) => e.stopPropagation()}
        >
          <button
            onClick={() => {
              onPlayAudio(contextMenu.index);
              setContextMenu(null);
            }}
            className="w-full px-4 py-2 text-left text-sm hover:bg-bo-orange/20 text-bo-text transition-colors flex items-center gap-2"
          >
            <FiPlay /> {t("contextMenu.play")}
          </button>
          <button
            onClick={() => {
              onReplaceSingle(contextMenu.index);
              setContextMenu(null);
            }}
            className="w-full px-4 py-2 text-left text-sm hover:bg-bo-orange/20 text-bo-text transition-colors flex items-center gap-2"
          >
            <FiRotateCcw /> {t("contextMenu.replaceSingle")}
          </button>
          <button
            onClick={() => {
              onExport(contextMenu.index);
              setContextMenu(null);
            }}
            className="w-full px-4 py-2 text-left text-sm hover:bg-bo-orange/20 text-bo-text transition-colors flex items-center gap-2"
          >
            <FiDownload /> {t("contextMenu.export")}
          </button>
          <hr className="border-bo-orange/30 my-1" />
          <div className="px-4 py-1.5 text-xs text-bo-text-dim font-mono">
            ID: 0x{entries[contextMenu.index]?.identifier.toString(16).toUpperCase().padStart(8, "0")}
          </div>
        </div>
      )}
    </div>
  );
}
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { BankInfo } from "../types";
import { FiFolder, FiSave, FiCopy, FiSettings, FiZap, FiDownload, FiShield } from "react-icons/fi";

interface HeaderBarProps {
  bank: BankInfo | null;
  loading: boolean;
  onOpen: () => void;
  onSave: (fixHashes: boolean) => void;
  onSaveAs: (fixHashes: boolean) => void;
  onSettings: () => void;
  selectedCount: number;
  onBatchReplace: () => void;
  onBatchExport: () => void;
}

export function HeaderBar({
  bank,
  loading,
  onOpen,
  onSave,
  onSaveAs,
  onSettings,
  selectedCount,
  onBatchReplace,
  onBatchExport,
}: HeaderBarProps) {
  const { t } = useTranslation();
  const [fixHashes, setFixHashes] = useState(true);

  return (
    <header className="flex items-center justify-between px-4 py-2 bg-gradient-to-r from-bo-darker via-black to-bo-darker border-b-2 border-bo-orange/60 relative shadow-md">
      <div className="absolute inset-0 opacity-10 pointer-events-none"
        style={{
          backgroundImage: `url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 200 200'%3E%3Cpath fill='%238B0000' d='M20,60 Q30,50 40,60 T45,80 Q35,90 25,85 T20,60Z M140,30 Q155,20 165,35 T160,55 Q145,60 135,50 T140,30Z' /%3E%3C/svg%3E")`,
          backgroundRepeat: 'repeat'
        }}
      />

      <div className="flex items-center gap-3 z-10">
        <div className="flex items-center gap-2">
          <div className="w-18 h-8 rounded-sm bg-gradient-to-br from-bo-orange to-bo-orange-dark flex items-center justify-center text-black font-heading font-bold text-sm shadow-[0_0_6px_#ff6600]">
            BO2 | BO3
          </div>
          <div>
            <h1 className="text-nowrap font-sans font-bold text-lg leading-none text-bo-text tracking-wider">{t("header.title")}</h1>
            <p className="text-[10px] text-bo-text-dim font-mono uppercase">{bank ? bank.version : t("header.noFile")}</p>
          </div>
        </div>

        {bank && (
          <div className="ml-4 px-3 py-1 bg-black/60 rounded-sm border-l-2 border-bo-orange text-xs text-bo-text-dim font-mono">
            {bank.file_path?.split("\\").pop() ?? "Unknown"} — {t("header.entries", { count: bank.entry_count })}
          </div>
        )}
      </div>

      <div className="flex items-center gap-2 z-10">
        {selectedCount > 0 && (
          <>
            <button
              onClick={onBatchReplace}
              disabled={loading}
              className="px-3 py-2 bg-gradient-to-r from-bo-orange to-bo-orange-dark text-black font-heading font-bold text-xs rounded-sm flex items-center gap-2 hover:shadow-[0_0_8px_#ff6600] transition-all disabled:opacity-50"
            >
              <FiZap /> {t("header.batchReplace", { count: selectedCount })}
            </button>
            <button
              onClick={onBatchExport}
              disabled={loading}
              className="px-3 py-2 bg-gradient-to-r from-bo-cyan/80 to-bo-blue text-black font-heading font-bold text-xs rounded-sm flex items-center gap-2 hover:opacity-90 transition-all disabled:opacity-50"
            >
              <FiDownload /> {t("header.batchExport", { count: selectedCount })}
            </button>
          </>
        )}

        <button onClick={onOpen} disabled={loading} className="px-3 py-1.5 bg-bo-mid border border-bo-border text-bo-text text-sm font-heading font-semibold rounded-sm hover:border-bo-orange/50 transition-all flex items-center gap-2">
          <FiFolder /> {t("header.open")}
        </button>

        {bank && (
          <>
            <button onClick={() => onSave(fixHashes)} disabled={loading} className="px-3 py-1.5 bg-bo-mid border border-bo-border text-bo-text text-sm font-heading font-semibold rounded-sm hover:border-bo-green/50 transition-all flex items-center gap-2">
              <FiSave /> {t("header.save")}
            </button>
            <button onClick={() => onSaveAs(fixHashes)} disabled={loading} className="px-3 py-1.5 bg-bo-mid border border-bo-border text-bo-text text-sm font-heading font-semibold rounded-sm hover:border-bo-blue/50 transition-all flex items-center gap-2">
              <FiCopy /> {t("header.saveAs")}
            </button>
          </>
        )}

        {bank && (
          <label className="flex items-center gap-1.5 text-xs text-bo-text-dim cursor-pointer select-none ml-2">
            <input type="checkbox" checked={fixHashes} onChange={(e) => setFixHashes(e.target.checked)} className="w-3.5 h-3.5 accent-bo-orange rounded-sm" />
            <FiShield size={12} /> {t("header.fixMd5")}
          </label>
        )}

        <button onClick={onSettings} className="p-1.5 bg-bo-mid border border-bo-border text-bo-text-dim rounded-sm hover:text-bo-text transition-all ml-1" title={t("settings.title")}>
          <FiSettings size={16} />
        </button>
      </div>
    </header>
  );
}
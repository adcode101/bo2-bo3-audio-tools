import { useState, useEffect } from "react";
import { useTranslation } from "react-i18next";
import i18n from "../i18n";
import { IoSettingsOutline, IoCloseOutline, IoFolderOpenOutline, IoLanguage } from "react-icons/io5";
import { FiCheckCircle, FiXCircle, FiAlertCircle } from "react-icons/fi";
import { PiMusicNotes } from "react-icons/pi";
import { FaRegSave } from "react-icons/fa";

interface SettingsPanelProps {
  isOpen: boolean;
  onClose: () => void;
  onCheckFfmpeg: () => Promise<boolean>;
  onSetFfmpegPath: () => Promise<boolean>;
  isMusicPlaying: boolean;
  musicVolume: number;
  onToggleMusic: () => void;
  onMusicVolumeChange: (vol: number) => void;
}

export function SettingsPanel({
  isOpen,
  onClose,
  onCheckFfmpeg,
  onSetFfmpegPath,
  isMusicPlaying,
  musicVolume,
  onToggleMusic,
  onMusicVolumeChange,
}: SettingsPanelProps) {
  const { t } = useTranslation();
  const [ffmpegStatus, setFfmpegStatus] = useState<
    "checking" | "found" | "not-found"
  >("checking");
  const [writeMode, setWriteMode] = useState<"recalculate" | "inplace">(
    "recalculate"
  );

  useEffect(() => {
    if (isOpen) {
      setFfmpegStatus("checking");
      onCheckFfmpeg().then((found) =>
        setFfmpegStatus(found ? "found" : "not-found")
      );
    }
  }, [isOpen, onCheckFfmpeg]);

  const handleSetPath = async () => {
    const ok = await onSetFfmpegPath();
    setFfmpegStatus(ok ? "found" : "not-found");
  };

  if (!isOpen) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/80 backdrop-blur-md">
      <div className="absolute inset-0 opacity-10 pointer-events-none"
        style={{
          backgroundImage: `url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 200 200'%3E%3Cpath fill='%238B0000' d='M30,70 Q40,60 50,70 T60,90 Q50,100 40,95 T30,70Z M140,40 Q155,30 165,45 T160,65 Q145,70 135,60 T140,40Z M20,150 Q35,140 45,150 T40,170 Q25,175 15,165 T20,150Z M170,130 Q180,120 190,130 T185,150 Q175,155 165,145 T170,130Z'/%3E%3C/svg%3E")`,
          backgroundRepeat: 'repeat',
          backgroundSize: '100px'
        }} />
      <div className="absolute inset-0 opacity-30 pointer-events-none mix-blend-overlay"
        style={{
          backgroundImage: `url("data:image/svg+xml,%3Csvg viewBox='0 0 400 400' xmlns='http://www.w3.org/2000/svg'%3E%3Cfilter id='noise'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.8' numOctaves='4' /%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23noise)' opacity='0.6' /%3E%3C/svg%3E")`,
          backgroundRepeat: 'repeat',
          backgroundSize: '200px'
        }} />

      <div className="relative bg-bo-darker/90 border-2 border-bo-orange/70 rounded-lg w-[480px] shadow-[0_0_30px_rgba(255,80,0,0.3)] backdrop-blur-sm overflow-hidden">
        <div className="absolute top-0 left-0 w-8 h-8 border-t-2 border-l-2 border-bo-orange/60"></div>
        <div className="absolute top-0 right-0 w-8 h-8 border-t-2 border-r-2 border-bo-orange/60"></div>
        <div className="absolute bottom-0 left-0 w-8 h-8 border-b-2 border-l-2 border-bo-orange/60"></div>
        <div className="absolute bottom-0 right-0 w-8 h-8 border-b-2 border-r-2 border-bo-orange/60"></div>

        <div className="flex items-center justify-center px-3 py-2 border-b border-bo-orange/30 bg-black/40">
          <h2 className="font-heading font-bold text-lg text-bo-orange tracking-[0.2em] flex items-center gap-2">
            <IoSettingsOutline className="text-xl" />
            <span>{t("settings.title")}</span>
          </h2>
        </div>

        <div className="p-3 space-y-3">
          <div>
            <h3 className="font-heading font-semibold text-sm text-bo-orange/80 uppercase tracking-wider mb-1 flex items-center gap-2">
              <span className="w-2 h-2 bg-red-700 rounded-full animate-pulse"></span>
              {t("settings.ffmpegSection")}
            </h3>
            <div className="flex items-center gap-3 mb-3 bg-black/30 p-2 rounded border-l-4 border-bo-orange">
              <div
                className={`
                w-2.5 h-2.5 rounded-full
                ${ffmpegStatus === "found" ? "bg-bo-green shadow-[0_0_8px_rgba(34,197,94,0.6)]" : ""}
                ${ffmpegStatus === "not-found" ? "bg-bo-red shadow-[0_0_8px_rgba(239,68,68,0.6)]" : ""}
                ${ffmpegStatus === "checking" ? "bg-bo-amber animate-pulse" : ""}
              `}
              />
              <span className="text-sm text-bo-text flex items-center gap-1">
                {ffmpegStatus === "found" && <><FiCheckCircle className="text-bo-green" /> {t("settings.ffmpegFound")}</>}
                {ffmpegStatus === "not-found" && <><FiXCircle className="text-bo-red" /> {t("settings.ffmpegNotFound")}</>}
                {ffmpegStatus === "checking" && <><FiAlertCircle className="text-bo-amber animate-pulse" /> {t("settings.ffmpegChecking")}</>}
              </span>
            </div>
            <p className="text-xs text-bo-text-dim mb-3 font-mono">
              {t("settings.ffmpegHint")}
            </p>
            <button
              onClick={handleSetPath}
              className="px-4 py-2 bg-black/60 border border-bo-orange/50 text-sm text-bo-orange rounded-sm
                         hover:bg-bo-orange hover:text-black hover:shadow-[0_0_10px_#ff6600] transition-all duration-200 flex items-center gap-2"
            >
              <IoFolderOpenOutline />
              {t("settings.ffmpegSelectPath")}
            </button>
          </div>

          <hr className="border-bo-orange/20" />

          <div>
            <h3 className="font-heading font-semibold text-sm text-bo-orange/80 uppercase tracking-wider mb-1 flex items-center gap-2">
              <FaRegSave />
              {t("settings.writeModeSection")}
            </h3>
            <div className="space-y-2">
              <label className="flex items-start gap-3 p-3 rounded border border-bo-orange/20 bg-black/30 hover:border-bo-orange/60 cursor-pointer transition-all group">
                <input
                  type="radio"
                  name="writeMode"
                  value="recalculate"
                  checked={writeMode === "recalculate"}
                  onChange={() => setWriteMode("recalculate")}
                  className="mt-1 accent-bo-orange"
                />
                <div>
                  <div className="text-sm font-heading font-semibold text-bo-text flex items-center gap-2">
                    {t("settings.recalculate")}
                    <span className="text-[10px] bg-bo-green/30 text-bo-green px-1.5 py-0.5 rounded border border-bo-green/50">
                      {t("settings.recalculateTag")}
                    </span>
                  </div>
                  <p className="text-xs text-bo-text-dim mt-1">
                    {t("settings.recalculateDesc")}
                  </p>
                </div>
              </label>

              <label className="flex items-start gap-3 p-3 rounded border border-bo-orange/20 bg-black/30 hover:border-bo-orange/60 cursor-pointer transition-all group">
                <input
                  type="radio"
                  name="writeMode"
                  value="inplace"
                  checked={writeMode === "inplace"}
                  onChange={() => setWriteMode("inplace")}
                  className="mt-1 accent-bo-orange"
                />
                <div>
                  <div className="text-sm font-heading font-semibold text-bo-text flex items-center gap-2">
                    {t("settings.inplace")}
                    <span className="text-[10px] bg-bo-amber/30 text-bo-amber px-1.5 py-0.5 rounded border border-bo-amber/50">
                      {t("settings.inplaceTag")}
                    </span>
                  </div>
                  <p className="text-xs text-bo-text-dim mt-1">
                    {t("settings.inplaceDesc")}
                  </p>
                </div>
              </label>
            </div>
          </div>

          <hr className="border-bo-orange/20" />

          <div>
            <h3 className="font-heading font-semibold text-sm text-bo-orange/80 uppercase tracking-wider mb-3 flex items-center gap-2">
              <PiMusicNotes /> {t("settings.musicSection")}
            </h3>
            <div className="space-y-3">
              <div className="flex items-center justify-between">
                <span className="text-sm text-bo-text">{t("settings.musicPlay")}</span>
                <button
                  onClick={onToggleMusic}
                  className="px-3 py-1 bg-bo-mid border border-bo-orange/50 rounded text-xs hover:bg-bo-orange/20 transition-colors"
                >
                  {isMusicPlaying ? t("settings.musicPause") : t("settings.musicResume")}
                </button>
              </div>
              <div className="flex items-center gap-3">
                <span className="text-sm text-bo-text">{t("settings.musicVolume")}</span>
                <input
                  type="range"
                  min="0"
                  max="1"
                  step="0.01"
                  value={musicVolume}
                  onChange={(e) => onMusicVolumeChange(parseFloat(e.target.value))}
                  className="flex-1 h-1.5 bg-bo-mid rounded-lg appearance-none cursor-pointer accent-bo-orange"
                />
                <span className="text-xs text-bo-text-dim w-12">{Math.round(musicVolume * 100)}%</span>
              </div>
            </div>
          </div>

          <hr className="border-bo-orange/20" />

          <div>
            <h3 className="font-heading font-semibold text-sm text-bo-orange/80 uppercase tracking-wider mb-3 flex items-center gap-2">
              <IoLanguage /> {t("settings.language")}
            </h3>
            <div className="flex gap-2">
              {(["es", "en"] as const).map((lang) => (
                <button
                  key={lang}
                  onClick={() => {
                    i18n.changeLanguage(lang);
                    localStorage.setItem("bo2-lang", lang);
                  }}
                  className={`px-2 py-1 rounded-sm border text-sm font-heading font-semibold transition-all duration-200
                    ${i18n.language === lang
                      ? "bg-bo-orange text-black border-bo-orange shadow-[0_0_8px_#ff6600]"
                      : "bg-black/40 text-bo-text-dim border-bo-orange/30 hover:border-bo-orange/60"
                    }`}
                >
                  {lang === "es" ? "🇪🇸 Español" : "🇺🇸 English"}
                </button>
              ))}
            </div>
          </div>
        </div>

        <div className="px-5 py-3 border-t border-bo-orange/30 bg-black/40 flex justify-end">
          <button
            onClick={onClose}
            className="px-2.5 py-1 bg-gradient-to-r from-bo-orange to-bo-orange-dark text-black font-heading font-bold text-sm rounded-sm
                       hover:from-bo-orange-glow hover:to-bo-orange hover:shadow-[0_0_12px_#ff6600] transition-all duration-200"
          >
            {t("settings.close")}
          </button>
        </div>
      </div>
    </div>
  );
}
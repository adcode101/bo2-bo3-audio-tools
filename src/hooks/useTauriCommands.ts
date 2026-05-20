/**
 * Hook de Tauri — Bridge entre React y los comandos Rust.
 * Encapsula todas las llamadas a invoke() con tipado fuerte.
 */
import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import { useState, useCallback } from "react";
import toast from "react-hot-toast";
import { useTranslation } from "react-i18next";
import type { BankInfo, BatchResultDto } from "../types";

export function useTauriCommands() {
  const { t } = useTranslation();
  const [bank, setBank] = useState<BankInfo | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const clearError = useCallback(() => setError(null), []);

  /** Abre un diálogo nativo y carga un archivo SABS/SABL */
  const openBank = useCallback(async () => {
    try {
      const selected = await open({
        title: t("dialogs.openBank"),
        filters: [
          { name: "BO2/BO3 Audio", extensions: ["sabs", "sabl"] },
          { name: t("dialogs.filterAll"), extensions: ["*"] },
        ],
      });
      if (!selected) return;

      setLoading(true);
      setError(null);
      const result = await invoke<BankInfo>("open_bank", { path: selected });
      setBank(result);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  }, [t]);

  /** Guarda el banco al mismo archivo */
  const saveBank = useCallback(
    async (fixHashes: boolean) => {
      try {
        setLoading(true);
        setError(null);
        await invoke("save_bank", { fixHashes });
        const result = await invoke<BankInfo | null>("get_bank_info");
        if (result) setBank(result);
        toast.success(t("toast.saved"));
      } catch (err) {
        const errMsg = String(err);
        setError(errMsg);
        toast.error(t("toast.saveError", { error: errMsg }));
      } finally {
        setLoading(false);
      }
    },
    [t]
  );

  /** Guardar como — diálogo de guardar */
  const saveBankAs = useCallback(
    async (fixHashes: boolean) => {
      try {
        const selected = await save({
          title: t("dialogs.saveBank"),
          filters: [
            { name: "BO2/BO3 Audio", extensions: ["sabs", "sabl"] },
          ],
        });
        if (!selected) return;

        setLoading(true);
        setError(null);
        await invoke("save_bank_as", { path: selected, fixHashes });
        toast.success(t("toast.saved"));
      } catch (err) {
        const errMsg = String(err);
        setError(errMsg);
        toast.error(t("toast.saveError", { error: errMsg }));
      } finally {
        setLoading(false);
      }
    },
    [t]
  );

  /** Exporta el audio de una entry a un archivo */
  const exportEntry = useCallback(
    async (entryIndex: number, suggestedName: string) => {
      try {
        const ext = suggestedName.split('.').pop()?.toLowerCase() ?? 'bin';
        const selected = await save({
          title: t("dialogs.exportEntry"),
          defaultPath: suggestedName,
          filters: [
            { name: t("dialogs.filterAudio"), extensions: [ext] },
            { name: t("dialogs.filterAll"), extensions: ["*"] },
          ],
        });
        if (!selected) return;

        setLoading(true);
        await invoke("export_entry", {
          entryIndex,
          outputPath: selected,
        });
        toast.success(t("toast.exportedSingle", { name: suggestedName }));
      } catch (err) {
        const errMsg = String(err);
        setError(errMsg);
        toast.error(t("toast.exportError", { error: errMsg }));
      } finally {
        setLoading(false);
      }
    },
    [t]
  );

  /** Exporta múltiples entries a un directorio */
  const exportBatch = useCallback(
    async (entryIndices: number[]) => {
      try {
        const dir = await open({
          title: t("dialogs.exportBatch"),
          directory: true,
        });
        if (!dir) return;

        setLoading(true);
        setError(null);
        const count = await invoke<number>("export_batch", {
          entryIndices,
          outputDir: dir,
        });
        toast.success(t("toast.exportedBatch", { count }));
        return count;
      } catch (err) {
        const errMsg = String(err);
        setError(errMsg);
        toast.error(t("toast.exportError", { error: errMsg }));
        return 0;
      } finally {
        setLoading(false);
      }
    },
    [t]
  );

  /** Reemplaza el audio de una entry individual */
  const replaceSingle = useCallback(
    async (entryIndex: number) => {
      try {
        const selected = await open({
          title: t("dialogs.replaceSingle"),
          filters: [
            {
              name: t("dialogs.filterAudio"),
              extensions: ["mp3", "wav", "flac", "ogg", "m4a", "wma"],
            },
            { name: t("dialogs.filterAll"), extensions: ["*"] },
          ],
        });
        if (!selected) return null;

        setLoading(true);
        setError(null);
        const result = await invoke<BatchResultDto["results"][0]>(
          "replace_single",
          { entryIndex, inputPath: selected }
        );
        const bankResult = await invoke<BankInfo | null>("get_bank_info");
        if (bankResult) setBank(bankResult);

        const filename = selected.split(/[\/\\]/).pop() || selected;
        toast.success(t("toast.replacedSingle", { index: entryIndex + 1 }));
        return { result, filename };
      } catch (err) {
        const errMsg = String(err);
        setError(errMsg);
        toast.error(t("toast.replaceError", { error: errMsg }));
        return null;
      } finally {
        setLoading(false);
      }
    },
    [t]
  );

  /** Reemplaza múltiples entries en lote (BATCH) */
  const replaceBatch = useCallback(
    async (entryIndices: number[], inPlace: boolean = false) => {
      try {
        const selected = await open({
          title: t("dialogs.replaceBatch", { count: entryIndices.length }),
          multiple: true,
          filters: [
            {
              name: t("dialogs.filterAudio"),
              extensions: ["mp3", "wav", "flac", "ogg", "m4a"],
            },
            { name: t("dialogs.filterAll"), extensions: ["*"] },
          ],
        });
        if (!selected) return null;

        const paths = Array.isArray(selected) ? selected : [selected];

        if (paths.length !== entryIndices.length) {
          const msg = t("toast.batchCountMismatch", { files: paths.length, entries: entryIndices.length });
          setError(msg);
          toast.error(msg);
          return null;
        }

        setLoading(true);
        setError(null);
        const result = await invoke<BatchResultDto>("replace_batch", {
          entryIndices,
          inputPaths: paths,
          inPlace,
        });

        const bankResult = await invoke<BankInfo | null>("get_bank_info");
        if (bankResult) setBank(bankResult);

        const filenames = paths.map(p => p.split(/[\/\\]/).pop() || p);

        const warningsStr = result.warnings_count > 0
          ? ` ${t("header.batchReplace", { count: result.warnings_count })}`
          : "";

        toast.success(t("toast.batchSuccess", { count: result.total_processed, warnings: warningsStr }));
        return { result, filenames };
      } catch (err) {
        const errMsg = String(err);
        setError(errMsg);
        toast.error(t("toast.batchError", { error: errMsg }));
        return null;
      } finally {
        setLoading(false);
      }
    },
    [t]
  );

  /** Verifica si FFmpeg está disponible */
  const checkFfmpeg = useCallback(async (): Promise<boolean> => {
    try {
      return await invoke<boolean>("check_ffmpeg");
    } catch {
      return false;
    }
  }, []);

  /** Configura una ruta personalizada de FFmpeg */
  const setFfmpegPath = useCallback(async () => {
    try {
      const selected = await open({
        title: t("dialogs.ffmpegPath"),
        filters: [
          { name: t("dialogs.filterExecutable"), extensions: ["exe"] },
          { name: t("dialogs.filterAll"), extensions: ["*"] },
        ],
      });
      if (!selected) return false;

      const result = await invoke<boolean>("set_ffmpeg_path", {
        path: selected,
      });
      return result;
    } catch (err) {
      setError(String(err));
      return false;
    }
  }, [t]);

  return {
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
  };
}
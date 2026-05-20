/** Tipos TypeScript que reflejan los DTOs de Rust (commands.rs) */

export interface EntryInfo {
  index: number;
  identifier: number;
  name: string;
  size: number;
  offset: number;
  format: string;
  sample_rate: number | null;
  channel_count: number;
  loop_flag: boolean;
  duration_ms: number | null;
  checksum: string;
}

export interface BankInfo {
  magic: string;
  version: string;
  entry_count: number;
  file_path: string | null;
  entries: EntryInfo[];
  asset_references: string[];
}

export interface BatchEntryResultDto {
  entry_index: number;
  identifier: number;
  original_size: number;
  new_size: number;
  duration_mismatch: boolean;
  warning: string | null;
}

export interface BatchResultDto {
  total_processed: number;
  warnings_count: number;
  results: BatchEntryResultDto[];
}

export type WriteMode = "recalculate" | "inplace";

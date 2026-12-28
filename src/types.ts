// Espejo de src-tauri/src/models.rs, disks.rs y registry.rs
export type Category =
  | "system" | "gpu" | "browser" | "apps" | "dev" | "orphan" | "leftover" | "recycle_bin";

export interface ScanItem {
  id: number;
  category: Category;
  label: string;
  path: string;
  size: number;
  files: number;
  defaultSelected: boolean;
  warning: string | null;
}

export interface ScanReport {
  scanId: number;
  items: ScanItem[];
  totalSize: number;
  totalFiles: number;
  skipped: number;
  elapsedMs: number;
  cancelled: boolean;
}

export interface CleanReport {
  dryRun: boolean;
  freed: number;
  deleted: number;
  skipped: number;
  errors: string[];
}

export interface DiskInfo {
  mount: string;
  label: string;
  fileSystem: string;
  removable: boolean;
  total: number;
  free: number;
  used: number;
}

export interface InstalledApp {
  name: string;
  publisher: string;
  installLocation: string;
}

export interface Progress {
  stage: string;
  done: number;
  total: number;
}

import { invoke } from "@tauri-apps/api/core";
import type { CleanReport, DiskInfo, InstalledApp, ScanReport } from "./types";

export const api = {
  listDisks: () => invoke<DiskInfo[]>("list_disks"),
  listInstalledApps: () => invoke<InstalledApp[]>("list_installed_apps"),
  scan: () => invoke<ScanReport>("scan"),
  cancelScan: () => invoke<void>("cancel_scan"),
  previewItem: (scanId: number, itemId: number) =>
    invoke<string[]>("preview_item", { scanId, itemId }),
  clean: (scanId: number, itemIds: number[], dryRun: boolean) =>
    invoke<CleanReport>("clean", {
      // `confirmed` solo es true cuando el usuario aceptó el diálogo de borrado real.
      request: { scanId, itemIds, dryRun, confirmed: !dryRun },
    }),
};

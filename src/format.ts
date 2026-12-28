import type { Category } from "./types";

export function bytes(n: number): string {
  const units = ["B", "KB", "MB", "GB", "TB"];
  let i = 0;
  while (n >= 1024 && i < units.length - 1) {
    n /= 1024;
    i++;
  }
  return `${n.toFixed(i < 2 ? 0 : 1)} ${units[i]}`;
}

export const num = (n: number) => n.toLocaleString("es-PE");

export const CATEGORIES: Record<Category, { name: string; color: string }> = {
  system: { name: "Sistema y temporales", color: "#FF4655" },
  gpu: { name: "Shaders y GPU", color: "#00E5FF" },
  browser: { name: "Navegadores", color: "#7C8CFF" },
  apps: { name: "Apps y launchers", color: "#FFB547" },
  dev: { name: "Desarrollo", color: "#4ADE80" },
  orphan: { name: "Archivos huérfanos", color: "#C084FC" },
  leftover: { name: "Residuos de apps", color: "#F472B6" },
  recycle_bin: { name: "Papelera", color: "#94A3B8" },
};

export const ORDER = Object.keys(CATEGORIES) as Category[];

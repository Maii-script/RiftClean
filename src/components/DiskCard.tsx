import { HardDrive, Usb } from "lucide-react";
import { bytes } from "../format";
import type { DiskInfo } from "../types";

export function DiskCard({ disk }: { disk: DiskInfo }) {
  const pct = disk.total ? (disk.used / disk.total) * 100 : 0;
  const Icon = disk.removable ? Usb : HardDrive;
  return (
    <article className="panel cut rise p-4">
      <div className="mb-3 flex items-center gap-2">
        <Icon size={18} className="text-muted" />
        <span className="heading text-xl">{disk.mount}</span>
        <span className="truncate text-xs text-muted">{disk.label || "Disco local"} · {disk.fileSystem}</span>
        <span className={`heading ml-auto text-lg ${pct > 90 ? "text-riot" : "text-cyan"}`}>
          {pct.toFixed(0)}%
        </span>
      </div>
      <div className="h-1.5 bg-line">
        <div
          className={`h-full transition-all duration-700 ${pct > 90 ? "bg-riot" : "bg-cyan"}`}
          style={{ width: `${pct}%` }}
        />
      </div>
      <div className="mt-2 flex justify-between text-xs text-muted">
        <span>{bytes(disk.used)} usados</span>
        <span>{bytes(disk.free)} libres de {bytes(disk.total)}</span>
      </div>
    </article>
  );
}

import { bytes, CATEGORIES, ORDER } from "../format";
import type { ScanItem } from "../types";

const R = 88;
const LEN = 2 * Math.PI * R;

export function Ring({ items, scanning, progress }: {
  items: ScanItem[] | null;
  scanning: boolean;
  progress: number;
}) {
  const total = items?.reduce((s, i) => s + i.size, 0) ?? 0;
  let offset = 0;

  return (
    <div className="relative h-56 w-56 shrink-0">
      <svg viewBox="0 0 200 200" className="h-full w-full -rotate-90" aria-hidden>
        <circle cx="100" cy="100" r={R} fill="none" stroke="#2A2D35" strokeWidth="12" />
        {!scanning && total > 0 &&
          ORDER.map((cat) => {
            const size = items!.filter((i) => i.category === cat).reduce((s, i) => s + i.size, 0);
            const length = (size / total) * LEN;
            const start = offset;
            offset += length;
            return (
              <circle
                key={cat} cx="100" cy="100" r={R} fill="none" strokeWidth="12"
                stroke={CATEGORIES[cat].color}
                strokeDasharray={`${length} ${LEN}`}
                strokeDashoffset={-start}
                className="transition-all duration-700"
              />
            );
          })}
        {scanning && (
          <circle
            cx="100" cy="100" r={R} fill="none" stroke="#00E5FF" strokeWidth="12"
            strokeDasharray={`${Math.max(progress, 0.06) * LEN} ${LEN}`}
            className="transition-all duration-500"
          />
        )}
      </svg>
      <div className="absolute inset-0 flex flex-col items-center justify-center">
        <span className="heading text-4xl tabular-nums">
          {scanning ? `${Math.round(progress * 100)}%` : items ? bytes(total) : "—"}
        </span>
        <span className="heading text-xs text-muted">
          {scanning ? "Analizando" : items ? "Basura detectada" : "Sin analizar"}
        </span>
      </div>
    </div>
  );
}

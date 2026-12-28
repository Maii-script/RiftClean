import { ChevronDown, Eye, TriangleAlert } from "lucide-react";
import { useState } from "react";
import { api } from "../api";
import { bytes, CATEGORIES, num, ORDER } from "../format";
import type { Category, ScanReport } from "../types";

export function Results({ report, selected, onSelect, only, locked }: {
  report: ScanReport;
  selected: Set<number>;
  onSelect: (ids: number[], value: boolean) => void;
  only?: Category[];
  locked: boolean;
}) {
  const [open, setOpen] = useState<Category | null>(null);
  const [preview, setPreview] = useState<{ id: number; paths: string[] } | null>(null);

  const groups = ORDER.filter((c) => !only || only.includes(c))
    .map((cat) => ({ cat, items: report.items.filter((i) => i.category === cat) }))
    .filter((g) => g.items.length > 0);

  if (groups.length === 0) {
    return <p className="panel p-6 text-sm text-muted">No se encontró nada en estas categorías.</p>;
  }

  const togglePreview = async (id: number) => {
    if (preview?.id === id) return setPreview(null);
    const paths = await api.previewItem(report.scanId, id).catch(() => []);
    setPreview({ id, paths });
  };

  return (
    <div className="space-y-2">
      {groups.map(({ cat, items }) => {
        const meta = CATEGORIES[cat];
        const marked = items.filter((i) => selected.has(i.id)).length;
        const size = items.reduce((s, i) => s + i.size, 0);
        return (
          <section key={cat} className="panel rise border-l-2" style={{ borderLeftColor: meta.color }}>
            <div className="flex items-center gap-3 px-4">
              <input
                type="checkbox"
                aria-label={`Seleccionar ${meta.name}`}
                className="h-4 w-4 accent-riot"
                disabled={locked}
                checked={marked === items.length}
                ref={(el) => { if (el) el.indeterminate = marked > 0 && marked < items.length; }}
                onChange={(e) => onSelect(items.map((i) => i.id), e.target.checked)}
              />
              <button
                className="flex flex-1 items-center gap-3 py-3 text-left"
                aria-expanded={open === cat}
                onClick={() => setOpen(open === cat ? null : cat)}
              >
                <span className="heading text-lg">{meta.name}</span>
                <span className="text-xs text-muted">{marked}/{items.length} marcados</span>
                <span className="heading ml-auto text-lg tabular-nums">{bytes(size)}</span>
                <ChevronDown size={18} className={`transition-transform ${open === cat ? "rotate-180" : ""}`} />
              </button>
            </div>

            {open === cat && (
              <ul className="border-t border-line">
                {items.map((item) => (
                  <li key={item.id} className="rise border-b border-line/50 px-4 py-2 last:border-0">
                    <div className="flex items-start gap-3">
                      <input
                        type="checkbox"
                        id={`item-${item.id}`}
                        className="mt-1 h-4 w-4 accent-riot"
                        disabled={locked}
                        checked={selected.has(item.id)}
                        onChange={(e) => onSelect([item.id], e.target.checked)}
                      />
                      <label htmlFor={`item-${item.id}`} className="min-w-0 flex-1">
                        <span className="block text-sm font-semibold">{item.label}</span>
                        <span className="block truncate text-xs text-muted" title={item.path}>{item.path}</span>
                        {item.warning && (
                          <span className="mt-1 flex items-center gap-1 text-xs text-amber-400">
                            <TriangleAlert size={12} /> {item.warning}
                          </span>
                        )}
                      </label>
                      <div className="text-right">
                        <span className="heading block tabular-nums">{bytes(item.size)}</span>
                        <span className="text-xs text-muted">{num(item.files)} archivos</span>
                      </div>
                      {item.category !== "recycle_bin" && (
                        <button
                          title="Ver archivos"
                          aria-label={`Ver archivos de ${item.label}`}
                          className="p-1 text-muted hover:text-cyan"
                          onClick={() => togglePreview(item.id)}
                        >
                          <Eye size={16} />
                        </button>
                      )}
                    </div>
                    {preview?.id === item.id && (
                      <div className="mt-2 max-h-40 select-text overflow-y-auto bg-bg p-2 font-mono text-[11px] text-muted">
                        {preview.paths.map((p) => <div key={p} className="break-all">{p}</div>)}
                        {item.files > preview.paths.length && preview.paths.length > 0 && (
                          <div className="text-cyan">
                            Se muestran {num(preview.paths.length)} de {num(item.files)}.
                          </div>
                        )}
                      </div>
                    )}
                  </li>
                ))}
              </ul>
            )}
          </section>
        );
      })}
    </div>
  );
}

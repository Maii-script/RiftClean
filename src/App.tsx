import { listen } from "@tauri-apps/api/event";
import { Ban, Crosshair, Trash2, X } from "lucide-react";
import { useCallback, useEffect, useMemo, useState } from "react";
import { api } from "./api";
import { DiskCard } from "./components/DiskCard";
import { Modal } from "./components/Modal";
import { Results } from "./components/Results";
import { Ring } from "./components/Ring";
import { Sidebar, type View } from "./components/Sidebar";
import { TitleBar } from "./components/TitleBar";
import { bytes, CATEGORIES, num, ORDER } from "./format";
import type { CleanReport, DiskInfo, InstalledApp, Progress, ScanReport } from "./types";

const secondary = "heading border border-line px-4 py-2 text-sm text-muted hover:text-white";

export default function App() {
  const [view, setView] = useState<View>("home");
  const [dryRun, setDryRun] = useState(true); // siempre arranca en simulación
  const [disks, setDisks] = useState<DiskInfo[]>([]);
  const [report, setReport] = useState<ScanReport | null>(null);
  const [selected, setSelected] = useState<Set<number>>(new Set());
  const [busy, setBusy] = useState<"scan" | "clean" | null>(null);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [confirming, setConfirming] = useState(false);
  const [done, setDone] = useState<CleanReport | null>(null);
  const [error, setError] = useState<string | null>(null);

  const refreshDisks = useCallback(() => {
    api.listDisks().then(setDisks).catch((e) => setError(String(e)));
  }, []);

  useEffect(() => {
    refreshDisks();
    const subs = ["scan-progress", "clean-progress"].map((name) =>
      listen<Progress>(name, (e) => setProgress(e.payload)),
    );
    return () => subs.forEach((s) => s.then((off) => off()));
  }, [refreshDisks]);

  const chosen = useMemo(
    () => report?.items.filter((i) => selected.has(i.id)) ?? [],
    [report, selected],
  );
  const chosenSize = chosen.reduce((s, i) => s + i.size, 0);

  const onSelect = (ids: number[], value: boolean) =>
    setSelected((prev) => {
      const next = new Set(prev);
      ids.forEach((id) => (value ? next.add(id) : next.delete(id)));
      return next;
    });

  const scan = async () => {
    setBusy("scan");
    setError(null);
    setProgress(null);
    setReport(null);
    try {
      const result = await api.scan();
      setReport(result);
      setSelected(new Set(result.items.filter((i) => i.defaultSelected).map((i) => i.id)));
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(null);
    }
  };

  const clean = async () => {
    if (!report) return;
    setConfirming(false);
    setBusy("clean");
    setError(null);
    setProgress(null);
    try {
      const result = await api.clean(report.scanId, chosen.map((i) => i.id), dryRun);
      setDone(result);
      if (!result.dryRun) {
        // El backend invalida el análisis tras un borrado real.
        setReport(null);
        setSelected(new Set());
        refreshDisks();
      }
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(null);
    }
  };

  const scanning = busy === "scan";
  const fraction = progress?.total ? progress.done / progress.total : 0;
  const results = (only?: Parameters<typeof Results>[0]["only"]) =>
    report && (
      <Results report={report} selected={selected} onSelect={onSelect} only={only} locked={busy !== null} />
    );

  // Botón principal: analizar primero; después, limpiar lo marcado.
  const mainButton = (
    <div className="flex flex-col items-center gap-2">
      <button
        disabled={busy !== null || (report !== null && chosen.length === 0)}
        onClick={() => (!report ? scan() : dryRun ? clean() : setConfirming(true))}
        className="heading cut flex min-w-72 items-center justify-center gap-3 bg-riot px-10 py-5 text-2xl transition hover:brightness-110 active:scale-[0.98] disabled:bg-line disabled:text-muted"
      >
        {report ? <Trash2 size={24} /> : <Crosshair size={24} />}
        {busy === "scan" ? "Analizando…" : busy === "clean" ? "Procesando…"
          : !report ? "Analizar ahora" : dryRun ? "Simular limpieza" : "Limpiar todo"}
      </button>
      {report && !busy && (
        <>
          <span className="text-xs text-muted">
            {num(chosen.length)} elementos marcados · {bytes(chosenSize)}
          </span>
          <button className="text-xs text-cyan underline" onClick={scan}>Volver a analizar</button>
        </>
      )}
      {scanning && (
        <button className={`${secondary} flex items-center gap-2`} onClick={() => api.cancelScan()}>
          <Ban size={14} /> Cancelar
        </button>
      )}
    </div>
  );

  const hero = (
    <section className="panel cut relative flex flex-wrap items-center justify-around gap-6 overflow-hidden p-6">
      <Ring items={report?.items ?? null} scanning={scanning} progress={fraction} />
      <div className="flex flex-col items-center gap-4">
        {mainButton}
        <p className="h-4 text-xs text-muted" aria-live="polite">
          {busy ? progress?.stage ?? "Preparando…" : dryRun ? "Modo simulación: no se borra nada." : "Modo real: el borrado es definitivo."}
        </p>
      </div>
      {busy && (
        <div className="absolute inset-x-0 bottom-0 h-0.5 overflow-hidden">
          <div className="sweep h-full w-1/4 bg-cyan" />
        </div>
      )}
    </section>
  );

  const diskGrid = (
    <div className="grid grid-cols-[repeat(auto-fill,minmax(260px,1fr))] gap-3">
      {disks.map((d) => <DiskCard key={d.mount} disk={d} />)}
    </div>
  );

  const title = (text: string) => <h2 className="heading text-xl">{text}</h2>;

  return (
    <div className="flex h-full flex-col">
      <TitleBar dryRun={dryRun} onDryRun={setDryRun} locked={busy !== null} />
      <div className="flex min-h-0 flex-1">
        <Sidebar view={view} onView={setView} />
        <main className="flex-1 space-y-4 overflow-y-auto bg-[radial-gradient(ellipse_at_top_right,#ff465514,transparent_55%)] p-6">
          {error && (
            <div role="alert" className="flex items-center gap-3 border border-riot bg-riot/10 p-3 text-sm">
              <span className="flex-1">{error}</span>
              <button aria-label="Cerrar aviso" onClick={() => setError(null)}><X size={16} /></button>
            </div>
          )}
          {report?.cancelled && <p className="text-sm text-amber-400">Análisis cancelado: los resultados son parciales.</p>}

          {view === "home" && (<>{hero}{title("Discos")}{diskGrid}{report && title("Resultados")}{results()}</>)}

          {view === "scanner" && (
            <>
              {title("Escáner profundo")}
              {hero}
              {report && (
                <dl className="grid grid-cols-3 gap-3">
                  {[
                    ["Archivos encontrados", num(report.totalFiles)],
                    ["Omitidos (sin acceso)", num(report.skipped)],
                    ["Duración", `${(report.elapsedMs / 1000).toFixed(1)} s`],
                  ].map(([k, v]) => (
                    <div key={k} className="panel p-3">
                      <dt className="text-xs text-muted">{k}</dt>
                      <dd className="heading text-2xl">{v}</dd>
                    </div>
                  ))}
                </dl>
              )}
              {report && (
                <div className="flex flex-wrap gap-4 text-xs text-muted">
                  {ORDER.map((c) => (
                    <span key={c} className="flex items-center gap-1.5">
                      <i className="h-2 w-2" style={{ background: CATEGORIES[c].color }} />
                      {CATEGORIES[c].name}
                    </span>
                  ))}
                </div>
              )}
              {results()}
            </>
          )}

          {view === "disks" && (
            <>
              {title("Discos y particiones")}
              {diskGrid}
              {title("Residuos y archivos huérfanos")}
              {report ? results(["leftover", "orphan", "recycle_bin"]) : (
                <p className="panel p-6 text-sm text-muted">Analiza desde Inicio para ver los residuos.</p>
              )}
              {report && mainButton}
            </>
          )}

          {view === "settings" && <SettingsView />}
        </main>
      </div>

      {confirming && (
        <Modal
          title="¿Borrar definitivamente?"
          onClose={() => setConfirming(false)}
          actions={
            <>
              <button autoFocus className={secondary} onClick={() => setConfirming(false)}>Cancelar</button>
              <button className="heading bg-riot px-4 py-2 text-sm" onClick={clean}>Sí, borrar</button>
            </>
          }
        >
          <p>Se borrarán {num(chosen.length)} elementos ({bytes(chosenSize)}). No pasan por la Papelera y no se pueden recuperar.</p>
          {chosen.some((i) => i.category === "leftover") && <p className="text-amber-400">Incluye carpetas marcadas como posible residuo.</p>}
          {chosen.some((i) => i.category === "recycle_bin") && <p className="text-amber-400">Incluye vaciar la Papelera de reciclaje.</p>}
          <p>Conviene cerrar antes navegadores, Discord y launchers.</p>
        </Modal>
      )}

      {done && (
        <Modal
          title={done.dryRun ? "Simulación completada" : "Limpieza completada"}
          onClose={() => setDone(null)}
          actions={<button autoFocus className="heading bg-cyan px-4 py-2 text-sm text-bg" onClick={() => setDone(null)}>Entendido</button>}
        >
          <p className="heading text-4xl text-white">{bytes(done.freed)}</p>
          <p>{done.dryRun ? "se liberarían" : "liberados"} en {num(done.deleted)} archivos.</p>
          <p>{num(done.skipped)} omitidos (en uso, sin permiso o modificados).</p>
          {done.errors.map((e) => <p key={e} className="text-riot">{e}</p>)}
        </Modal>
      )}
    </div>
  );
}

function SettingsView() {
  const [apps, setApps] = useState<InstalledApp[] | null>(null);
  const [filter, setFilter] = useState("");

  useEffect(() => {
    api.listInstalledApps().then(setApps).catch(() => setApps([]));
  }, []);

  const shown = apps?.filter((a) => a.name.toLowerCase().includes(filter.toLowerCase())) ?? [];

  return (
    <>
      <h2 className="heading text-xl">Configuración</h2>
      <section className="panel p-4 text-sm text-muted">
        <h3 className="heading mb-2 text-white">Protecciones siempre activas</h3>
        <ul className="list-disc space-y-1 pl-5">
          <li>La app arranca siempre en modo simulación.</li>
          <li>No se tocan Documentos, Imágenes, Escritorio, Descargas, Música ni Vídeos.</li>
          <li>No se borran contraseñas, cookies, marcadores ni historial.</li>
          <li>No se siguen enlaces simbólicos ni junctions.</li>
        </ul>
        <p className="mt-3">Para limpiar las carpetas de Windows, abre la app como administrador.</p>
      </section>
      <section className="panel p-4">
        <div className="mb-3 flex items-center gap-3">
          <h3 className="heading">Apps detectadas {apps && `(${apps.length})`}</h3>
          <input
            value={filter}
            onChange={(e) => setFilter(e.target.value)}
            placeholder="Buscar"
            aria-label="Buscar app"
            className="ml-auto select-text border border-line bg-bg px-3 py-1 text-sm"
          />
        </div>
        <ul className="max-h-72 overflow-y-auto text-sm">
          {!apps && <li className="text-muted">Leyendo el registro…</li>}
          {shown.map((a) => (
            <li key={a.name + a.installLocation} className="flex justify-between gap-4 border-b border-line/50 py-1.5">
              <span>{a.name}</span>
              <span className="truncate text-muted">{a.publisher}</span>
            </li>
          ))}
        </ul>
      </section>
    </>
  );
}

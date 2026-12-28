import { HardDrive, LayoutDashboard, Radar, Settings } from "lucide-react";

export type View = "home" | "scanner" | "disks" | "settings";

const ITEMS = [
  { id: "home", label: "Inicio", Icon: LayoutDashboard },
  { id: "scanner", label: "Escáner profundo", Icon: Radar },
  { id: "disks", label: "Discos y residuos", Icon: HardDrive },
  { id: "settings", label: "Configuración", Icon: Settings },
] as const;

export function Sidebar({ view, onView }: { view: View; onView: (v: View) => void }) {
  return (
    <nav className="flex w-16 shrink-0 flex-col items-center gap-1 border-r border-line bg-panel pt-3">
      {ITEMS.map(({ id, label, Icon }) => (
        <button
          key={id}
          title={label}
          aria-label={label}
          aria-current={view === id ? "page" : undefined}
          onClick={() => onView(id)}
          className={`relative grid h-12 w-full place-items-center transition-colors ${
            view === id ? "text-white" : "text-muted hover:text-white"
          } ${id === "settings" ? "mt-auto mb-3" : ""}`}
        >
          {view === id && <span className="absolute left-0 h-7 w-[3px] bg-riot" />}
          <Icon size={21} />
        </button>
      ))}
    </nav>
  );
}

import { getCurrentWindow } from "@tauri-apps/api/window";
import { FlaskConical, Flame, Minus, Square, X } from "lucide-react";

export function TitleBar({ dryRun, onDryRun, locked }: {
  dryRun: boolean;
  onDryRun: (v: boolean) => void;
  locked: boolean;
}) {
  const win = () => getCurrentWindow();
  const mode = (value: boolean, label: string, Icon: typeof Flame, active: string) => (
    <button
      disabled={locked}
      aria-pressed={dryRun === value}
      onClick={() => onDryRun(value)}
      className={`heading flex items-center gap-1.5 px-3 py-1 text-sm transition-colors ${
        dryRun === value ? active : "text-muted hover:text-white"
      }`}
    >
      <Icon size={14} /> {label}
    </button>
  );
  const control = "grid h-12 w-12 place-items-center text-muted transition-colors hover:text-white";

  return (
    <header data-tauri-drag-region className="flex h-12 shrink-0 items-center border-b border-line">
      <span data-tauri-drag-region className="heading pl-5 text-lg">
        Rift<span className="text-riot">Clean</span>
      </span>
      <div data-tauri-drag-region className="h-full flex-1" />
      <div className="panel mr-4 flex gap-1 p-0.5">
        {mode(true, "Simulación", FlaskConical, "bg-cyan text-bg")}
        {mode(false, "Limpieza real", Flame, "bg-riot text-white")}
      </div>
      <button aria-label="Minimizar" className={`${control} hover:bg-line`} onClick={() => win().minimize()}>
        <Minus size={16} />
      </button>
      <button aria-label="Maximizar" className={`${control} hover:bg-line`} onClick={() => win().toggleMaximize()}>
        <Square size={13} />
      </button>
      <button aria-label="Cerrar" className={`${control} hover:bg-riot`} onClick={() => win().close()}>
        <X size={17} />
      </button>
    </header>
  );
}

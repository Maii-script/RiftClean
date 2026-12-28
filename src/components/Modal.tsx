import type { ReactNode } from "react";

export function Modal({ title, children, actions, onClose }: {
  title: string;
  children: ReactNode;
  actions: ReactNode;
  onClose: () => void;
}) {
  return (
    <div
      className="fixed inset-0 z-10 grid place-items-center bg-black/75 p-6"
      onKeyDown={(e) => e.key === "Escape" && onClose()}
    >
      <div role="dialog" aria-modal="true" aria-label={title} className="panel cut rise w-full max-w-md !bg-panel p-6">
        <h2 className="heading mb-3 text-2xl">{title}</h2>
        <div className="space-y-2 text-sm text-muted">{children}</div>
        <div className="mt-6 flex justify-end gap-2">{actions}</div>
      </div>
    </div>
  );
}

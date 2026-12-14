import { CheckCircle2, Info, X } from 'lucide-react';

export interface ToastMessage {
  id: string;
  tone: 'success' | 'info';
  message: string;
}

export function ToastViewport({
  toasts,
  onDismiss,
}: {
  toasts: ToastMessage[];
  onDismiss: (id: string) => void;
}) {
  if (toasts.length === 0) return null;

  return (
    <div
      aria-live="polite"
      aria-label="Notifications"
      className="pointer-events-none fixed top-4 left-1/2 z-50 flex w-80 max-w-[calc(100vw-2rem)] -translate-x-1/2 flex-col gap-2"
    >
      {toasts.map((toast) => {
        const Icon = toast.tone === 'success' ? CheckCircle2 : Info;
        return (
          <div
            key={toast.id}
            role="status"
            className="pointer-events-auto flex items-center gap-2.5 rounded-md border border-border-strong bg-elevated px-3.5 py-2.5 text-xs text-primary shadow-xl"
          >
            <Icon
              className={
                toast.tone === 'success'
                  ? 'h-4 w-4 shrink-0 text-emerald-400'
                  : 'h-4 w-4 shrink-0 text-sky-400'
              }
              aria-hidden="true"
            />
            <span className="min-w-0 flex-1">{toast.message}</span>
            <button
              type="button"
              onClick={() => onDismiss(toast.id)}
              aria-label="Dismiss notification"
              className="rounded p-0.5 text-secondary hover:bg-hover hover:text-primary"
            >
              <X className="h-3.5 w-3.5" aria-hidden="true" />
            </button>
          </div>
        );
      })}
    </div>
  );
}

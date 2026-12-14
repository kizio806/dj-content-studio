import { cn } from '../../lib/utils';

const badgeStyles: Record<string, string> = {
  draft: 'border-border-default bg-elevated text-secondary',
  media_imported: 'border-sky-800/80 bg-sky-950/50 text-sky-300',
  synced: 'border-indigo-800/80 bg-indigo-950/50 text-indigo-300',
  rendering: 'border-amber-700/80 bg-amber-950/50 text-amber-300',
  queued: 'border-amber-700/80 bg-amber-950/50 text-amber-300',
  preparing: 'border-amber-700/80 bg-amber-950/50 text-amber-300',
  processing: 'border-amber-700/80 bg-amber-950/50 text-amber-300',
  validating: 'border-amber-700/80 bg-amber-950/50 text-amber-300',
  rendered: 'border-emerald-800/80 bg-emerald-950/50 text-emerald-300',
  completed: 'border-emerald-800/80 bg-emerald-950/50 text-emerald-300',
  render_failed: 'border-red-800/80 bg-red-950/50 text-red-300',
  failed: 'border-red-800/80 bg-red-950/50 text-red-300',
  cancelled: 'border-border-default bg-panel-alt text-muted',
  interrupted: 'border-amber-800/80 bg-amber-950/50 text-amber-300',
};

export function StatusBadge({ status }: { status: string }) {
  return (
    <span
      className={cn(
        'inline-flex items-center rounded border px-2 py-0.5 text-[11px] font-medium uppercase tracking-wider',
        badgeStyles[status] ?? 'border-border-default bg-elevated text-secondary',
      )}
    >
      {status.replace(/_/g, ' ')}
    </span>
  );
}

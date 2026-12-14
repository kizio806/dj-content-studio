import { Link, Outlet, useRouterState } from '@tanstack/react-router';
import {
  CheckCircle2,
  FolderKanban,
  Layers,
  Loader2,
  Settings,
  TriangleAlert,
  X,
} from 'lucide-react';
import { Alert } from '../ui/Alert';
import { ToastViewport } from '../ui/Toast';
import { cn } from '../../lib/utils';
import { useStudioStore } from '../../features/studio/model/studioStore';

export function DesktopShell() {
  const pathname = useRouterState({ select: (s) => s.location.pathname });
  const projects = useStudioStore((s) => s.projects);
  const activeProjectId = useStudioStore((s) => s.activeProjectId);
  const activeProject = projects.find((p) => p.id === activeProjectId) ?? null;
  const mediaTools = useStudioStore((s) => s.mediaTools);
  const busyMessage = useStudioStore((s) => s.busyMessage);
  const errorMessage = useStudioStore((s) => s.errorMessage);
  const clearError = useStudioStore((s) => s.clearError);
  const toasts = useStudioStore((s) => s.toasts);
  const dismissToast = useStudioStore((s) => s.dismissToast);

  const toolsOk = Boolean(mediaTools?.ffmpegAvailable && mediaTools?.ffprobeAvailable);

  const navLinkClass = (active: boolean) =>
    cn(
      'flex items-center gap-2.5 rounded-md px-3 py-2 text-xs font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-focus-ring',
      active
        ? 'bg-selected text-primary border border-border-strong'
        : 'text-secondary border border-transparent hover:bg-hover hover:text-primary',
    );

  return (
    <div className="flex h-screen overflow-hidden bg-app text-primary">
      <aside
        aria-label="Primary Sidebar"
        className="flex w-60 shrink-0 flex-col border-r border-border-default bg-sidebar"
      >
        <div className="border-b border-border-subtle px-4 py-4">
          <div className="flex items-center gap-2.5">
            <span className="flex h-7 w-7 items-center justify-center rounded-md bg-accent/15 text-accent">
              <Layers className="h-4 w-4" aria-hidden="true" />
            </span>
            <div className="min-w-0">
              <p className="truncate text-sm font-semibold tracking-tight text-primary">
                DJ Content Studio
              </p>
              <p className="text-[11px] text-muted">Local Desktop Production</p>
            </div>
          </div>
        </div>

        <nav aria-label="Main navigation" className="flex-1 space-y-1 p-3">
          <Link to="/" className={navLinkClass(pathname === '/')}>
            <FolderKanban className="h-4 w-4 shrink-0" aria-hidden="true" />
            <span>Projects</span>
          </Link>

          {activeProject && (
            <Link to="/project" className={navLinkClass(pathname === '/project')}>
              <span className="h-2 w-2 shrink-0 rounded-full bg-accent" aria-hidden="true" />
              <span className="min-w-0 flex-1 truncate">{activeProject.name}</span>
            </Link>
          )}

          <Link to="/settings" className={navLinkClass(pathname === '/settings')}>
            <Settings className="h-4 w-4 shrink-0" aria-hidden="true" />
            <span>Settings</span>
          </Link>
        </nav>

        <div className="border-t border-border-subtle p-3">
          {mediaTools && (
            <Link
              to="/settings"
              className={cn(
                'flex items-center gap-2 rounded-md border px-3 py-2 text-xs transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-focus-ring',
                toolsOk
                  ? 'border-border-default bg-panel text-secondary hover:bg-hover hover:text-primary'
                  : 'border-amber-700/80 bg-amber-950/40 text-amber-200 hover:bg-amber-950/60',
              )}
            >
              {toolsOk ? (
                <CheckCircle2
                  className="h-3.5 w-3.5 shrink-0 text-emerald-400"
                  aria-hidden="true"
                />
              ) : (
                <TriangleAlert className="h-3.5 w-3.5 shrink-0 text-amber-400" aria-hidden="true" />
              )}
              <span className="min-w-0 flex-1 truncate">
                {toolsOk ? 'FFmpeg & FFprobe Ready' : 'FFmpeg / FFprobe Missing'}
              </span>
            </Link>
          )}
        </div>
      </aside>

      <div className="flex min-w-0 flex-1 flex-col">
        {busyMessage && (
          <div
            role="status"
            aria-live="polite"
            className="flex items-center gap-2 border-b border-border-default bg-panel px-6 py-2 text-xs text-secondary"
          >
            <Loader2 className="h-3.5 w-3.5 animate-spin text-accent" aria-hidden="true" />
            <span>{busyMessage}</span>
          </div>
        )}

        {errorMessage && (
          <div className="border-b border-border-subtle bg-app px-6 pt-4">
            <Alert tone="error">
              <div className="flex items-start justify-between gap-3">
                <p className="text-xs leading-relaxed">{errorMessage}</p>
                <button
                  type="button"
                  onClick={clearError}
                  aria-label="Dismiss"
                  className="rounded p-1 text-red-200 hover:bg-red-900/50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-focus-ring"
                >
                  <X className="h-3.5 w-3.5" aria-hidden="true" />
                </button>
              </div>
            </Alert>
          </div>
        )}

        <main className="min-w-0 flex-1 overflow-y-auto px-6 py-6">
          <div className="mx-auto max-w-6xl">
            <Outlet />
          </div>
        </main>
      </div>

      <ToastViewport toasts={toasts} onDismiss={dismissToast} />
    </div>
  );
}

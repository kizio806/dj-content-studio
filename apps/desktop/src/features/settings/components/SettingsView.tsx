import { CheckCircle2, FolderCog, RefreshCw, RotateCcw, TriangleAlert } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Alert } from '../../../components/ui/Alert';
import { Breadcrumbs } from '../../../components/ui/Breadcrumbs';
import { Button } from '../../../components/ui/Button';
import { Card, PanelHeader, SubCard } from '../../../components/ui/Card';
import { FieldLabel, TextInput } from '../../../components/ui/Input';
import { useStudioStore } from '../../studio/model/studioStore';

export function SettingsView() {
  const appSettings = useStudioStore((s) => s.appSettings);
  const appPaths = useStudioStore((s) => s.appPaths);
  const mediaTools = useStudioStore((s) => s.mediaTools);
  const saveSettings = useStudioStore((s) => s.saveSettings);
  const refreshMediaTools = useStudioStore((s) => s.refreshMediaTools);

  const [ffmpegCustomPath, setFfmpegCustomPath] = useState(appSettings?.ffmpegCustomPath ?? '');
  const [ffprobeCustomPath, setFfprobeCustomPath] = useState(appSettings?.ffprobeCustomPath ?? '');
  const [savedNotice, setSavedNotice] = useState(false);

  useEffect(() => {
    setFfmpegCustomPath(appSettings?.ffmpegCustomPath ?? '');
    setFfprobeCustomPath(appSettings?.ffprobeCustomPath ?? '');
  }, [appSettings?.ffmpegCustomPath, appSettings?.ffprobeCustomPath]);

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    setSavedNotice(false);
    const ok = await saveSettings({
      ffmpegCustomPath: ffmpegCustomPath.trim() ? ffmpegCustomPath.trim() : null,
      ffprobeCustomPath: ffprobeCustomPath.trim() ? ffprobeCustomPath.trim() : null,
    });
    if (ok) {
      setSavedNotice(true);
    }
  };

  const handleResetCustomPaths = async () => {
    setSavedNotice(false);
    setFfmpegCustomPath('');
    setFfprobeCustomPath('');
    const ok = await saveSettings({
      ffmpegCustomPath: null,
      ffprobeCustomPath: null,
    });
    if (ok) {
      setSavedNotice(true);
    }
  };

  return (
    <div className="space-y-6">
      <div className="space-y-1.5 border-b border-border-subtle pb-4">
        <Breadcrumbs items={[{ label: 'Settings' }]} />
        <h1 className="text-xl font-semibold tracking-tight text-primary">
          Settings &amp; Media Diagnostics
        </h1>
        <p className="text-xs text-secondary">
          Configure external FFmpeg / FFprobe binaries and inspect local SQLite workspace folders.
        </p>
      </div>

      <Card>
        <PanelHeader
          title="Media Engine & FFmpeg Paths"
          description="DJ Content Studio uses system-installed FFmpeg and FFprobe (or custom binary paths below) for inspection and MP4 rendering."
          actions={
            <Button variant="secondary" size="sm" onClick={() => void refreshMediaTools()}>
              <RefreshCw className="h-3.5 w-3.5" aria-hidden="true" />
              Re-check FFmpeg
            </Button>
          }
        />

        {mediaTools && (
          <div className="mb-5 grid gap-4 md:grid-cols-2">
            <ToolDiagnosticCard
              name="FFmpeg Renderer"
              available={mediaTools.ffmpegAvailable}
              version={mediaTools.ffmpegVersion}
              resolvedPath={mediaTools.ffmpegPath}
            />
            <ToolDiagnosticCard
              name="FFprobe Inspector"
              available={mediaTools.ffprobeAvailable}
              version={mediaTools.ffprobeVersion}
              resolvedPath={mediaTools.ffprobePath}
            />
          </div>
        )}

        {mediaTools && (!mediaTools.ffmpegAvailable || !mediaTools.ffprobeAvailable) && (
          <Alert tone="warning" className="mb-5">
            {mediaTools.diagnosticMessage ??
              'FFmpeg or FFprobe could not be executed. Install FFmpeg or enter valid binary paths below.'}
          </Alert>
        )}

        <form onSubmit={(e) => void handleSave(e)} className="space-y-4">
          <div className="grid gap-4 md:grid-cols-2">
            <div>
              <FieldLabel htmlFor="ffmpeg-path">Custom FFmpeg executable path</FieldLabel>
              <TextInput
                id="ffmpeg-path"
                value={ffmpegCustomPath}
                onChange={(e) => {
                  setFfmpegCustomPath(e.target.value);
                  setSavedNotice(false);
                }}
                placeholder="Default: ffmpeg from PATH"
              />
            </div>

            <div>
              <FieldLabel htmlFor="ffprobe-path">Custom FFprobe executable path</FieldLabel>
              <TextInput
                id="ffprobe-path"
                value={ffprobeCustomPath}
                onChange={(e) => {
                  setFfprobeCustomPath(e.target.value);
                  setSavedNotice(false);
                }}
                placeholder="Default: ffprobe from PATH"
              />
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-3 border-t border-border-subtle pt-4">
            <Button type="submit" variant="accent">
              Save Settings
            </Button>
            {(appSettings?.ffmpegCustomPath || appSettings?.ffprobeCustomPath) && (
              <Button variant="ghost" size="sm" onClick={() => void handleResetCustomPaths()}>
                <RotateCcw className="h-3.5 w-3.5" aria-hidden="true" />
                Reset to System PATH
              </Button>
            )}
            {savedNotice && (
              <span className="text-xs font-medium text-emerald-400" role="status">
                Settings saved.
              </span>
            )}
          </div>
        </form>
      </Card>

      {appPaths && (
        <Card>
          <PanelHeader
            title="Local Desktop Storage Directories"
            description="All project assets, SQLite metadata, and rendered outputs stay strictly on this computer."
            badge={<FolderCog className="h-4 w-4 text-muted" aria-hidden="true" />}
          />
          <dl className="grid gap-y-2.5 text-xs md:grid-cols-[180px_1fr]">
            <dt className="text-muted">Data Root</dt>
            <dd className="break-all font-mono text-primary">{appPaths.dataRoot}</dd>
            <dt className="text-muted">SQLite Database</dt>
            <dd className="break-all font-mono text-primary">{appPaths.databasePath}</dd>
            <dt className="text-muted">Themes Directory</dt>
            <dd className="break-all font-mono text-primary">{appPaths.themesDir}</dd>
          </dl>
        </Card>
      )}
    </div>
  );
}

function ToolDiagnosticCard({
  name,
  available,
  version,
  resolvedPath,
}: {
  name: string;
  available: boolean;
  version?: string | null;
  resolvedPath: string;
}) {
  return (
    <SubCard className="space-y-2">
      <div className="flex items-center justify-between gap-2">
        <span className="text-xs font-semibold text-primary">{name}</span>
        <span
          className={
            available
              ? 'inline-flex items-center gap-1 text-[11px] font-medium text-emerald-300'
              : 'inline-flex items-center gap-1 text-[11px] font-medium text-amber-300'
          }
        >
          {available ? (
            <>
              <CheckCircle2 className="h-3.5 w-3.5" aria-hidden="true" />
              Available
            </>
          ) : (
            <>
              <TriangleAlert className="h-3.5 w-3.5" aria-hidden="true" />
              Missing
            </>
          )}
        </span>
      </div>
      <p className="truncate font-mono text-[11px] text-secondary">{resolvedPath}</p>
      <p className="text-[11px] text-muted">{version ?? 'Version unavailable'}</p>
    </SubCard>
  );
}

import { Link } from '@tanstack/react-router';
import { CheckCircle2, CircleAlert, Download, Film, Square } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Alert } from '../../../components/ui/Alert';
import { Button } from '../../../components/ui/Button';
import { Card, PanelHeader, SubCard } from '../../../components/ui/Card';
import { ProgressBar } from '../../../components/ui/ProgressBar';
import { StatusBadge } from '../../../components/ui/StatusBadge';
import {
  buildMediaUrl,
  desktopApi,
  type ProjectDto,
  type RenderJobDto,
} from '../../../lib/desktop-ipc';
import { formatBytes, formatDateTime, formatDuration, slugifyFilename } from '../../../lib/utils';
import { ACTIVE_JOB_STATUSES, type WorkflowStage } from '../../studio/model/studioStore';

interface RenderExportSectionProps {
  project: ProjectDto;
  activeJob: RenderJobDto | null;
  renderHistory: RenderJobDto[];
  ffmpegAvailable: boolean;
  onStartRender: (projectId: string) => Promise<void>;
  onCancelRender: (jobId: string) => Promise<void>;
  onExportRender: (projectId: string, destPath: string) => Promise<string | null>;
  onNavigateStage?: (stage: WorkflowStage) => void;
}

export function RenderExportSection({
  project,
  activeJob,
  renderHistory,
  ffmpegAvailable,
  onStartRender,
  onCancelRender,
  onExportRender,
  onNavigateStage,
}: RenderExportSectionProps) {
  const [exportSuccessPath, setExportSuccessPath] = useState<string | null>(null);
  const [previewError, setPreviewError] = useState<string | null>(null);
  const [elapsedSeconds, setElapsedSeconds] = useState(0);

  useEffect(() => {
    setExportSuccessPath(null);
    setPreviewError(null);
  }, [project.id, project.latestRender?.renderedAt]);

  const isRendering = activeJob !== null && ACTIVE_JOB_STATUSES.includes(activeJob.status);

  useEffect(() => {
    if (!isRendering || !activeJob) {
      setElapsedSeconds(0);
      return;
    }
    const startedMs = Date.parse(activeJob.createdAt);
    const updateElapsed = () => {
      if (Number.isNaN(startedMs)) return;
      setElapsedSeconds(Math.max(0, Math.floor((Date.now() - startedMs) / 1000)));
    };
    updateElapsed();
    const timer = window.setInterval(updateElapsed, 1000);
    return () => window.clearInterval(timer);
  }, [isRendering, activeJob]);

  const hasCamera = Boolean(project.cameraVideo);
  const hasAudio = Boolean(project.masterAudio);
  const canRender = hasCamera && hasAudio && ffmpegAvailable && !isRendering;

  const handleExport = async () => {
    setExportSuccessPath(null);
    const slug = slugifyFilename(project.name);
    const dest = await desktopApi.pickExportDestination(`${slug}-render.mp4`);
    if (!dest) return;
    const saved = await onExportRender(project.id, dest);
    if (saved) {
      setExportSuccessPath(saved);
    }
  };

  const progressTone =
    activeJob?.status === 'failed'
      ? 'error'
      : activeJob?.status === 'completed'
        ? 'success'
        : 'accent';

  return (
    <Card>
      <PanelHeader
        title="5. Render, Preview & Export"
        description="Generates a validated 1080×1920 MP4 locally using FFmpeg composition and Rust SVG overlay rendering."
        actions={
          <>
            {isRendering && activeJob && (
              <Button variant="danger" size="sm" onClick={() => void onCancelRender(activeJob.id)}>
                <Square className="h-3.5 w-3.5" aria-hidden="true" />
                Cancel Render
              </Button>
            )}
            <Button
              variant="accent"
              disabled={!canRender}
              onClick={() => void onStartRender(project.id)}
            >
              <Film className="h-4 w-4" aria-hidden="true" />
              {isRendering ? 'Rendering…' : 'Render MP4'}
            </Button>
          </>
        }
      />

      <SubCard className="mb-5">
        <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
          <h3 className="text-xs font-medium text-primary">Render Readiness Checklist</h3>
          <span className="text-[11px] text-muted tabular-nums">
            Sync {project.sync.offsetMs >= 0 ? `+${project.sync.offsetMs}` : project.sync.offsetMs}{' '}
            ms &middot; Theme {project.themeId}
          </span>
        </div>

        <ul className="space-y-2 text-xs">
          <ReadinessRow
            ok={hasCamera}
            label="Camera video imported (.mp4 / .mov)"
            action={
              !hasCamera && onNavigateStage ? (
                <button
                  type="button"
                  onClick={() => onNavigateStage('media')}
                  className="text-accent hover:underline"
                >
                  Import video
                </button>
              ) : undefined
            }
          />
          <ReadinessRow
            ok={hasAudio}
            label="Master audio WAV imported (.wav)"
            action={
              !hasAudio && onNavigateStage ? (
                <button
                  type="button"
                  onClick={() => onNavigateStage('media')}
                  className="text-accent hover:underline"
                >
                  Import WAV
                </button>
              ) : undefined
            }
          />
          <ReadinessRow
            ok={ffmpegAvailable}
            label="FFmpeg / FFprobe media toolchain ready"
            action={
              !ffmpegAvailable ? (
                <Link to="/settings" className="text-accent hover:underline">
                  Configure in Settings
                </Link>
              ) : undefined
            }
          />
        </ul>
      </SubCard>

      {activeJob && (
        <div className="mb-5 space-y-2.5 rounded-md border border-border-default bg-panel-alt p-4">
          <div className="flex flex-wrap items-center justify-between gap-2 text-xs">
            <span className="flex items-center gap-2">
              <StatusBadge status={activeJob.status} />
              <span className="text-secondary">{activeJob.stage}</span>
            </span>
            <div className="flex items-center gap-3 font-mono text-primary tabular-nums">
              {isRendering && <span className="text-muted">{elapsedSeconds}s elapsed</span>}
              <span>{activeJob.progressPercent}%</span>
            </div>
          </div>
          <ProgressBar
            percent={activeJob.progressPercent}
            tone={progressTone}
            label="Render progress"
          />
          {activeJob.errorMessage && (
            <Alert tone="error" className="mt-2">
              {activeJob.errorMessage}
            </Alert>
          )}
        </div>
      )}

      {exportSuccessPath && (
        <Alert tone="success" className="mb-5">
          Exported MP4 to <span className="font-mono text-xs">{exportSuccessPath}</span>
        </Alert>
      )}

      {project.latestRender && (
        <div className="grid gap-5 rounded-md border border-border-default bg-panel-alt p-4 md:grid-cols-[240px_1fr]">
          <div className="space-y-2">
            <video
              controls
              src={buildMediaUrl(project.id, 'render', {
                cacheBust: project.latestRender.renderedAt,
              })}
              onError={() =>
                setPreviewError(
                  'Video preview unavailable in system WebView (missing H.264/AAC codec such as gst-libav on Linux). Use Export MP4 to play in an external player.',
                )
              }
              className="aspect-[9/16] w-full rounded-md border border-border-default bg-black object-contain"
            />
            {previewError && <Alert tone="info">{previewError}</Alert>}
          </div>

          <div className="flex flex-col justify-between gap-4">
            <div>
              <div className="flex items-center justify-between gap-2">
                <h3 className="text-sm font-semibold text-primary">Validated Render Output</h3>
                <StatusBadge status="completed" />
              </div>
              <dl className="mt-3 grid grid-cols-2 gap-x-4 gap-y-1.5 text-xs tabular-nums">
                <dt className="text-muted">Resolution</dt>
                <dd className="text-primary">
                  {project.latestRender.video.width}×{project.latestRender.video.height}
                </dd>
                <dt className="text-muted">Frame rate</dt>
                <dd className="text-primary">{project.latestRender.video.fps} FPS</dd>
                <dt className="text-muted">Duration</dt>
                <dd className="text-primary">
                  {formatDuration(project.latestRender.video.durationSeconds)}
                </dd>
                <dt className="text-muted">Codec</dt>
                <dd className="text-primary">
                  {project.latestRender.video.codec} (
                  {project.latestRender.video.pixelFormat ?? 'yuv420p'})
                </dd>
                <dt className="text-muted">File size</dt>
                <dd className="text-primary">{formatBytes(project.latestRender.fileSizeBytes)}</dd>
                <dt className="text-muted">Rendered at</dt>
                <dd className="text-secondary">
                  {formatDateTime(project.latestRender.renderedAt)}
                </dd>
              </dl>
            </div>

            <div className="flex flex-wrap items-center gap-3 border-t border-border-subtle pt-3">
              <Button variant="accent" onClick={() => void handleExport()}>
                <Download className="h-4 w-4" aria-hidden="true" />
                Export MP4
              </Button>
              <span className="text-[11px] text-muted">
                Copies validated MP4 safely to your selected folder.
              </span>
            </div>
          </div>
        </div>
      )}

      {renderHistory.length > 0 && (
        <div className="mt-5 border-t border-border-subtle pt-4">
          <h3 className="mb-2.5 text-xs font-medium uppercase tracking-wider text-muted">
            Render Job History ({renderHistory.length})
          </h3>
          <div className="space-y-1.5 text-xs">
            {renderHistory.slice(0, 6).map((job) => (
              <div
                key={job.id}
                className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-border-default bg-panel-alt px-3 py-2"
              >
                <div className="flex items-center gap-2.5">
                  <StatusBadge status={job.status} />
                  <span className="text-secondary">{job.stage}</span>
                </div>
                <div className="flex items-center gap-3 text-[11px] text-muted tabular-nums">
                  <span>{job.themeId}</span>
                  <span>{formatDateTime(job.createdAt)}</span>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
    </Card>
  );
}

function ReadinessRow({
  ok,
  label,
  action,
}: {
  ok: boolean;
  label: string;
  action?: React.ReactNode;
}) {
  return (
    <li className="flex items-center justify-between gap-2">
      <span className="flex items-center gap-2 text-secondary">
        {ok ? (
          <CheckCircle2 className="h-3.5 w-3.5 shrink-0 text-emerald-400" aria-hidden="true" />
        ) : (
          <CircleAlert className="h-3.5 w-3.5 shrink-0 text-amber-400" aria-hidden="true" />
        )}
        <span className={ok ? 'text-primary' : 'text-amber-200'}>{label}</span>
      </span>
      {action}
    </li>
  );
}

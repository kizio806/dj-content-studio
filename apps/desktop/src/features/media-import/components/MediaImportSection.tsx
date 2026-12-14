import { CheckCircle2, Film, Music, Upload } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Alert } from '../../../components/ui/Alert';
import { Button } from '../../../components/ui/Button';
import { Card, PanelHeader, SubCard } from '../../../components/ui/Card';
import { desktopApi, type ProjectDto } from '../../../lib/desktop-ipc';
import { cn, formatBytes, formatDuration } from '../../../lib/utils';

interface MediaImportSectionProps {
  project: ProjectDto;
  onImportCamera: (projectId: string, sourcePath: string) => Promise<boolean>;
  onImportMasterAudio: (projectId: string, sourcePath: string) => Promise<boolean>;
}

function fileExtension(filePath: string): string {
  const dotIdx = filePath.lastIndexOf('.');
  return dotIdx >= 0 ? filePath.slice(dotIdx + 1).toLowerCase() : '';
}

export function MediaImportSection({
  project,
  onImportCamera,
  onImportMasterAudio,
}: MediaImportSectionProps) {
  const [isDragging, setIsDragging] = useState(false);
  const [dropError, setDropError] = useState<string | null>(null);

  useEffect(() => {
    setDropError(null);
    setIsDragging(false);
  }, [project.id]);

  useEffect(() => {
    let mounted = true;
    let unlisten: (() => void) | undefined;

    void desktopApi
      .onDragDropFiles((ev) => {
        if (!mounted) return;
        if (ev.type === 'enter' || ev.type === 'over') {
          setIsDragging(true);
          return;
        }
        setIsDragging(false);
        if (ev.type !== 'drop' || !ev.paths || ev.paths.length === 0) return;

        setDropError(null);
        void (async () => {
          for (const path of ev.paths ?? []) {
            const ext = fileExtension(path);
            if (ext === 'mp4' || ext === 'mov') {
              await onImportCamera(project.id, path);
            } else if (ext === 'wav') {
              await onImportMasterAudio(project.id, path);
            } else {
              setDropError(
                `Unsupported dropped file "${path.split(/[\\/]/).pop() ?? path}". Use .mp4 / .mov for camera video or .wav for master audio.`,
              );
            }
          }
        })();
      })
      .then((fn) => {
        if (!mounted) {
          fn();
          return;
        }
        unlisten = fn;
      });

    return () => {
      mounted = false;
      unlisten?.();
    };
  }, [project.id, onImportCamera, onImportMasterAudio]);

  const handlePickCamera = async () => {
    setDropError(null);
    const selected = await desktopApi.pickCameraVideo();
    if (selected) {
      await onImportCamera(project.id, selected);
    }
  };

  const handlePickMaster = async () => {
    setDropError(null);
    const selected = await desktopApi.pickMasterAudio();
    if (selected) {
      await onImportMasterAudio(project.id, selected);
    }
  };

  const durationDeltaSec =
    project.cameraVideo && project.masterAudio
      ? Math.abs(
          project.cameraVideo.metadata.durationSeconds -
            project.masterAudio.metadata.durationSeconds,
        )
      : 0;

  return (
    <Card>
      <PanelHeader
        title="1. Source Media Import"
        description="Selected files are copied into isolated local project storage. Your original recordings remain untouched."
      />

      <div
        className={cn(
          'mb-5 flex items-center gap-3 rounded-md border border-dashed px-4 py-3 text-xs transition-colors',
          isDragging
            ? 'border-accent bg-accent-soft text-primary'
            : 'border-border-default bg-panel-alt text-secondary',
        )}
      >
        <Upload className="h-4 w-4 shrink-0 text-accent" aria-hidden="true" />
        <span>
          Drag and drop <span className="font-medium text-primary">.mp4</span> /{' '}
          <span className="font-medium text-primary">.mov</span> camera footage or{' '}
          <span className="font-medium text-primary">.wav</span> master audio anywhere in this
          window, or select files manually below.
        </span>
      </div>

      {dropError && (
        <Alert tone="warning" className="mb-4">
          {dropError}
        </Alert>
      )}

      <div className="grid gap-5 lg:grid-cols-2">
        <SubCard className="flex flex-col justify-between">
          <div>
            <div className="flex items-start justify-between gap-3">
              <div className="flex items-center gap-2.5">
                <div className="flex h-8 w-8 items-center justify-center rounded-md border border-border-default bg-panel text-secondary">
                  <Film className="h-4 w-4" aria-hidden="true" />
                </div>
                <div>
                  <h3 className="text-sm font-medium text-primary">Camera Recording</h3>
                  <p className="text-[11px] text-muted">MP4 / MOV &middot; H.264 / QuickTime</p>
                </div>
              </div>
              <Button variant="secondary" size="sm" onClick={() => void handlePickCamera()}>
                {project.cameraVideo ? 'Replace Video' : 'Select Video'}
              </Button>
            </div>

            {project.cameraVideo ? (
              <div className="mt-4 space-y-3 border-t border-border-subtle pt-3">
                <div className="flex items-center gap-2 text-xs text-emerald-300">
                  <CheckCircle2 className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
                  <span className="truncate font-medium text-primary">
                    {project.cameraVideo.originalFilename}
                  </span>
                </div>
                <dl className="grid grid-cols-2 gap-x-4 gap-y-1.5 text-xs tabular-nums">
                  <dt className="text-muted">Resolution</dt>
                  <dd className="text-primary">
                    {project.cameraVideo.metadata.width}×{project.cameraVideo.metadata.height}
                  </dd>
                  <dt className="text-muted">Duration / FPS</dt>
                  <dd className="text-primary">
                    {formatDuration(project.cameraVideo.metadata.durationSeconds)} @{' '}
                    {project.cameraVideo.metadata.fps.toFixed(
                      Number.isInteger(project.cameraVideo.metadata.fps) ? 0 : 2,
                    )}{' '}
                    fps
                  </dd>
                  <dt className="text-muted">Codec</dt>
                  <dd className="text-primary">
                    {project.cameraVideo.metadata.codec}
                    {project.cameraVideo.metadata.pixelFormat
                      ? ` (${project.cameraVideo.metadata.pixelFormat})`
                      : ''}
                  </dd>
                  <dt className="text-muted">File size</dt>
                  <dd className="text-primary">{formatBytes(project.cameraVideo.fileSizeBytes)}</dd>
                  <dt className="text-muted">Scratch audio</dt>
                  <dd className="text-secondary">
                    {project.cameraVideo.metadata.hasAudio
                      ? 'Present (stripped on render)'
                      : 'No camera audio stream'}
                  </dd>
                </dl>
              </div>
            ) : (
              <p className="mt-4 border-t border-border-subtle pt-3 text-xs text-muted">
                No camera recording imported yet.
              </p>
            )}
          </div>
        </SubCard>

        <SubCard className="flex flex-col justify-between">
          <div>
            <div className="flex items-start justify-between gap-3">
              <div className="flex items-center gap-2.5">
                <div className="flex h-8 w-8 items-center justify-center rounded-md border border-border-default bg-panel text-secondary">
                  <Music className="h-4 w-4" aria-hidden="true" />
                </div>
                <div>
                  <h3 className="text-sm font-medium text-primary">Master Audio</h3>
                  <p className="text-[11px] text-muted">Uncompressed WAV &middot; Mixer Line Out</p>
                </div>
              </div>
              <Button variant="secondary" size="sm" onClick={() => void handlePickMaster()}>
                {project.masterAudio ? 'Replace WAV' : 'Select WAV'}
              </Button>
            </div>

            {project.masterAudio ? (
              <div className="mt-4 space-y-3 border-t border-border-subtle pt-3">
                <div className="flex items-center gap-2 text-xs text-emerald-300">
                  <CheckCircle2 className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
                  <span className="truncate font-medium text-primary">
                    {project.masterAudio.originalFilename}
                  </span>
                </div>
                <dl className="grid grid-cols-2 gap-x-4 gap-y-1.5 text-xs tabular-nums">
                  <dt className="text-muted">Sample rate</dt>
                  <dd className="text-primary">{project.masterAudio.metadata.sampleRate} Hz</dd>
                  <dt className="text-muted">Duration / Channels</dt>
                  <dd className="text-primary">
                    {formatDuration(project.masterAudio.metadata.durationSeconds)} (
                    {project.masterAudio.metadata.channels}ch)
                  </dd>
                  <dt className="text-muted">Codec</dt>
                  <dd className="text-primary">{project.masterAudio.metadata.codec}</dd>
                  <dt className="text-muted">File size</dt>
                  <dd className="text-primary">{formatBytes(project.masterAudio.fileSizeBytes)}</dd>
                </dl>
              </div>
            ) : (
              <p className="mt-4 border-t border-border-subtle pt-3 text-xs text-muted">
                No master WAV recording imported yet.
              </p>
            )}
          </div>
        </SubCard>
      </div>

      {durationDeltaSec > 2 && project.cameraVideo && project.masterAudio && (
        <Alert tone="info" className="mt-4">
          Camera video ({formatDuration(project.cameraVideo.metadata.durationSeconds)}) and master
          WAV ({formatDuration(project.masterAudio.metadata.durationSeconds)}) differ by{' '}
          {durationDeltaSec.toFixed(1)}s. Use Step 3 (Sync) to align their start timing cleanly.
        </Alert>
      )}
    </Card>
  );
}

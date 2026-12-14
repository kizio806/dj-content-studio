import { Pause, Play, RotateCcw } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Alert } from '../../../components/ui/Alert';
import { Button } from '../../../components/ui/Button';
import { Card, PanelHeader, SubCard } from '../../../components/ui/Card';
import { FieldLabel, TextInput } from '../../../components/ui/Input';
import { buildMediaUrl, type ProjectDto } from '../../../lib/desktop-ipc';
import { formatDuration } from '../../../lib/utils';
import { useAudioVideoSync } from '../hooks/useAudioVideoSync';

const MIN_OFFSET_MS = -120_000;
const MAX_OFFSET_MS = 120_000;

interface SyncWorkspaceProps {
  project: ProjectDto;
  onSaveOffset: (projectId: string, offsetMs: number) => Promise<boolean>;
  onDirtyChange?: (dirty: boolean) => void;
}

export function formatOffsetLabel(offsetMs: number): string {
  const sign = offsetMs > 0 ? '+' : '';
  return `${sign}${offsetMs} ms (${(offsetMs / 1000).toFixed(2)}s)`;
}

function clampOffset(value: number): number {
  return Math.max(MIN_OFFSET_MS, Math.min(MAX_OFFSET_MS, Math.round(value)));
}

export function SyncWorkspace({ project, onSaveOffset, onDirtyChange }: SyncWorkspaceProps) {
  const initialOffsetMs = project.sync.offsetMs;
  const videoDuration = project.cameraVideo?.metadata.durationSeconds ?? 0;
  const audioDuration = project.masterAudio?.metadata.durationSeconds ?? 0;
  const ready = Boolean(project.cameraVideo && project.masterAudio);

  const [offsetMs, setOffsetMs] = useState(initialOffsetMs);
  const [muteCameraAudio, setMuteCameraAudio] = useState(true);
  const [saving, setSaving] = useState(false);
  const [savedNotice, setSavedNotice] = useState<string | null>(null);

  useEffect(() => {
    setOffsetMs(initialOffsetMs);
    setSavedNotice(null);
  }, [project.id, initialOffsetMs]);

  const isDirty = offsetMs !== initialOffsetMs;

  useEffect(() => {
    onDirtyChange?.(ready && isDirty);
  }, [ready, isDirty, onDirtyChange]);

  const {
    videoRef,
    audioRef,
    isPlaying,
    currentTime,
    mediaError,
    togglePlay,
    handleSeek,
    handleVideoTimeUpdate,
    handleVideoEnded,
  } = useAudioVideoSync(offsetMs, muteCameraAudio, project.id);

  const updateOffset = (next: number) => {
    setOffsetMs(clampOffset(next));
    setSavedNotice(null);
  };

  const nudge = (deltaMs: number) => {
    updateOffset(offsetMs + deltaMs);
  };

  const handleSave = async () => {
    setSaving(true);
    setSavedNotice(null);
    try {
      await onSaveOffset(project.id, offsetMs);
      setSavedNotice('Offset saved');
    } catch {
      // Error surfaced via studioStore errorMessage banner
    } finally {
      setSaving(false);
    }
  };

  const offsetSec = offsetMs / 1000;
  const minTimeline = Math.min(0, offsetSec);
  const maxTimeline = Math.max(videoDuration, offsetSec + audioDuration, 1);
  const totalSpan = Math.max(maxTimeline - minTimeline, 0.1);
  const camLeftPct = ((0 - minTimeline) / totalSpan) * 100;
  const camWidthPct = Math.max(4, (videoDuration / totalSpan) * 100);
  const audioLeftPct = ((offsetSec - minTimeline) / totalSpan) * 100;
  const audioWidthPct = Math.max(4, (audioDuration / totalSpan) * 100);

  return (
    <Card>
      <PanelHeader
        title="3. Audio & Video Synchronization"
        description="Align the uncompressed master WAV recording with camera video. Positive offsets delay master audio start; negative offsets seek ahead into master audio."
        badge={
          ready && isDirty ? (
            <span className="rounded border border-amber-700/80 bg-amber-950/50 px-2 py-0.5 text-[11px] font-medium text-amber-300">
              Unsaved offset
            </span>
          ) : undefined
        }
      />

      {!ready ? (
        <Alert tone="info">
          Import both a Camera Recording and a Master WAV in Step 1 (Media) to unlock dual-stream
          sync preview.
        </Alert>
      ) : (
        <div className="grid gap-6 lg:grid-cols-12">
          <div className="space-y-4 lg:col-span-7">
            <div className="overflow-hidden rounded-lg border border-border-default bg-black">
              <video
                ref={videoRef}
                src={buildMediaUrl(project.id, 'camera', {
                  cacheBust: project.cameraVideo?.importedAt,
                })}
                className="mx-auto max-h-96 w-full object-contain"
                playsInline
                onTimeUpdate={handleVideoTimeUpdate}
                onEnded={handleVideoEnded}
              />
              <audio
                ref={audioRef}
                src={buildMediaUrl(project.id, 'master_audio', {
                  cacheBust: project.masterAudio?.importedAt,
                })}
                preload="auto"
              />
            </div>

            {mediaError && <Alert tone="error">{mediaError}</Alert>}

            <div className="flex flex-wrap items-center gap-3 rounded-md border border-border-default bg-panel-alt px-3.5 py-2.5">
              <Button variant="accent" onClick={() => void togglePlay()} size="sm">
                {isPlaying ? (
                  <>
                    <Pause className="h-3.5 w-3.5" aria-hidden="true" />
                    Pause
                  </>
                ) : (
                  <>
                    <Play className="h-3.5 w-3.5" aria-hidden="true" />
                    Play Sync Preview
                  </>
                )}
              </Button>

              <label className="flex min-w-[180px] flex-1 items-center gap-2.5 text-xs text-secondary tabular-nums">
                <span className="shrink-0">
                  Timeline: {formatDuration(currentTime)} / {formatDuration(videoDuration)}
                </span>
                <input
                  type="range"
                  min={0}
                  max={Math.max(videoDuration, 1)}
                  step={0.05}
                  value={currentTime}
                  onChange={(e) => handleSeek(Number(e.target.value))}
                  className="w-full accent-accent"
                />
              </label>

              <label className="flex items-center gap-2 text-xs text-secondary">
                <input
                  type="checkbox"
                  checked={muteCameraAudio}
                  onChange={(e) => setMuteCameraAudio(e.target.checked)}
                  className="rounded border-border-default bg-app text-accent focus:ring-focus-ring"
                />
                <span>Mute camera scratch audio</span>
              </label>
            </div>

            <SubCard>
              <div className="mb-2 flex items-center justify-between text-[11px] text-secondary">
                <span className="font-medium text-primary">Duration & Offset Alignment</span>
                <span className="tabular-nums text-muted">
                  Camera {formatDuration(videoDuration)} &middot; Master{' '}
                  {formatDuration(audioDuration)}
                </span>
              </div>
              <div className="space-y-2 text-[11px] tabular-nums">
                <div>
                  <div className="mb-1 flex justify-between text-muted">
                    <span>Camera Video Track</span>
                    <span>0.0s anchor</span>
                  </div>
                  <div className="relative h-3 w-full overflow-hidden rounded bg-app">
                    <div
                      className="absolute top-0 h-full rounded bg-sky-500/70"
                      style={{ left: `${camLeftPct}%`, width: `${camWidthPct}%` }}
                    />
                  </div>
                </div>
                <div>
                  <div className="mb-1 flex justify-between text-muted">
                    <span>Master Audio Track</span>
                    <span>{formatOffsetLabel(offsetMs)}</span>
                  </div>
                  <div className="relative h-3 w-full overflow-hidden rounded bg-app">
                    <div
                      className="absolute top-0 h-full rounded bg-emerald-500/75"
                      style={{ left: `${audioLeftPct}%`, width: `${audioWidthPct}%` }}
                    />
                  </div>
                </div>
              </div>
            </SubCard>
          </div>

          <div className="flex flex-col justify-between space-y-4 rounded-lg border border-border-default bg-panel-alt p-5 lg:col-span-5">
            <div className="space-y-4">
              <div className="flex items-center justify-between border-b border-border-subtle pb-3">
                <span className="text-xs font-medium text-secondary">Current Offset</span>
                <span className="font-mono text-base font-semibold text-primary tabular-nums">
                  {formatOffsetLabel(offsetMs)}
                </span>
              </div>

              <div>
                <FieldLabel htmlFor="sync-offset-ms-input">
                  Exact Offset (ms, ±120,000 ms)
                </FieldLabel>
                <TextInput
                  id="sync-offset-ms-input"
                  type="number"
                  min={MIN_OFFSET_MS}
                  max={MAX_OFFSET_MS}
                  step={10}
                  value={offsetMs}
                  onChange={(e) => {
                    const parsed = Number(e.target.value);
                    if (!Number.isNaN(parsed)) {
                      updateOffset(parsed);
                    }
                  }}
                  className="font-mono tabular-nums"
                />
              </div>

              <div>
                <label className="mb-1.5 block text-xs font-medium text-secondary">
                  Coarse adjustment (±30,000 ms)
                  <input
                    type="range"
                    min={-30000}
                    max={30000}
                    step={20}
                    value={Math.max(-30000, Math.min(30000, offsetMs))}
                    onChange={(e) => updateOffset(Number(e.target.value))}
                    className="mt-2 w-full accent-accent"
                  />
                </label>
              </div>

              <div>
                <p className="mb-2 text-xs font-medium text-secondary">Fine Nudge</p>
                <div className="grid grid-cols-5 gap-1.5">
                  <Button size="sm" variant="secondary" onClick={() => nudge(-100)}>
                    -100ms
                  </Button>
                  <Button size="sm" variant="secondary" onClick={() => nudge(-10)}>
                    -10ms
                  </Button>
                  <Button size="sm" variant="secondary" onClick={() => nudge(10)}>
                    +10ms
                  </Button>
                  <Button size="sm" variant="secondary" onClick={() => nudge(100)}>
                    +100ms
                  </Button>
                  <Button size="sm" variant="ghost" onClick={() => updateOffset(0)}>
                    <RotateCcw className="h-3 w-3" aria-hidden="true" />
                    Reset 0ms
                  </Button>
                </div>
              </div>

              <div className="rounded-md border border-border-subtle bg-panel p-3 text-xs leading-relaxed text-secondary">
                {offsetMs === 0
                  ? 'Master WAV and camera video start simultaneously at 0.00s.'
                  : offsetMs > 0
                    ? `Master WAV will be delayed by +${offsetMs} ms to match later audio arrival on camera.`
                    : `Final render will seek ${Math.abs(offsetMs)} ms into the Master WAV so audio starts earlier relative to video.`}
              </div>
            </div>

            <div className="flex items-center justify-between gap-3 border-t border-border-subtle pt-4">
              {savedNotice ? (
                <span className="text-xs font-medium text-emerald-400" role="status">
                  {savedNotice}
                </span>
              ) : (
                <span className="text-xs text-muted">Saved in SQLite project state</span>
              )}
              <Button variant="accent" onClick={() => void handleSave()} disabled={saving}>
                {saving ? 'Saving…' : 'Save Sync Offset'}
              </Button>
            </div>
          </div>
        </div>
      )}
    </Card>
  );
}

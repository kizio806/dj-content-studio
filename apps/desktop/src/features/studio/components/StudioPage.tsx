import { useNavigate } from '@tanstack/react-router';
import {
  ArrowLeft,
  ArrowRight,
  Check,
  Film,
  FolderOpen,
  Layers,
  ListMusic,
  Palette,
  SlidersHorizontal,
} from 'lucide-react';
import { useCallback } from 'react';
import { Breadcrumbs } from '../../../components/ui/Breadcrumbs';
import { Button } from '../../../components/ui/Button';
import { EmptyState } from '../../../components/ui/EmptyState';
import { StatusBadge } from '../../../components/ui/StatusBadge';
import { cn } from '../../../lib/utils';
import { MediaImportSection } from '../../media-import/components/MediaImportSection';
import { RenderExportSection } from '../../rendering/components/RenderExportSection';
import { SyncWorkspace } from '../../synchronization/components/SyncWorkspace';
import { TemplateSection } from '../../templates/components/TemplateSection';
import { TrackEditorSection } from '../../track-editor/components/TrackEditorSection';
import { useStudioStore, type WorkflowStage } from '../model/studioStore';

const STAGES: Array<{
  id: WorkflowStage;
  step: number;
  label: string;
  icon: typeof Film;
}> = [
  { id: 'media', step: 1, label: 'Media', icon: Film },
  { id: 'tracks', step: 2, label: 'Tracks', icon: ListMusic },
  { id: 'sync', step: 3, label: 'Sync', icon: SlidersHorizontal },
  { id: 'template', step: 4, label: 'Template', icon: Palette },
  { id: 'render', step: 5, label: 'Render & Export', icon: Layers },
];

export function StudioPage() {
  const navigate = useNavigate();
  const projects = useStudioStore((s) => s.projects);
  const activeProjectId = useStudioStore((s) => s.activeProjectId);
  const activeStage = useStudioStore((s) => s.activeStage);
  const dirtySections = useStudioStore((s) => s.dirtySections);
  const confirmedStagesByProject = useStudioStore((s) => s.confirmedStagesByProject);
  const themes = useStudioStore((s) => s.themes);
  const templateSpec = useStudioStore((s) => s.templateSpec);
  const mediaTools = useStudioStore((s) => s.mediaTools);
  const activeRenderJob = useStudioStore((s) => s.activeRenderJob);
  const renderJobs = useStudioStore((s) => s.renderJobs);

  const setActiveStage = useStudioStore((s) => s.setActiveStage);
  const setSectionDirty = useStudioStore((s) => s.setSectionDirty);
  const importCameraVideo = useStudioStore((s) => s.importCameraVideo);
  const importMasterAudio = useStudioStore((s) => s.importMasterAudio);
  const saveTracks = useStudioStore((s) => s.saveTracks);
  const importTrackArtwork = useStudioStore((s) => s.importTrackArtwork);
  const saveSyncOffset = useStudioStore((s) => s.saveSyncOffset);
  const updateTemplateSettings = useStudioStore((s) => s.updateTemplateSettings);
  const startRender = useStudioStore((s) => s.startRender);
  const cancelRender = useStudioStore((s) => s.cancelRender);
  const exportRender = useStudioStore((s) => s.exportRender);

  const handleTracksDirty = useCallback(
    (dirty: boolean) => setSectionDirty('tracks', dirty),
    [setSectionDirty],
  );
  const handleSyncDirty = useCallback(
    (dirty: boolean) => setSectionDirty('sync', dirty),
    [setSectionDirty],
  );

  const activeProject = projects.find((p) => p.id === activeProjectId) ?? null;

  if (!activeProject) {
    return (
      <EmptyState
        icon={FolderOpen}
        title="No project selected"
        description="Open an existing project or create a new DJ video workspace from the Projects library."
        action={
          <Button variant="accent" onClick={() => void navigate({ to: '/' })}>
            Go to Projects
          </Button>
        }
      />
    );
  }

  const stageIdx = STAGES.findIndex((s) => s.id === activeStage);
  const currentStageDef = STAGES[stageIdx] ?? STAGES[0]!;
  const prevStage = stageIdx > 0 ? STAGES[stageIdx - 1] : null;
  const nextStage = stageIdx >= 0 && stageIdx < STAGES.length - 1 ? STAGES[stageIdx + 1] : null;

  const track1 = activeProject.tracks.find((t) => t.slot === 1);
  const track2 = activeProject.tracks.find((t) => t.slot === 2);
  const hasCustomTrackMetadata = Boolean(
    track1?.artworkRelativePath ||
    track2?.artworkRelativePath ||
    (track1 && track1.title.trim() !== 'Track 1') ||
    (track2 && track2.title.trim() !== 'Track 2'),
  );
  const confirmedStages = confirmedStagesByProject[activeProject.id];

  const completedMap: Record<WorkflowStage, boolean> = {
    media: Boolean(activeProject.cameraVideo && activeProject.masterAudio),
    tracks: Boolean(
      confirmedStages?.tracks || hasCustomTrackMetadata || activeProject.latestRender,
    ),
    sync:
      activeProject.status === 'synced' ||
      activeProject.status === 'rendered' ||
      activeProject.sync.offsetMs !== 0,
    template: Boolean(
      confirmedStages?.template ||
      activeProject.status === 'rendered' ||
      activeProject.latestRender ||
      activeProject.themeId !== 'default',
    ),
    render: Boolean(activeProject.latestRender),
  };

  return (
    <div className="space-y-5">
      <div className="flex flex-wrap items-start justify-between gap-4 border-b border-border-subtle pb-4">
        <div className="min-w-0 space-y-1.5">
          <Breadcrumbs
            items={[
              { label: 'Projects', onClick: () => void navigate({ to: '/' }) },
              { label: activeProject.name },
              { label: currentStageDef.label },
            ]}
          />
          <div className="flex flex-wrap items-center gap-3">
            <h1 className="truncate text-xl font-semibold tracking-tight text-primary">
              {activeProject.name}
            </h1>
            <StatusBadge status={activeProject.status} />
          </div>
        </div>

        <Button variant="secondary" size="sm" onClick={() => void navigate({ to: '/' })}>
          <ArrowLeft className="h-3.5 w-3.5" aria-hidden="true" />
          All Projects
        </Button>
      </div>

      <nav aria-label="Project workflow stages" className="grid grid-cols-2 gap-2 sm:grid-cols-5">
        {STAGES.map((stage) => {
          const Icon = stage.icon;
          const active = stage.id === activeStage;
          const done = completedMap[stage.id];
          const isDirty =
            (stage.id === 'tracks' && Boolean(dirtySections.tracks)) ||
            (stage.id === 'sync' && Boolean(dirtySections.sync)) ||
            (stage.id === 'template' && Boolean(dirtySections.template));

          return (
            <button
              key={stage.id}
              type="button"
              aria-current={active ? 'step' : undefined}
              onClick={() => setActiveStage(stage.id)}
              className={cn(
                'flex items-center gap-2.5 rounded-md border px-3 py-2.5 text-left text-xs transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-focus-ring',
                active
                  ? 'border-accent bg-selected text-primary'
                  : 'border-border-default bg-panel text-secondary hover:bg-hover hover:text-primary',
              )}
            >
              <span
                className={cn(
                  'flex h-5 w-5 shrink-0 items-center justify-center rounded-full text-[11px] font-semibold',
                  active
                    ? 'bg-accent text-white'
                    : done
                      ? 'bg-emerald-950 text-emerald-300 border border-emerald-700/80'
                      : 'bg-elevated text-muted border border-border-default',
                )}
              >
                {done && !active ? <Check className="h-3 w-3" aria-hidden="true" /> : stage.step}
              </span>
              <span className="min-w-0 flex-1 truncate font-medium">{stage.label}</span>
              {isDirty ? (
                <span
                  aria-label="Unsaved changes"
                  className="h-2 w-2 shrink-0 rounded-full bg-amber-400"
                />
              ) : (
                <Icon className="h-3.5 w-3.5 shrink-0 text-muted" aria-hidden="true" />
              )}
            </button>
          );
        })}
      </nav>

      <div>
        {activeStage === 'media' && (
          <MediaImportSection
            key={activeProject.id}
            project={activeProject}
            onImportCamera={importCameraVideo}
            onImportMasterAudio={importMasterAudio}
          />
        )}

        {activeStage === 'tracks' && (
          <TrackEditorSection
            key={activeProject.id}
            project={activeProject}
            onSaveTracks={saveTracks}
            onImportArtwork={importTrackArtwork}
            onDirtyChange={handleTracksDirty}
          />
        )}

        {activeStage === 'sync' && (
          <SyncWorkspace
            key={activeProject.id}
            project={activeProject}
            onSaveOffset={saveSyncOffset}
            onDirtyChange={handleSyncDirty}
          />
        )}

        {activeStage === 'template' && (
          <TemplateSection
            key={activeProject.id}
            project={activeProject}
            themes={themes}
            templateSpec={templateSpec}
            onUpdateTemplate={updateTemplateSettings}
          />
        )}

        {activeStage === 'render' && (
          <RenderExportSection
            key={activeProject.id}
            project={activeProject}
            activeJob={activeRenderJob}
            renderHistory={renderJobs}
            ffmpegAvailable={Boolean(mediaTools?.ffmpegAvailable && mediaTools?.ffprobeAvailable)}
            onStartRender={startRender}
            onCancelRender={cancelRender}
            onExportRender={exportRender}
            onNavigateStage={setActiveStage}
          />
        )}
      </div>

      <div className="flex items-center justify-between border-t border-border-subtle pt-4">
        <div>
          {prevStage && (
            <Button variant="secondary" size="sm" onClick={() => setActiveStage(prevStage.id)}>
              <ArrowLeft className="h-3.5 w-3.5" aria-hidden="true" />
              Previous: {prevStage.label}
            </Button>
          )}
        </div>
        <div>
          {nextStage && (
            <Button variant="accent" size="sm" onClick={() => setActiveStage(nextStage.id)}>
              Next: {nextStage.label}
              <ArrowRight className="h-3.5 w-3.5" aria-hidden="true" />
            </Button>
          )}
        </div>
      </div>
    </div>
  );
}

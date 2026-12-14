import { beforeEach, describe, expect, it, vi } from 'vitest';
import type * as DesktopIpcModule from '../../../lib/desktop-ipc';
import { desktopApi, type ProjectDto, type RenderJobDto } from '../../../lib/desktop-ipc';
import { useStudioStore } from './studioStore';

vi.mock('../../../lib/desktop-ipc', async () => {
  const actual = await vi.importActual<typeof DesktopIpcModule>('../../../lib/desktop-ipc');
  return {
    ...actual,
    desktopApi: {
      listThemes: vi.fn(),
      listProjects: vi.fn(),
      listFolders: vi.fn().mockResolvedValue([]),
      createFolder: vi.fn(),
      renameFolder: vi.fn(),
      deleteFolder: vi.fn(),
      moveProjectToFolder: vi.fn(),
      getProject: vi.fn(),
      getTransitionTemplateSpec: vi.fn(),
      checkMediaTools: vi.fn(),
      getAppSettings: vi.fn(),
      getAppPaths: vi.fn(),
      listProjectRenderJobs: vi.fn(),
      createProject: vi.fn(),
      importCameraVideo: vi.fn(),
      importMasterAudio: vi.fn(),
      updateTracks: vi.fn(),
      importTrackArtwork: vi.fn(),
      updateSyncOffset: vi.fn(),
      updateTemplateSettings: vi.fn(),
      startRender: vi.fn(),
      cancelRender: vi.fn(),
      exportRenderOutput: vi.fn(),
      updateAppSettings: vi.fn(),
      onRenderProgress: vi.fn(async () => () => {}),
      onDragDropFiles: vi.fn(async () => () => {}),
    },
  };
});

const baseProject: ProjectDto = {
  id: '11111111-1111-4111-8111-111111111111',
  name: 'Club Set',
  folderId: null,
  status: 'draft',
  createdAt: '2026-12-11T10:00:00.000Z',
  updatedAt: '2026-12-11T10:00:00.000Z',
  cameraVideo: null,
  masterAudio: null,
  tracks: [
    { slot: 1, title: 'Track 1', artist: null, artworkRelativePath: null },
    { slot: 2, title: 'Track 2', artist: null, artworkRelativePath: null },
  ],
  sync: { offsetMs: 0, mode: 'manual', confidence: null, updatedAt: '2026-12-11T10:00:00.000Z' },
  templateId: 'transition',
  themeId: 'default',
  brandLabelOverride: null,
  latestRender: null,
};

const baseJob: RenderJobDto = {
  id: '22222222-2222-4222-8222-222222222222',
  projectId: baseProject.id,
  status: 'processing',
  progressPercent: 25,
  stage: 'rendering_video',
  templateId: 'transition',
  themeId: 'default',
  createdAt: '2026-12-11T10:01:00.000Z',
  updatedAt: '2026-12-11T10:01:00.000Z',
  errorMessage: null,
  output: null,
};

describe('studioStore', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    useStudioStore.setState({
      initialized: false,
      projects: [],
      folders: [],
      activeProjectId: null,
      themes: [],
      templateSpec: null,
      mediaTools: null,
      appSettings: null,
      appPaths: null,
      renderJobs: [],
      activeRenderJob: null,
      busyMessage: null,
      errorMessage: null,
    });
  });

  it('initializes projects, themes, settings, and handles empty or failing initialization', async () => {
    vi.mocked(desktopApi.listThemes).mockRejectedValueOnce(new Error('IPC Offline'));
    await useStudioStore.getState().initialize();
    expect(useStudioStore.getState().initialized).toBe(true);
    expect(useStudioStore.getState().errorMessage).toBe('IPC Offline');

    vi.mocked(desktopApi.listThemes).mockResolvedValue([]);
    vi.mocked(desktopApi.listProjects).mockResolvedValue([baseProject]);
    vi.mocked(desktopApi.listFolders).mockResolvedValue([]);
    vi.mocked(desktopApi.getTransitionTemplateSpec).mockResolvedValue({
      id: 'transition',
      name: 'Video Overlay',
      description: 'Full frame',
      width: 1080,
      height: 1920,
      fps: 30,
      headerHeight: 0,
      videoRegion: { x: 0, y: 0, width: 1080, height: 1920 },
      artworkSize: 220,
    });
    vi.mocked(desktopApi.checkMediaTools).mockResolvedValue({
      ffmpegAvailable: true,
      ffprobeAvailable: true,
      ffmpegVersion: 'n9.0.1',
      ffprobeVersion: 'n9.0.1',
      ffmpegPath: 'ffmpeg',
      ffprobePath: 'ffprobe',
      diagnosticMessage: null,
    });
    vi.mocked(desktopApi.getAppSettings).mockResolvedValue({
      ffmpegCustomPath: null,
      ffprobeCustomPath: null,
    });
    vi.mocked(desktopApi.getAppPaths).mockResolvedValue({
      dataRoot: '/data',
      themesDir: '/data/themes',
      databasePath: '/data/studio.sqlite3',
    });
    vi.mocked(desktopApi.listProjectRenderJobs).mockResolvedValue([
      { ...baseJob, status: 'completed', progressPercent: 100 },
    ]);

    await useStudioStore.getState().initialize();
    expect(useStudioStore.getState().activeRenderJob?.status).toBe('completed');
  });

  it('covers all project, sync, template, settings, and render error paths', async () => {
    vi.mocked(desktopApi.createProject).mockResolvedValue(baseProject);
    const created = await useStudioStore.getState().createProject({
      name: 'Club Set',
      themeId: 'default',
      templateId: 'transition',
      folderId: null,
    });
    expect(created?.id).toBe(baseProject.id);
    expect(useStudioStore.getState().activeStage).toBe('media');
    expect(useStudioStore.getState().toasts.at(-1)?.message).toBe('Created project "Club Set"');

    // Select project success & error
    vi.mocked(desktopApi.listProjectRenderJobs).mockResolvedValueOnce([baseJob]);
    await useStudioStore.getState().selectProject(baseProject.id);
    expect(useStudioStore.getState().activeRenderJob?.id).toBe(baseJob.id);

    vi.mocked(desktopApi.listProjectRenderJobs).mockRejectedValueOnce(new Error('DB err'));
    await useStudioStore.getState().selectProject(baseProject.id);
    expect(useStudioStore.getState().errorMessage).toBe('DB err');

    // Import camera / audio success (including busyMessage & toast assertions) + failure
    let resolveCam!: (p: ProjectDto) => void;
    vi.mocked(desktopApi.importCameraVideo).mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          resolveCam = resolve;
        }),
    );
    const camPromise = useStudioStore.getState().importCameraVideo(baseProject.id, '/cam.mp4');
    expect(useStudioStore.getState().busyMessage).toBe('Importing and inspecting camera video…');
    resolveCam({ ...baseProject, name: 'Cam OK' });
    expect(await camPromise).toBe(true);
    expect(useStudioStore.getState().busyMessage).toBeNull();
    expect(useStudioStore.getState().projects[0]?.name).toBe('Cam OK');
    expect(useStudioStore.getState().toasts.at(-1)?.message).toBe('Camera video imported');

    vi.mocked(desktopApi.importCameraVideo).mockRejectedValueOnce(new Error('Bad MP4'));
    expect(await useStudioStore.getState().importCameraVideo(baseProject.id, '/bad.mp4')).toBe(
      false,
    );
    expect(useStudioStore.getState().busyMessage).toBeNull();
    expect(useStudioStore.getState().errorMessage).toBe('Bad MP4');

    vi.mocked(desktopApi.importMasterAudio).mockResolvedValueOnce({
      ...baseProject,
      status: 'media_imported',
    });
    expect(await useStudioStore.getState().importMasterAudio(baseProject.id, '/ok.wav')).toBe(true);
    expect(useStudioStore.getState().projects[0]?.status).toBe('media_imported');
    expect(useStudioStore.getState().toasts.at(-1)?.message).toBe('Master audio WAV imported');

    vi.mocked(desktopApi.importMasterAudio).mockRejectedValueOnce(new Error('Bad WAV'));
    expect(await useStudioStore.getState().importMasterAudio(baseProject.id, '/bad.wav')).toBe(
      false,
    );
    expect(useStudioStore.getState().errorMessage).toBe('Bad WAV');

    // Tracks & artwork & sync & template
    useStudioStore.getState().setSectionDirty('tracks', true);
    vi.mocked(desktopApi.updateTracks).mockResolvedValueOnce(baseProject);
    expect(
      await useStudioStore.getState().saveTracks(baseProject.id, {
        tracks: [{ slot: 1, title: 'T1', artist: null }],
      }),
    ).toBe(true);
    expect(useStudioStore.getState().dirtySections.tracks).toBe(false);
    expect(useStudioStore.getState().toasts.at(-1)?.message).toBe('Track metadata saved');

    vi.mocked(desktopApi.updateTracks).mockRejectedValueOnce(new Error('Track err'));
    expect(
      await useStudioStore.getState().saveTracks(baseProject.id, {
        tracks: [{ slot: 1, title: 'T1', artist: null }],
      }),
    ).toBe(false);
    expect(useStudioStore.getState().errorMessage).toBe('Track err');

    vi.mocked(desktopApi.importTrackArtwork).mockResolvedValueOnce(baseProject);
    expect(await useStudioStore.getState().importTrackArtwork(baseProject.id, 2, '/art.png')).toBe(
      true,
    );
    expect(useStudioStore.getState().toasts.at(-1)?.message).toBe('Track 2 artwork updated');

    vi.mocked(desktopApi.importTrackArtwork).mockRejectedValueOnce(new Error('Art err'));
    expect(await useStudioStore.getState().importTrackArtwork(baseProject.id, 1, '/art.png')).toBe(
      false,
    );
    expect(useStudioStore.getState().errorMessage).toBe('Art err');

    useStudioStore.getState().setSectionDirty('sync', true);
    vi.mocked(desktopApi.updateSyncOffset).mockResolvedValueOnce(baseProject);
    expect(await useStudioStore.getState().saveSyncOffset(baseProject.id, 150)).toBe(true);
    expect(useStudioStore.getState().dirtySections.sync).toBe(false);
    expect(useStudioStore.getState().toasts.at(-1)?.message).toBe('Sync offset saved');

    vi.mocked(desktopApi.updateSyncOffset).mockRejectedValueOnce(new Error('Sync err'));
    await expect(
      useStudioStore.getState().saveSyncOffset(baseProject.id, 999999),
    ).rejects.toThrow();

    useStudioStore.getState().setSectionDirty('template', true);
    vi.mocked(desktopApi.updateTemplateSettings).mockResolvedValueOnce(baseProject);
    expect(
      await useStudioStore.getState().updateTemplateSettings(baseProject.id, {
        templateId: 'transition',
        themeId: 'default',
        brandLabelOverride: null,
        clearBrandOverride: true,
      }),
    ).toBe(true);
    expect(useStudioStore.getState().dirtySections.template).toBe(false);
    expect(useStudioStore.getState().toasts.at(-1)?.message).toBe('Template settings updated');

    vi.mocked(desktopApi.updateTemplateSettings).mockRejectedValueOnce(new Error('Tpl err'));
    expect(
      await useStudioStore.getState().updateTemplateSettings(baseProject.id, {
        templateId: 'transition',
        themeId: 'default',
        brandLabelOverride: null,
        clearBrandOverride: true,
      }),
    ).toBe(false);
    expect(useStudioStore.getState().errorMessage).toBe('Tpl err');

    // Render start/cancel/export/settings/legacy errors & events
    vi.mocked(desktopApi.startRender).mockRejectedValueOnce(new Error('Start err'));
    await useStudioStore.getState().startRender(baseProject.id);
    expect(useStudioStore.getState().errorMessage).toBe('Start err');

    vi.mocked(desktopApi.cancelRender).mockRejectedValueOnce(new Error('Cancel err'));
    await useStudioStore.getState().cancelRender(baseJob.id);
    expect(useStudioStore.getState().errorMessage).toBe('Cancel err');

    vi.mocked(desktopApi.checkMediaTools).mockResolvedValueOnce({
      ffmpegAvailable: false,
      ffprobeAvailable: false,
      ffmpegVersion: null,
      ffprobeVersion: null,
      ffmpegPath: 'ffmpeg',
      ffprobePath: 'ffprobe',
      diagnosticMessage: 'Missing',
    });
    await useStudioStore.getState().refreshMediaTools();
    expect(useStudioStore.getState().mediaTools?.ffmpegAvailable).toBe(false);

    vi.mocked(desktopApi.checkMediaTools).mockRejectedValueOnce(new Error('Tools err'));
    await useStudioStore.getState().refreshMediaTools();
    expect(useStudioStore.getState().errorMessage).toBe('Tools err');

    vi.mocked(desktopApi.updateAppSettings).mockResolvedValueOnce({
      ffmpegCustomPath: null,
      ffprobeCustomPath: null,
    });
    vi.mocked(desktopApi.checkMediaTools).mockResolvedValueOnce({
      ffmpegAvailable: true,
      ffprobeAvailable: true,
      ffmpegVersion: 'n9.0.1',
      ffprobeVersion: 'n9.0.1',
      ffmpegPath: 'ffmpeg',
      ffprobePath: 'ffprobe',
      diagnosticMessage: null,
    });
    await useStudioStore.getState().saveSettings({
      ffmpegCustomPath: null,
      ffprobeCustomPath: null,
    });

    vi.mocked(desktopApi.updateAppSettings).mockRejectedValueOnce(new Error('Save err'));
    await useStudioStore.getState().saveSettings({
      ffmpegCustomPath: null,
      ffprobeCustomPath: null,
    });
    expect(useStudioStore.getState().errorMessage).toBe('Save err');

    // Ignore events for inactive projects & handle terminal event for active project
    await useStudioStore.getState().handleRenderEvent({
      jobId: 'other',
      projectId: 'other',
      status: 'processing',
      progressPercent: 10,
      stage: 'processing',
      errorMessage: null,
    });

    vi.mocked(desktopApi.startRender).mockResolvedValueOnce(baseJob);
    await useStudioStore.getState().startRender(baseProject.id);
    // Add second unrelated job to test map non-matching branch + event updating one of multiple jobs
    useStudioStore.setState((s) => ({
      renderJobs: [...s.renderJobs, { ...baseJob, id: 'other-job-id', status: 'cancelled' }],
    }));

    vi.mocked(desktopApi.getProject).mockResolvedValueOnce({
      ...baseProject,
      status: 'rendered',
    });
    vi.mocked(desktopApi.listProjectRenderJobs).mockResolvedValueOnce([
      { ...baseJob, status: 'completed', progressPercent: 100 },
    ]);
    await useStudioStore.getState().handleRenderEvent({
      jobId: baseJob.id,
      projectId: baseProject.id,
      status: 'completed',
      progressPercent: 100,
      stage: 'completed',
      errorMessage: null,
    });
    expect(useStudioStore.getState().projects[0]?.status).toBe('rendered');

    // Update activeRenderJob matching & non-matching id branch
    await useStudioStore.getState().handleRenderEvent({
      jobId: 'other-job-id',
      projectId: baseProject.id,
      status: 'processing',
      progressPercent: 15,
      stage: 'processing',
      errorMessage: null,
    });
    expect(useStudioStore.getState().activeRenderJob?.id).toBe(baseJob.id);

    vi.mocked(desktopApi.getProject).mockRejectedValueOnce(new Error('Transient'));
    await useStudioStore.getState().handleRenderEvent({
      jobId: baseJob.id,
      projectId: baseProject.id,
      status: 'failed',
      progressPercent: 40,
      stage: 'failed',
      errorMessage: 'Boom',
    });
    expect(useStudioStore.getState().activeRenderJob?.errorMessage).toBe('Boom');
    expect(useStudioStore.getState().errorMessage).toBe('Transient');

    // Also test handleRenderEvent when activeRenderJob is initially null
    useStudioStore.setState({ activeRenderJob: null });
    await useStudioStore.getState().handleRenderEvent({
      jobId: baseJob.id,
      projectId: baseProject.id,
      status: 'processing',
      progressPercent: 50,
      stage: 'rendering_video',
      errorMessage: null,
    });
    expect(useStudioStore.getState().activeRenderJob).toBeNull();

    vi.mocked(desktopApi.createProject).mockRejectedValueOnce(new Error('Create err'));
    const failedCreate = await useStudioStore.getState().createProject({
      name: 'Fail',
      themeId: 'default',
      templateId: 'transition',
      folderId: null,
    });
    expect(failedCreate).toBeNull();
    expect(useStudioStore.getState().errorMessage).toBe('Create err');
    useStudioStore.getState().clearError();
    expect(useStudioStore.getState().errorMessage).toBeNull();

    // Workspace navigation, dirty section tracking (idempotent), and toast ring-buffer notifications
    useStudioStore.getState().setActiveStage('sync');
    expect(useStudioStore.getState().activeStage).toBe('sync');
    useStudioStore.getState().setSectionDirty('tracks', true);
    const dirtyBefore = useStudioStore.getState().dirtySections;
    useStudioStore.getState().setSectionDirty('tracks', true);
    expect(useStudioStore.getState().dirtySections).toBe(dirtyBefore);
    expect(useStudioStore.getState().dirtySections.tracks).toBe(true);
    useStudioStore.getState().clearActiveProject();
    expect(useStudioStore.getState().activeProjectId).toBeNull();
    expect(useStudioStore.getState().dirtySections).toEqual({});

    // Export render success & error + saveSettings return booleans
    vi.mocked(desktopApi.exportRenderOutput).mockResolvedValueOnce('/tmp/export.mp4');
    expect(await useStudioStore.getState().exportRender(baseProject.id, '/tmp/export.mp4')).toBe(
      '/tmp/export.mp4',
    );
    expect(useStudioStore.getState().toasts.at(-1)?.message).toBe('MP4 exported successfully');
    expect(useStudioStore.getState().busyMessage).toBeNull();

    vi.mocked(desktopApi.exportRenderOutput).mockRejectedValueOnce(new Error('Disk full'));
    expect(
      await useStudioStore.getState().exportRender(baseProject.id, '/tmp/export.mp4'),
    ).toBeNull();
    expect(useStudioStore.getState().errorMessage).toBe('Disk full');
    expect(useStudioStore.getState().busyMessage).toBeNull();

    vi.mocked(desktopApi.updateAppSettings).mockResolvedValueOnce({
      ffmpegCustomPath: null,
      ffprobeCustomPath: null,
    });
    vi.mocked(desktopApi.checkMediaTools).mockResolvedValueOnce({
      ffmpegAvailable: true,
      ffprobeAvailable: true,
      ffmpegVersion: '9.0',
      ffprobeVersion: '9.0',
      ffmpegPath: 'ffmpeg',
      ffprobePath: 'ffprobe',
      diagnosticMessage: null,
    });
    expect(
      await useStudioStore.getState().saveSettings({
        ffmpegCustomPath: null,
        ffprobeCustomPath: null,
      }),
    ).toBe(true);
    expect(useStudioStore.getState().toasts.at(-1)?.message).toBe('Settings saved');

    // Creating a second distinct project prepends rather than replacing the existing one
    const secondProject = {
      ...baseProject,
      id: '33333333-3333-4333-8333-333333333333',
      name: 'Encore',
    };
    vi.mocked(desktopApi.createProject).mockResolvedValueOnce(secondProject);
    await useStudioStore.getState().createProject({
      name: 'Encore',
      themeId: 'default',
      templateId: 'transition',
      folderId: null,
    });
    expect(useStudioStore.getState().projects.map((p) => p.id)).toContain(baseProject.id);
    expect(useStudioStore.getState().projects[0]?.id).toBe(secondProject.id);

    useStudioStore.setState({ toasts: [] });
    useStudioStore.getState().pushToast('Default tone');
    expect(useStudioStore.getState().toasts[0]?.tone).toBe('success');
    for (let i = 1; i <= 5; i += 1) {
      useStudioStore.getState().pushToast(`Msg ${i}`, 'info');
    }
    expect(useStudioStore.getState().toasts).toHaveLength(4);
    expect(useStudioStore.getState().toasts[0]?.message).toBe('Msg 2');
    const toastId = useStudioStore.getState().toasts[0]?.id ?? '';
    expect(toastId).toBeTruthy();
    useStudioStore.getState().dismissToast(toastId);
    expect(useStudioStore.getState().toasts).toHaveLength(3);
  });

  it('prevents stale async IPC responses from corrupting state after project switches', async () => {
    const projectB = {
      ...baseProject,
      id: 'bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb',
      name: 'Project B',
    };
    const jobA: RenderJobDto = {
      ...baseJob,
      id: 'job-a',
      projectId: baseProject.id,
      status: 'processing',
    };
    const jobB: RenderJobDto = {
      ...baseJob,
      id: 'job-b',
      projectId: projectB.id,
      status: 'completed',
      progressPercent: 100,
    };

    useStudioStore.setState({
      projects: [baseProject, projectB],
      activeProjectId: baseProject.id,
      renderJobs: [jobA],
      activeRenderJob: jobA,
    });

    // Race 1: slow selectProject(A) resolves AFTER selectProject(B)
    let resolveJobsA!: (jobs: RenderJobDto[]) => void;
    vi.mocked(desktopApi.listProjectRenderJobs)
      .mockImplementationOnce(
        () =>
          new Promise((resolve) => {
            resolveJobsA = resolve;
          }),
      )
      .mockResolvedValueOnce([jobB]);

    const selectA = useStudioStore.getState().selectProject(baseProject.id);
    const selectB = useStudioStore.getState().selectProject(projectB.id);
    await selectB;
    resolveJobsA([jobA]);
    await selectA;

    expect(useStudioStore.getState().activeProjectId).toBe(projectB.id);
    expect(useStudioStore.getState().renderJobs).toEqual([jobB]);
    expect(useStudioStore.getState().activeRenderJob?.id).toBe('job-b');

    // Race 2: slow selectProject(A) rejects AFTER switching to B -> does not overwrite error state
    let rejectJobsA!: (err: Error) => void;
    vi.mocked(desktopApi.listProjectRenderJobs)
      .mockImplementationOnce(
        () =>
          new Promise((_, reject) => {
            rejectJobsA = reject;
          }),
      )
      .mockResolvedValueOnce([jobB]);

    const failSelectA = useStudioStore.getState().selectProject(baseProject.id);
    await useStudioStore.getState().selectProject(projectB.id);
    rejectJobsA(new Error('Late error A'));
    await failSelectA;
    expect(useStudioStore.getState().errorMessage).toBeNull();

    // Race 3: startRender / cancelRender for Project A finishes while Project B is active
    let resolveStartA!: (job: RenderJobDto) => void;
    vi.mocked(desktopApi.startRender).mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          resolveStartA = resolve;
        }),
    );
    const startA = useStudioStore.getState().startRender(baseProject.id);
    resolveStartA(jobA);
    await startA;
    expect(useStudioStore.getState().activeRenderJob?.id).toBe('job-b');

    let resolveCancelA!: (job: RenderJobDto) => void;
    vi.mocked(desktopApi.cancelRender).mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          resolveCancelA = resolve;
        }),
    );
    const cancelA = useStudioStore.getState().cancelRender('job-a');
    resolveCancelA({ ...jobA, status: 'cancelled' });
    await cancelA;
    expect(useStudioStore.getState().activeRenderJob?.id).toBe('job-b');

    // Race 4: terminal handleRenderEvent fetches finish AFTER user switches to Project B
    vi.mocked(desktopApi.listProjectRenderJobs).mockResolvedValueOnce([jobA]);
    await useStudioStore.getState().selectProject(baseProject.id);
    let resolveRefreshProjectA!: (p: ProjectDto) => void;
    vi.mocked(desktopApi.getProject).mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          resolveRefreshProjectA = resolve;
        }),
    );
    vi.mocked(desktopApi.listProjectRenderJobs).mockResolvedValueOnce([jobA]);

    const eventPromise = useStudioStore.getState().handleRenderEvent({
      jobId: 'job-a',
      projectId: baseProject.id,
      status: 'completed',
      progressPercent: 100,
      stage: 'completed',
      errorMessage: null,
    });
    vi.mocked(desktopApi.listProjectRenderJobs).mockResolvedValueOnce([jobB]);
    await useStudioStore.getState().selectProject(projectB.id);
    resolveRefreshProjectA({ ...baseProject, status: 'rendered' });
    await eventPromise;

    expect(useStudioStore.getState().activeRenderJob?.id).toBe('job-b');
    expect(useStudioStore.getState().projects.find((p) => p.id === baseProject.id)?.status).toBe(
      'rendered',
    );
  });

  it('manages project folders (create, rename, move, delete) and propagates errors safely', async () => {
    const f1 = {
      id: 'f1',
      name: 'Techno',
      createdAt: '2026-12-11T10:00:00.000Z',
      updatedAt: '2026-12-11T10:00:00.000Z',
    };
    useStudioStore.setState({ projects: [baseProject], folders: [] });

    vi.mocked(desktopApi.createFolder).mockResolvedValueOnce(f1);
    expect(await useStudioStore.getState().createFolder('Techno')).toEqual(f1);
    expect(useStudioStore.getState().folders).toHaveLength(1);

    vi.mocked(desktopApi.createFolder).mockRejectedValueOnce(new Error('Dup folder'));
    expect(await useStudioStore.getState().createFolder('Techno')).toBeNull();
    expect(useStudioStore.getState().errorMessage).toBe('Dup folder');

    vi.mocked(desktopApi.renameFolder).mockResolvedValueOnce({ ...f1, name: 'Afterhours' });
    expect(await useStudioStore.getState().renameFolder('f1', 'Afterhours')).toBe(true);
    expect(useStudioStore.getState().folders[0]?.name).toBe('Afterhours');

    vi.mocked(desktopApi.renameFolder).mockRejectedValueOnce(new Error('Rename failed'));
    expect(await useStudioStore.getState().renameFolder('f1', 'Bad')).toBe(false);
    expect(useStudioStore.getState().errorMessage).toBe('Rename failed');

    vi.mocked(desktopApi.moveProjectToFolder).mockResolvedValueOnce({
      ...baseProject,
      folderId: 'f1',
    });
    expect(await useStudioStore.getState().moveProjectToFolder(baseProject.id, 'f1')).toBe(true);
    expect(useStudioStore.getState().projects[0]?.folderId).toBe('f1');

    vi.mocked(desktopApi.moveProjectToFolder).mockResolvedValueOnce({
      ...baseProject,
      folderId: null,
    });
    expect(await useStudioStore.getState().moveProjectToFolder(baseProject.id, null)).toBe(true);
    expect(useStudioStore.getState().projects[0]?.folderId).toBeNull();

    useStudioStore.setState((s) => ({
      projects: s.projects.map((p) => ({ ...p, folderId: 'f1' })),
    }));
    vi.mocked(desktopApi.deleteFolder).mockRejectedValueOnce(new Error('Delete err'));
    expect(await useStudioStore.getState().deleteFolder('f1')).toBe(false);

    vi.mocked(desktopApi.deleteFolder).mockResolvedValueOnce(undefined);
    expect(await useStudioStore.getState().deleteFolder('f1')).toBe(true);
    expect(useStudioStore.getState().folders).toHaveLength(0);
    expect(useStudioStore.getState().projects[0]?.folderId).toBeNull();
  });

  it('auto-dismisses toast notifications after timeout so they never accumulate over UI actions', () => {
    vi.useFakeTimers();
    try {
      useStudioStore.setState({ toasts: [] });
      useStudioStore.getState().pushToast('Auto-closing toast');
      expect(useStudioStore.getState().toasts).toHaveLength(1);
      vi.advanceTimersByTime(4100);
      expect(useStudioStore.getState().toasts).toHaveLength(0);
    } finally {
      vi.useRealTimers();
    }
  });
});

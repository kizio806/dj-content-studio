import { createMemoryHistory } from '@tanstack/react-router';
import { fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { useStudioStore } from '../features/studio/model/studioStore';
import type * as DesktopIpcModule from '../lib/desktop-ipc';
import { desktopApi, type ProjectDto, type RenderJobDto } from '../lib/desktop-ipc';
import { App } from './App';
import { createDesktopRouter } from './router';

let dragHandler:
  ((event: { type: 'enter' | 'over' | 'drop' | 'leave'; paths?: string[] }) => void) | null = null;

vi.mock('../lib/desktop-ipc', async () => {
  const actual = await vi.importActual<typeof DesktopIpcModule>('../lib/desktop-ipc');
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
      readRekordboxCollection: vi.fn(),
      updateSyncOffset: vi.fn(),
      updateTemplateSettings: vi.fn(),
      startRender: vi.fn(),
      cancelRender: vi.fn(),
      exportRenderOutput: vi.fn(),
      updateAppSettings: vi.fn(),
      onRenderProgress: vi.fn(async () => () => {}),
      onDragDropFiles: vi.fn(async (handler) => {
        dragHandler = handler;
        return () => {
          dragHandler = null;
        };
      }),
      pickCameraVideo: vi.fn(),
      pickMasterAudio: vi.fn(),
      pickArtworkImage: vi.fn(),
      pickRekordboxXml: vi.fn(),
      pickExportDestination: vi.fn(),
    },
  };
});

const defaultTheme = {
  id: 'default',
  name: 'Studio Default',
  brandLabel: 'DJ STUDIO',
  palette: {
    background: '#0E0F12',
    surface: '#181A20',
    textPrimary: '#F4F4F6',
    textSecondary: '#A1A7B3',
    accent: '#E5E7EB',
    border: '#2A2E38',
  },
  typography: { fontFamily: 'Inter, sans-serif', titleWeight: 700, labelWeight: 500 },
};

const altTheme = {
  ...defaultTheme,
  id: 'alt-club',
  name: 'Club Contrast',
  brandLabel: 'ALT CLUB',
};

const sampleProject: ProjectDto = {
  id: '11111111-1111-4111-8111-111111111111',
  name: 'Club Night',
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

const importedProject: ProjectDto = {
  ...sampleProject,
  status: 'media_imported',
  cameraVideo: {
    originalFilename: 'camera.mp4',
    storedRelativePath: 'source/camera.mp4',
    mimeType: 'video/mp4',
    fileSizeBytes: 5000,
    importedAt: '2026-12-11T10:01:00.000Z',
    metadata: {
      durationSeconds: 10,
      width: 1920,
      height: 1080,
      fps: 30,
      codec: 'h264',
      pixelFormat: 'yuv420p',
      hasAudio: true,
      fileSizeBytes: 5000,
    },
  },
  masterAudio: {
    originalFilename: 'master.wav',
    storedRelativePath: 'source/master.wav',
    mimeType: 'audio/wav',
    fileSizeBytes: 9000,
    importedAt: '2026-12-11T10:02:00.000Z',
    metadata: {
      durationSeconds: 14,
      sampleRate: 48000,
      channels: 2,
      codec: 'pcm_s16le',
      bitRate: 1536000,
      fileSizeBytes: 9000,
    },
  },
};

describe('Desktop App UI integration workflow', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    dragHandler = null;
    useStudioStore.setState({
      initialized: false,
      projects: [],
      folders: [],
      activeProjectId: null,
      activeStage: 'media',
      dirtySections: {},
      themes: [],
      templateSpec: null,
      mediaTools: null,
      appSettings: null,
      appPaths: null,
      renderJobs: [],
      activeRenderJob: null,
      busyMessage: null,
      errorMessage: null,
      toasts: [],
    });

    vi.mocked(desktopApi.listThemes).mockResolvedValue([defaultTheme, altTheme]);
    vi.mocked(desktopApi.listProjects).mockResolvedValue([]);
    vi.mocked(desktopApi.listFolders).mockResolvedValue([]);
    vi.mocked(desktopApi.getTransitionTemplateSpec).mockResolvedValue({
      id: 'transition',
      name: 'Video Overlay',
      description: 'Full-frame 9:16',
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
    vi.mocked(desktopApi.listProjectRenderJobs).mockResolvedValue([]);
  });

  it('completes full desktop production workflow across Dashboard, 5 studio stages, and Settings', async () => {
    const router = createDesktopRouter(createMemoryHistory({ initialEntries: ['/'] }));
    render(<App router={router} />);

    // Empty Dashboard state
    await expect(
      screen.findByText(/No projects in your studio library yet/i),
    ).resolves.toBeInTheDocument();

    // Open Create Project Modal -> blank name validation -> create valid project
    fireEvent.click(screen.getByRole('button', { name: /Create Your First Project/i }));
    fireEvent.click(screen.getByRole('button', { name: 'Create Project' }));
    await expect(screen.findByText('Project name is required')).resolves.toBeInTheDocument();

    vi.mocked(desktopApi.createProject).mockResolvedValueOnce(sampleProject);
    fireEvent.change(screen.getByLabelText('Project name'), { target: { value: 'Club Night' } });
    fireEvent.click(screen.getByRole('button', { name: 'Create Project' }));

    // Opens Stage 1 (Media) in /project
    await expect(screen.findByText('1. Source Media Import')).resolves.toBeInTheDocument();

    // Drag and drop events (unsupported + leave + over + valid video + valid wav)
    dragHandler?.({ type: 'enter', paths: ['/tmp/bad.txt'] });
    dragHandler?.({ type: 'over' });
    dragHandler?.({ type: 'drop', paths: ['/tmp/bad.txt'] });
    await expect(screen.findByText(/Unsupported dropped file/i)).resolves.toBeInTheDocument();
    dragHandler?.({ type: 'leave' });

    vi.mocked(desktopApi.importCameraVideo).mockResolvedValueOnce({
      ...importedProject,
      masterAudio: null,
      status: 'draft',
    });
    dragHandler?.({ type: 'drop', paths: ['/tmp/dropped.mov'] });
    await expect(screen.findByText('1920×1080')).resolves.toBeInTheDocument();

    vi.mocked(desktopApi.importCameraVideo).mockResolvedValueOnce({
      ...importedProject,
      masterAudio: null,
      status: 'draft',
    });
    dragHandler?.({ type: 'drop', paths: ['/tmp/dropped.mp4'] });

    vi.mocked(desktopApi.importMasterAudio).mockResolvedValueOnce(importedProject);
    dragHandler?.({ type: 'drop', paths: ['/tmp/dropped.wav'] });
    await expect(screen.findByText('48000 Hz')).resolves.toBeInTheDocument();

    // Native pickers (cancelled & master WAV import + duration delta hint)
    vi.mocked(desktopApi.pickCameraVideo).mockResolvedValueOnce(null);
    fireEvent.click(screen.getByRole('button', { name: 'Replace Video' }));
    vi.mocked(desktopApi.pickMasterAudio).mockResolvedValueOnce(null);
    fireEvent.click(screen.getByRole('button', { name: 'Replace WAV' }));

    vi.mocked(desktopApi.pickMasterAudio).mockResolvedValueOnce('/user/master.wav');
    vi.mocked(desktopApi.importMasterAudio).mockResolvedValueOnce(importedProject);
    fireEvent.click(screen.getByRole('button', { name: 'Replace WAV' }));
    await expect(screen.findByText('48000 Hz')).resolves.toBeInTheDocument();
    expect(screen.getByText(/differ by 4.0s/i)).toBeInTheDocument();

    // Advance to Stage 2 (Tracks) via Next button
    fireEvent.click(screen.getByRole('button', { name: /Next: Tracks/i }));
    await expect(screen.findByText('2. Track Titles & Artwork')).resolves.toBeInTheDocument();

    vi.mocked(desktopApi.pickRekordboxXml).mockResolvedValueOnce(null);
    fireEvent.click(screen.getByRole('button', { name: /Load Rekordbox XML/i }));
    vi.mocked(desktopApi.pickArtworkImage).mockResolvedValueOnce(null);
    fireEvent.click(screen.getAllByRole('button', { name: /Select Artwork/i })[0]!);

    fireEvent.change(screen.getByLabelText('Track 1 Title'), { target: { value: '' } });
    fireEvent.change(screen.getByLabelText('Track 2 Title'), { target: { value: '' } });
    fireEvent.click(screen.getByRole('button', { name: 'Save Tracks' }));
    await expect(screen.findByText('Track 1 title is required')).resolves.toBeInTheDocument();
    await expect(screen.findByText('Track 2 title is required')).resolves.toBeInTheDocument();

    // Read-only Rekordbox XML assist (error, load, filter, apply, close)
    vi.mocked(desktopApi.pickRekordboxXml).mockResolvedValueOnce('/user/bad.xml');
    vi.mocked(desktopApi.readRekordboxCollection).mockRejectedValueOnce(new Error('Invalid XML'));
    fireEvent.click(screen.getByRole('button', { name: /Load Rekordbox XML/i }));
    await expect(screen.findByText('Invalid XML')).resolves.toBeInTheDocument();

    vi.mocked(desktopApi.pickRekordboxXml).mockResolvedValueOnce('/user/rb.xml');
    vi.mocked(desktopApi.readRekordboxCollection).mockResolvedValueOnce([
      {
        trackId: '1',
        title: 'RB Opening',
        artist: 'DJ R',
        album: null,
        genre: null,
        bpm: '128',
        durationSeconds: 200,
      },
      {
        trackId: '2',
        title: 'Other Track',
        artist: null,
        album: null,
        genre: null,
        bpm: '130',
        durationSeconds: 180,
      },
    ]);
    fireEvent.click(screen.getByRole('button', { name: /Load Rekordbox XML/i }));
    await expect(screen.findByText('RB Opening')).resolves.toBeInTheDocument();
    fireEvent.change(screen.getByLabelText('Filter Rekordbox tracks'), { target: { value: 'RB' } });
    expect(screen.queryByText('Other Track')).not.toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'Use as Track 1' }));
    fireEvent.click(screen.getByRole('button', { name: 'Use as Track 2' }));
    fireEvent.click(screen.getByRole('button', { name: 'Close list' }));

    vi.mocked(desktopApi.updateTracks).mockResolvedValueOnce({
      ...importedProject,
      tracks: [
        { slot: 1, title: 'RB Opening', artist: 'DJ R', artworkRelativePath: null },
        { slot: 2, title: 'RB Opening', artist: 'DJ R', artworkRelativePath: null },
      ],
    });
    fireEvent.click(screen.getByRole('button', { name: 'Save Tracks' }));
    await waitFor(() => {
      expect(desktopApi.updateTracks).toHaveBeenCalled();
    });

    vi.mocked(desktopApi.pickArtworkImage).mockResolvedValueOnce('/user/cover1.png');
    vi.mocked(desktopApi.importTrackArtwork).mockResolvedValueOnce({
      ...importedProject,
      tracks: [
        { slot: 1, title: 'RB Opening', artist: 'DJ R', artworkRelativePath: 'assets/track-1.png' },
        { slot: 2, title: 'RB Opening', artist: 'DJ R', artworkRelativePath: null },
      ],
    });
    fireEvent.click(screen.getAllByRole('button', { name: /Select Artwork/i })[0]!);
    await expect(screen.findByText('440×440 PNG normalized')).resolves.toBeInTheDocument();

    vi.mocked(desktopApi.pickArtworkImage).mockResolvedValueOnce('/user/cover2.png');
    vi.mocked(desktopApi.importTrackArtwork).mockResolvedValueOnce({
      ...importedProject,
      tracks: [
        { slot: 1, title: 'RB Opening', artist: 'DJ R', artworkRelativePath: 'assets/track-1.png' },
        { slot: 2, title: 'RB Opening', artist: 'DJ R', artworkRelativePath: 'assets/track-2.png' },
      ],
    });
    fireEvent.click(screen.getByRole('button', { name: /Select Artwork/i }));
    await waitFor(() => {
      expect(screen.getAllByText('440×440 PNG normalized')).toHaveLength(2);
    });

    fireEvent.click(screen.getByRole('button', { name: /Next: Sync/i }));
    await expect(
      screen.findByText('3. Audio & Video Synchronization'),
    ).resolves.toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: /Previous: Tracks/i }));
    await expect(screen.findByText('2. Track Titles & Artwork')).resolves.toBeInTheDocument();
    fireEvent.click(
      within(screen.getByLabelText('Project workflow stages')).getByRole('button', {
        name: /Sync/i,
      }),
    );

    fireEvent.click(screen.getByRole('button', { name: /Next: Template/i }));
    await expect(
      screen.findByText('4. Video Overlay Style & Preview'),
    ).resolves.toBeInTheDocument();

    vi.mocked(desktopApi.updateTemplateSettings).mockResolvedValue({
      ...importedProject,
      themeId: 'alt-club',
      brandLabelOverride: null,
    });
    fireEvent.click(screen.getByRole('button', { name: /Club Contrast/i }));
    fireEvent.change(screen.getByLabelText('Overlay Palette', { selector: '#theme-select' }), {
      target: { value: 'default' },
    });
    await waitFor(() => {
      expect(desktopApi.updateTemplateSettings).toHaveBeenCalled();
    });

    // Stage 5 (Render & Export)
    fireEvent.click(screen.getByRole('button', { name: /Next: Render & Export/i }));
    await expect(screen.findByText('5. Render, Preview & Export')).resolves.toBeInTheDocument();

    const runningJob: RenderJobDto = {
      id: '33333333-3333-4333-8333-333333333333',
      projectId: importedProject.id,
      status: 'processing',
      progressPercent: 30,
      stage: 'rendering_video',
      templateId: 'transition',
      themeId: 'default',
      createdAt: '2026-12-11T10:03:00.000Z',
      updatedAt: '2026-12-11T10:03:00.000Z',
      errorMessage: null,
      output: null,
    };
    vi.mocked(desktopApi.startRender).mockResolvedValueOnce(runningJob);
    fireEvent.click(screen.getByRole('button', { name: 'Render MP4' }));
    await expect(
      screen.findByRole('button', { name: 'Cancel Render' }),
    ).resolves.toBeInTheDocument();

    vi.mocked(desktopApi.cancelRender).mockResolvedValueOnce({
      ...runningJob,
      status: 'cancelled',
      stage: 'cancelled',
    });
    fireEvent.click(screen.getByRole('button', { name: 'Cancel Render' }));
    await waitFor(() => {
      expect(desktopApi.cancelRender).toHaveBeenCalledWith(runningJob.id);
    });

    // Completed render preview & export flow
    useStudioStore.setState((s) => ({
      projects: s.projects.map((p) =>
        p.id === importedProject.id
          ? {
              ...p,
              status: 'rendered',
              latestRender: {
                relativePath: 'renders/final.mp4',
                renderedAt: '2026-12-11T10:05:00.000Z',
                fileSizeBytes: 123456,
                video: {
                  durationSeconds: 10,
                  width: 1080,
                  height: 1920,
                  fps: 30,
                  codec: 'h264',
                  pixelFormat: 'yuv420p',
                  hasAudio: true,
                  fileSizeBytes: 123456,
                },
              },
            }
          : p,
      ),
    }));

    vi.mocked(desktopApi.pickExportDestination).mockResolvedValueOnce('/user/exports/fail.mp4');
    vi.mocked(desktopApi.exportRenderOutput).mockRejectedValueOnce(new Error('Disk full'));
    fireEvent.click(await screen.findByRole('button', { name: 'Export MP4' }));
    await expect(screen.findByText('Disk full')).resolves.toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Dismiss' }));

    vi.mocked(desktopApi.pickExportDestination).mockResolvedValueOnce(null);
    fireEvent.click(await screen.findByRole('button', { name: 'Export MP4' }));

    vi.mocked(desktopApi.pickExportDestination).mockResolvedValueOnce('/user/exports/club.mp4');
    vi.mocked(desktopApi.exportRenderOutput).mockResolvedValueOnce('/user/exports/club.mp4');
    fireEvent.click(await screen.findByRole('button', { name: 'Export MP4' }));
    await expect(screen.findByText('/user/exports/club.mp4')).resolves.toBeInTheDocument();

    const listener = vi.mocked(desktopApi.onRenderProgress).mock.calls[0]?.[0];
    listener?.({
      jobId: runningJob.id,
      projectId: importedProject.id,
      status: 'processing',
      progressPercent: 75,
      stage: 'rendering_video',
      errorMessage: null,
    });

    // Navigate back to Projects Dashboard and test search/filter + unsaved-changes guard
    useStudioStore.setState((s) => ({
      projects: [
        ...s.projects.map((p) =>
          p.id === importedProject.id
            ? {
                ...p,
                tracks: [
                  {
                    slot: 1,
                    title: 'RB Opening',
                    artist: 'DJ R',
                    artworkRelativePath: 'assets/track-1.png',
                  },
                  { slot: 2, title: 'Track 2', artist: null, artworkRelativePath: null },
                ],
              }
            : p,
        ),
        { ...sampleProject, id: 'other-project-id', name: 'Afterhours Warmup', status: 'draft' },
      ],
      dirtySections: { tracks: true },
    }));
    fireEvent.click(screen.getByRole('button', { name: 'All Projects' }));
    await expect(screen.findByRole('heading', { name: 'Projects' })).resolves.toBeInTheDocument();

    // Open and validate duplicate project name rejection + cancel New Project dialog on Dashboard
    fireEvent.click(screen.getByRole('button', { name: 'New Project' }));
    fireEvent.change(screen.getByLabelText('Project name'), {
      target: { value: '  club night  ' },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Create Project' }));
    await expect(
      screen.findByText(/A project with this name already exists/i),
    ).resolves.toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
    expect(screen.queryByText('New DJ Video Project')).not.toBeInTheDocument();

    // Folder creation, rename, filter, project move, and delete leaving projects intact
    vi.mocked(desktopApi.createFolder).mockResolvedValueOnce({
      id: 'folder-1',
      name: 'Weekend Sets',
      createdAt: '2026-12-11T10:00:00.000Z',
      updatedAt: '2026-12-11T10:00:00.000Z',
    });
    fireEvent.click(screen.getByRole('button', { name: 'New Folder' }));
    fireEvent.click(screen.getByRole('button', { name: 'Create Folder' }));
    expect(screen.getByText('Folder name is required')).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText('Folder name'), { target: { value: 'F'.repeat(61) } });
    fireEvent.click(screen.getByRole('button', { name: 'Create Folder' }));
    expect(screen.getByText('Folder name must be 60 characters or fewer')).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText('Folder name'), { target: { value: 'Weekend Sets' } });
    fireEvent.click(screen.getByRole('button', { name: 'Create Folder' }));
    await expect(screen.findByText(/Weekend Sets \(0\)/)).resolves.toBeInTheDocument();
    expect(screen.getByText('No projects in this folder yet.')).toBeInTheDocument();

    // Duplicate folder name validation + cancel modal
    fireEvent.click(screen.getByRole('button', { name: 'New Folder' }));
    fireEvent.change(screen.getByLabelText('Folder name'), {
      target: { value: '  weekend sets ' },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Create Folder' }));
    expect(screen.getByText('A folder with this name already exists')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));

    // Verify Unfiled shows projects and move Afterhours Warmup into Weekend Sets
    fireEvent.click(screen.getByRole('button', { name: /Unfiled \(2\)/ }));
    vi.mocked(desktopApi.moveProjectToFolder).mockResolvedValueOnce({
      ...sampleProject,
      id: 'other-project-id',
      name: 'Afterhours Warmup',
      folderId: 'folder-1',
      status: 'draft',
    });
    fireEvent.change(screen.getByLabelText('Folder for Afterhours Warmup'), {
      target: { value: 'folder-1' },
    });
    await expect(screen.findByText(/Weekend Sets \(1\)/)).resolves.toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: /Weekend Sets \(1\)/ }));
    expect(screen.getByText('Afterhours Warmup')).toBeInTheDocument();
    expect(screen.queryByRole('heading', { name: 'Club Night' })).not.toBeInTheDocument();

    vi.mocked(desktopApi.renameFolder).mockResolvedValueOnce({
      id: 'folder-1',
      name: 'Festival Archive',
      createdAt: '2026-12-11T10:00:00.000Z',
      updatedAt: '2026-12-11T10:01:00.000Z',
    });
    fireEvent.click(screen.getByRole('button', { name: /Rename folder Weekend Sets/i }));
    fireEvent.change(screen.getByLabelText('Folder name'), {
      target: { value: 'Festival Archive' },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Save Folder' }));
    await expect(screen.findByText(/Festival Archive \(1\)/)).resolves.toBeInTheDocument();

    // Cancel delete folder first, then confirm delete folder leaving projects unfiled
    fireEvent.click(screen.getByRole('button', { name: /Delete folder Festival Archive/i }));
    fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
    expect(screen.getByText(/Festival Archive \(1\)/)).toBeInTheDocument();

    vi.mocked(desktopApi.deleteFolder).mockResolvedValueOnce(undefined);
    fireEvent.click(screen.getByRole('button', { name: /Delete folder Festival Archive/i }));
    fireEvent.click(screen.getByRole('button', { name: 'Delete Folder' }));
    await expect(screen.findByText(/Unfiled \(2\)/)).resolves.toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: /All \(2\)/ }));

    // Filter projects (Rendered, In Progress, non-matching search, matching search)
    fireEvent.click(screen.getByRole('button', { name: 'Rendered' }));
    expect(screen.queryByText('Afterhours Warmup')).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'In Progress' }));
    expect(screen.getByText('Afterhours Warmup')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'All' }));
    fireEvent.change(screen.getByLabelText('Filter projects'), {
      target: { value: 'NonExistent' },
    });
    expect(screen.getByText(/No projects match/i)).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText('Filter projects'), { target: { value: 'After' } });
    expect(screen.getByText('Afterhours Warmup')).toBeInTheDocument();

    // Unsaved switch confirmation (cancel keeps editing, then confirm switches)
    fireEvent.click(screen.getByRole('button', { name: /Open Studio/i }));
    await expect(
      screen.findByText('Unsaved Changes in Current Project'),
    ).resolves.toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Keep Editing' }));
    expect(screen.queryByText('Unsaved Changes in Current Project')).not.toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: /Open Studio/i }));
    await expect(
      screen.findByText('Unsaved Changes in Current Project'),
    ).resolves.toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Discard & Switch' }));
    await expect(
      screen.findByRole('heading', { level: 1, name: 'Afterhours Warmup' }),
    ).resolves.toBeInTheDocument();

    // Return via breadcrumb click
    fireEvent.click(screen.getByRole('button', { name: 'Projects' }));
    await expect(screen.findByRole('heading', { name: 'Projects' })).resolves.toBeInTheDocument();

    // Settings view: verify failing save NEVER shows 'Settings saved.' (regression guard)
    fireEvent.click(screen.getByRole('link', { name: 'Settings' }));
    await expect(screen.findByText('Media Engine & FFmpeg Paths')).resolves.toBeInTheDocument();

    vi.mocked(desktopApi.checkMediaTools).mockResolvedValueOnce({
      ffmpegAvailable: false,
      ffprobeAvailable: false,
      ffmpegVersion: null,
      ffprobeVersion: null,
      ffmpegPath: 'ffmpeg',
      ffprobePath: 'ffprobe',
      diagnosticMessage: null,
    });
    fireEvent.click(screen.getByRole('button', { name: 'Re-check FFmpeg' }));
    await expect(
      screen.findByText(/FFmpeg or FFprobe could not be executed/i),
    ).resolves.toBeInTheDocument();

    vi.mocked(desktopApi.updateAppSettings).mockRejectedValueOnce(new Error('Invalid binary path'));
    fireEvent.change(screen.getByLabelText('Custom FFmpeg executable path'), {
      target: { value: '/bad/ffmpeg' },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Save Settings' }));
    await expect(screen.findByText('Invalid binary path')).resolves.toBeInTheDocument();
    expect(screen.queryByText('Settings saved.')).not.toBeInTheDocument();

    vi.mocked(desktopApi.updateAppSettings).mockResolvedValueOnce({
      ffmpegCustomPath: '/custom/ffmpeg',
      ffprobeCustomPath: '/custom/ffprobe',
    });
    fireEvent.change(screen.getByLabelText('Custom FFmpeg executable path'), {
      target: { value: '/custom/ffmpeg' },
    });
    fireEvent.change(screen.getByLabelText('Custom FFprobe executable path'), {
      target: { value: '/custom/ffprobe' },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Save Settings' }));
    await expect(screen.findByText('Settings saved.')).resolves.toBeInTheDocument();

    vi.mocked(desktopApi.updateAppSettings).mockResolvedValueOnce({
      ffmpegCustomPath: null,
      ffprobeCustomPath: null,
    });
    fireEvent.click(screen.getByRole('button', { name: /Reset to System PATH/i }));
    await waitFor(() => {
      expect(desktopApi.updateAppSettings).toHaveBeenLastCalledWith({
        ffmpegCustomPath: null,
        ffprobeCustomPath: null,
      });
    });
  }, 15_000);

  it('shows empty workspace guidance when /project is opened without active selection and supports Dashboard Retry', async () => {
    vi.mocked(desktopApi.listThemes).mockRejectedValueOnce(new Error('Startup failed'));
    const router = createDesktopRouter(createMemoryHistory({ initialEntries: ['/'] }));
    render(<App router={router} />);

    await expect(
      screen.findByText(/Unable to load local projects cleanly/i),
    ).resolves.toBeInTheDocument();

    vi.mocked(desktopApi.listThemes).mockResolvedValueOnce([defaultTheme]);
    fireEvent.click(screen.getByRole('button', { name: 'Retry' }));
    await expect(
      screen.findByText(/No projects in your studio library yet/i),
    ).resolves.toBeInTheDocument();

    await router.navigate({ to: '/project' });
    await expect(screen.findByText('No project selected')).resolves.toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Go to Projects' }));
    await expect(screen.findByRole('heading', { name: 'Projects' })).resolves.toBeInTheDocument();
  });

  it('cleans up delayed drag-drop subscriptions on fast unmount and resets export notice across project switch', async () => {
    const delayedUnlisten = vi.fn();
    let resolveSub!: (fn: () => void) => void;
    vi.mocked(desktopApi.onDragDropFiles).mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          resolveSub = resolve;
        }),
    );

    const { MediaImportSection } =
      await import('../features/media-import/components/MediaImportSection');
    const { unmount } = render(
      <MediaImportSection
        project={sampleProject}
        onImportCamera={vi.fn().mockResolvedValue(true)}
        onImportMasterAudio={vi.fn().mockResolvedValue(true)}
      />,
    );
    unmount();
    resolveSub(delayedUnlisten);
    await waitFor(() => {
      expect(delayedUnlisten).toHaveBeenCalledTimes(1);
    });

    const { RenderExportSection } =
      await import('../features/rendering/components/RenderExportSection');
    const completedOutput = {
      relativePath: 'renders/render-1.mp4',
      renderedAt: '2026-12-11T10:02:00.000Z',
      fileSizeBytes: 50000,
      video: {
        durationSeconds: 30,
        width: 1080,
        height: 1920,
        fps: 30,
        codec: 'h264',
        pixelFormat: 'yuv420p',
        hasAudio: true,
        fileSizeBytes: 50000,
      },
    };
    const renderedOne: ProjectDto = {
      ...importedProject,
      status: 'rendered',
      latestRender: completedOutput,
    };
    const renderedTwo: ProjectDto = {
      ...renderedOne,
      id: '33333333-3333-4333-8333-333333333333',
      name: 'Second Rendered Set',
    };
    vi.mocked(desktopApi.pickExportDestination).mockResolvedValueOnce('/tmp/first-export.mp4');

    const { rerender } = render(
      <RenderExportSection
        project={renderedOne}
        activeJob={null}
        renderHistory={[]}
        ffmpegAvailable={true}
        onStartRender={vi.fn()}
        onCancelRender={vi.fn()}
        onExportRender={vi.fn().mockResolvedValue('/tmp/first-export.mp4')}
      />,
    );

    fireEvent.click(screen.getByRole('button', { name: 'Export MP4' }));
    await expect(screen.findByText('/tmp/first-export.mp4')).resolves.toBeInTheDocument();

    rerender(
      <RenderExportSection
        project={renderedTwo}
        activeJob={null}
        renderHistory={[]}
        ffmpegAvailable={true}
        onStartRender={vi.fn()}
        onCancelRender={vi.fn()}
        onExportRender={vi.fn().mockResolvedValue('/tmp/second-export.mp4')}
      />,
    );
    expect(screen.queryByText('/tmp/first-export.mp4')).not.toBeInTheDocument();
  });
});

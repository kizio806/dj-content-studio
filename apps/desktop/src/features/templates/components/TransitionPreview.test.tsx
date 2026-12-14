import { createMemoryHistory, RouterProvider } from '@tanstack/react-router';
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { useState } from 'react';
import { describe, expect, it, vi } from 'vitest';
import { createDesktopRouter } from '../../../app/router';
import { Breadcrumbs } from '../../../components/ui/Breadcrumbs';
import { Dialog } from '../../../components/ui/Dialog';
import { ProgressBar } from '../../../components/ui/ProgressBar';
import { StatusBadge } from '../../../components/ui/StatusBadge';
import { ToastViewport } from '../../../components/ui/Toast';
import { desktopApi, type ProjectDto } from '../../../lib/desktop-ipc';
import { MediaImportSection } from '../../media-import/components/MediaImportSection';
import { CreateProjectDialog } from '../../projects/components/CreateProjectDialog';
import { RenderExportSection } from '../../rendering/components/RenderExportSection';
import { useStudioStore } from '../../studio/model/studioStore';
import { TrackEditorSection } from '../../track-editor/components/TrackEditorSection';
import { TemplateSection } from './TemplateSection';
import { TransitionPreview } from './TransitionPreview';

const sampleProj: ProjectDto = {
  id: '11111111-1111-4111-8111-111111111111',
  name: 'P1',
  folderId: null,
  status: 'render_failed',
  createdAt: '2026-12-11T10:00:00.000Z',
  updatedAt: '2026-12-11T10:00:00.000Z',
  cameraVideo: null,
  masterAudio: null,
  tracks: [],
  sync: { offsetMs: 0, mode: 'manual', confidence: null, updatedAt: '2026-12-11T10:00:00.000Z' },
  templateId: 'transition',
  themeId: 'default',
  brandLabelOverride: null,
  latestRender: null,
};

describe('UI edge states & primitive components', () => {
  it('renders TransitionPreview full-frame overlay with top track titles only and zero artist or brand labels', () => {
    render(<TransitionPreview project={sampleProj} theme={undefined} />);
    expect(screen.queryByText('DJ STUDIO')).not.toBeInTheDocument();
    expect(screen.getByText('01')).toBeInTheDocument();
    expect(screen.getByText('02')).toBeInTheDocument();
    expect(screen.getByText('No Camera Video')).toBeInTheDocument();

    render(
      <TransitionPreview
        project={{
          ...sampleProj,
          cameraVideo: {
            originalFilename: 'cam.mp4',
            storedRelativePath: 'source/camera.mp4',
            mimeType: 'video/mp4',
            fileSizeBytes: 100,
            importedAt: '2026-12-11T10:00:00.000Z',
            metadata: {
              durationSeconds: 10,
              width: 1080,
              height: 1920,
              fps: 30,
              codec: 'h264',
              pixelFormat: null,
              hasAudio: true,
              fileSizeBytes: 100,
            },
          },
          tracks: [
            {
              slot: 1,
              title: 'T1',
              artist: 'Hidden Artist',
              artworkRelativePath: 'assets/track-1.png',
            },
            { slot: 2, title: 'T2', artist: null, artworkRelativePath: 'assets/track-2.png' },
          ],
        }}
        theme={undefined}
        templateSpec={{
          id: 'transition',
          name: 'Video Overlay',
          description: 'Full frame',
          width: 1080,
          height: 1920,
          fps: 30,
          headerHeight: 0,
          videoRegion: { x: 0, y: 0, width: 1080, height: 1920 },
          artworkSize: 220,
        }}
      />,
    );
    expect(screen.getByText('9:16 Full-Frame Camera Video')).toBeInTheDocument();
    expect(screen.getAllByText(/1080×1920 full-frame \+ top overlay/i)).toHaveLength(2);
    expect(screen.queryByText('Hidden Artist')).not.toBeInTheDocument();
    expect(screen.getByText('T1')).toBeInTheDocument();
    expect(screen.getByAltText('T2')).toBeInTheDocument();

    // Regression: imported artwork + long title must keep minmax(0,1fr) & min-w-0 so Track 2 is never clipped off-screen
    const { container: longContainer } = render(
      <TransitionPreview
        project={{
          ...sampleProj,
          tracks: [
            {
              slot: 1,
              title: 'Short Track 1',
              artist: null,
              artworkRelativePath: 'assets/track-1.png',
            },
            {
              slot: 2,
              title:
                'Very Long Track Title That Tests UI Truncation And SVG Overlay Text Wrapping Limits In Portrait 1080x1920',
              artist: null,
              artworkRelativePath: 'assets/track-2.png',
            },
          ],
        }}
        theme={undefined}
      />,
    );
    const grid = longContainer.querySelector('.grid');
    expect(grid?.className).toContain('grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)]');
    const track1Col = longContainer.querySelector('.col-start-1');
    const track2Col = longContainer.querySelector('.col-start-3');
    expect(track1Col?.className).toContain('min-w-0');
    expect(track2Col?.className).toContain('min-w-0');
  });

  it('renders ProgressBar, StatusBadge, Dialog Escape key, Breadcrumbs, Toast, and CreateProjectDialog', () => {
    const onClose = vi.fn();
    const onDismissToast = vi.fn();
    const onBreadcrumbClick = vi.fn();

    render(
      <div>
        <ProgressBar percent={150} tone="success" />
        <StatusBadge status="custom_unknown" />
        <Breadcrumbs
          items={[{ label: 'Projects', onClick: onBreadcrumbClick }, { label: 'Current' }]}
        />
        <Dialog open={true} onClose={onClose} title="Confirm Action" description="Details">
          <p>Dialog body</p>
        </Dialog>
        <CreateProjectDialog open={true} onClose={vi.fn()} themes={[]} onCreateProject={vi.fn()} />
        <ToastViewport
          toasts={[
            { id: 't1', tone: 'success', message: 'Saved OK' },
            { id: 't2', tone: 'info', message: 'Info note' },
          ]}
          onDismiss={onDismissToast}
        />
      </div>,
    );

    expect(screen.getByRole('progressbar')).toHaveAttribute('aria-valuenow', '100');
    expect(screen.getByText('custom unknown')).toBeInTheDocument();
    expect(screen.getByText('Info note')).toBeInTheDocument();
    expect(screen.getByLabelText('Notifications').className).toContain('top-4');
    expect(screen.getByRole('option', { name: 'Studio Default' })).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'Projects' }));
    expect(onBreadcrumbClick).toHaveBeenCalled();

    fireEvent.keyDown(window, { key: 'Escape' });
    expect(onClose).toHaveBeenCalled();

    fireEvent.click(screen.getAllByRole('button', { name: 'Dismiss notification' })[0]!);
    expect(onDismissToast).toHaveBeenCalledWith('t1');
  });

  it('renders failed job diagnostics, checklist navigation, and history in RenderExportSection', () => {
    const onNavigateStage = vi.fn();
    render(
      <RenderExportSection
        project={{
          ...sampleProj,
          latestRender: {
            relativePath: 'renders/r.mp4',
            renderedAt: '2026-12-11T10:00:00.000Z',
            fileSizeBytes: 500,
            video: {
              durationSeconds: 5,
              width: 1080,
              height: 1920,
              fps: 30,
              codec: 'h264',
              pixelFormat: null,
              hasAudio: true,
              fileSizeBytes: 500,
            },
          },
        }}
        activeJob={{
          id: 'j1',
          projectId: sampleProj.id,
          status: 'failed',
          progressPercent: 10,
          stage: 'failed',
          templateId: 'transition',
          themeId: 'default',
          createdAt: '2026-12-11T10:00:00.000Z',
          updatedAt: '2026-12-11T10:00:00.000Z',
          errorMessage: 'FFmpeg failed cleanly',
          output: null,
        }}
        renderHistory={[
          {
            id: 'j1',
            projectId: sampleProj.id,
            status: 'failed',
            progressPercent: 10,
            stage: 'failed',
            templateId: 'transition',
            themeId: 'default',
            createdAt: '2026-12-11T10:00:00.000Z',
            updatedAt: '2026-12-11T10:00:00.000Z',
            errorMessage: 'FFmpeg failed cleanly',
            output: null,
          },
        ]}
        ffmpegAvailable={true}
        onStartRender={vi.fn()}
        onCancelRender={vi.fn()}
        onExportRender={vi.fn()}
        onNavigateStage={onNavigateStage}
      />,
    );

    expect(screen.getByText('FFmpeg failed cleanly')).toBeInTheDocument();
    expect(screen.getByText('h264 (yuv420p)')).toBeInTheDocument();
    expect(screen.getByText(/Render Job History \(1\)/)).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'Import video' }));
    expect(onNavigateStage).toHaveBeenCalledWith('media');
    fireEvent.click(screen.getByRole('button', { name: 'Import WAV' }));
    expect(onNavigateStage).toHaveBeenCalledTimes(2);

    const btn = screen.getByRole('button', { name: 'Render MP4' });
    expect(btn).toBeDisabled();

    // Regression: video codec decode error surfaces helpful preview-unavailable notice
    const renderVideo = document.querySelector('video');
    expect(renderVideo).not.toBeNull();
    fireEvent.error(renderVideo!);
    expect(screen.getByText(/Video preview unavailable in system WebView/i)).toBeInTheDocument();
  });

  it('renders TrackEditorSection, MediaImportSection, and TemplateSection empty/fallback states cleanly', () => {
    const _unusedRouterTypes = [createMemoryHistory, RouterProvider];
    void _unusedRouterTypes;

    render(
      <div>
        <TrackEditorSection
          project={sampleProj}
          onSaveTracks={vi.fn().mockResolvedValue(true)}
          onImportArtwork={vi.fn().mockResolvedValue(true)}
        />
        <MediaImportSection
          project={{
            ...sampleProj,
            cameraVideo: {
              originalFilename: 'cam.mp4',
              storedRelativePath: 'source/camera.mp4',
              mimeType: 'video/mp4',
              fileSizeBytes: 100,
              importedAt: '2026-12-11T10:00:00.000Z',
              metadata: {
                durationSeconds: 10,
                width: 1080,
                height: 1920,
                fps: 29.97,
                codec: 'h264',
                pixelFormat: null,
                hasAudio: false,
                fileSizeBytes: 100,
              },
            },
          }}
          onImportCamera={vi.fn().mockResolvedValue(true)}
          onImportMasterAudio={vi.fn().mockResolvedValue(true)}
        />
        <TemplateSection
          project={sampleProj}
          themes={[]}
          templateSpec={null}
          onUpdateTemplate={vi.fn().mockResolvedValue(true)}
        />
      </div>,
    );
    expect(screen.getByLabelText('Track 1 Title')).toHaveValue('Track 1');
    expect(screen.getByLabelText('Track 2 Title')).toHaveValue('Track 2');
    expect(screen.getByText('No camera audio stream')).toBeInTheDocument();
    expect(screen.getByText(/29\.97\s*fps/)).toBeInTheDocument();
  });

  it('exercises Zod 4 max-length validation, camera picker, completed render banner, non-Escape dialog key, and clean project open', async () => {
    const router = createDesktopRouter(createMemoryHistory({ initialEntries: ['/'] }));
    const pickCameraSpy = vi
      .spyOn(desktopApi, 'pickCameraVideo')
      .mockResolvedValueOnce('/tmp/cam-btn.mp4');
    const pickRbSpy = vi
      .spyOn(desktopApi, 'pickRekordboxXml')
      .mockResolvedValueOnce('/tmp/rb-edge.xml');
    const readRbSpy = vi.spyOn(desktopApi, 'readRekordboxCollection').mockResolvedValueOnce([
      {
        trackId: 'rb-null',
        title: 'Unknown Cut',
        artist: null,
        album: null,
        genre: null,
        bpm: null,
        durationSeconds: 120,
      },
    ]);
    const doneJob = {
      id: 'done-job',
      projectId: sampleProj.id,
      status: 'completed' as const,
      progressPercent: 100,
      stage: 'completed',
      templateId: 'transition' as const,
      themeId: 'default',
      createdAt: 'not-a-date',
      updatedAt: '2026-12-11T10:00:00.000Z',
      errorMessage: null,
      output: null,
    };
    const listJobsSpy = vi.spyOn(desktopApi, 'listProjectRenderJobs').mockResolvedValue([doneJob]);

    const onCloseDialog = vi.fn();
    const onSaveTracksFail = vi.fn().mockResolvedValue(false);
    const onImportCamera = vi.fn().mockResolvedValue(true);

    const readyProject: ProjectDto = {
      ...sampleProj,
      status: 'rendered',
      sync: {
        offsetMs: 150,
        mode: 'manual',
        confidence: null,
        updatedAt: '2026-12-11T10:00:00.000Z',
      },
      cameraVideo: {
        originalFilename: 'cam.mp4',
        storedRelativePath: 'source/camera.mp4',
        mimeType: 'video/mp4',
        fileSizeBytes: 100,
        importedAt: '2026-12-11T10:00:00.000Z',
        metadata: {
          durationSeconds: 10,
          width: 1080,
          height: 1920,
          fps: 30,
          codec: 'h264',
          pixelFormat: 'yuv420p',
          hasAudio: true,
          fileSizeBytes: 100,
        },
      },
      masterAudio: {
        originalFilename: 'm.wav',
        storedRelativePath: 'source/master.wav',
        mimeType: 'audio/wav',
        fileSizeBytes: 100,
        importedAt: '2026-12-11T10:00:00.000Z',
        metadata: {
          durationSeconds: 10,
          sampleRate: 48000,
          channels: 2,
          codec: 'pcm_s16le',
          bitRate: 1536000,
          fileSizeBytes: 100,
        },
      },
    };

    useStudioStore.setState({
      initialized: true,
      projects: [readyProject],
      activeProjectId: readyProject.id,
      activeStage: 'render',
      dirtySections: {},
      mediaTools: {
        ffmpegAvailable: false,
        ffprobeAvailable: false,
        ffmpegVersion: null,
        ffprobeVersion: null,
        ffmpegPath: 'ffmpeg',
        ffprobePath: 'ffprobe',
        diagnosticMessage: null,
      },
      appSettings: { ffmpegCustomPath: null, ffprobeCustomPath: null },
      appPaths: {
        dataRoot: '/data',
        themesDir: '/data/themes',
        databasePath: '/data/studio.sqlite3',
      },
      renderJobs: [],
      activeRenderJob: {
        id: 'done-job',
        projectId: readyProject.id,
        status: 'completed',
        progressPercent: 100,
        stage: 'completed',
        templateId: 'transition',
        themeId: 'default',
        createdAt: 'not-a-date',
        updatedAt: '2026-12-11T10:00:00.000Z',
        errorMessage: null,
        output: null,
      },
    });

    render(
      <div>
        <Dialog open={true} onClose={onCloseDialog} title="Ignore Enter">
          <span>Body</span>
        </Dialog>
        <MediaImportSection
          project={readyProject}
          onImportCamera={onImportCamera}
          onImportMasterAudio={vi.fn().mockResolvedValue(true)}
        />
        <TrackEditorSection
          project={readyProject}
          onSaveTracks={onSaveTracksFail}
          onImportArtwork={vi.fn().mockResolvedValue(true)}
        />
        <RouterProvider router={router} />
      </div>,
    );

    // Non-Escape key leaves dialog open
    fireEvent.keyDown(window, { key: 'Enter' });
    expect(onCloseDialog).not.toHaveBeenCalled();

    // Media import via native picker button
    fireEvent.click(screen.getByRole('button', { name: 'Replace Video' }));
    await waitFor(() => {
      expect(onImportCamera).toHaveBeenCalledWith(readyProject.id, '/tmp/cam-btn.mp4');
    });

    // Zod 4 max length validation + failing onSaveTracks keeps dirty flag
    fireEvent.change(screen.getByLabelText('Track 1 Title'), {
      target: { value: 'X'.repeat(121) },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Save Tracks' }));
    await waitFor(() => {
      expect(onSaveTracksFail).not.toHaveBeenCalled();
    });

    // Load Rekordbox track with null artist & null bpm, apply to Track 2, then save (returns false)
    fireEvent.click(screen.getByRole('button', { name: /Load Rekordbox XML/i }));
    await expect(screen.findByText('Unknown Artist')).resolves.toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Use as Track 2' }));
    fireEvent.change(screen.getByLabelText('Track 1 Title'), { target: { value: 'Valid T1' } });
    fireEvent.click(screen.getByRole('button', { name: 'Save Tracks' }));
    await waitFor(() => {
      expect(onSaveTracksFail).toHaveBeenCalled();
    });

    // Clean Open Studio button on Dashboard navigates directly to /project -> /project Render stage
    const openBtn = await screen.findByRole('button', { name: /Open Studio/i });
    fireEvent.click(openBtn);
    await expect(screen.findByText('5. Render, Preview & Export')).resolves.toBeInTheDocument();
    expect(listJobsSpy).toHaveBeenCalledWith(readyProject.id);
    expect(screen.getByText(/\+150 ms/i)).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Configure in Settings' })).toBeInTheDocument();

    pickCameraSpy.mockRestore();
    pickRbSpy.mockRestore();
    readRbSpy.mockRestore();
    listJobsSpy.mockRestore();
  });

  it('does not mark Tracks or Template stages completed on a brand-new draft project with default placeholders', async () => {
    const draftProject: ProjectDto = {
      ...sampleProj,
      status: 'draft',
      tracks: [
        { slot: 1, title: 'Track 1', artist: null, artworkRelativePath: null },
        { slot: 2, title: 'Track 2', artist: null, artworkRelativePath: null },
      ],
      templateId: 'transition',
      themeId: 'default',
      brandLabelOverride: null,
      latestRender: null,
    };

    useStudioStore.setState({
      initialized: true,
      projects: [draftProject],
      activeProjectId: draftProject.id,
      activeStage: 'media',
      dirtySections: {},
      themes: [],
      templateSpec: null,
      mediaTools: {
        ffmpegAvailable: true,
        ffprobeAvailable: true,
        ffmpegVersion: null,
        ffprobeVersion: null,
        ffmpegPath: 'ffmpeg',
        ffprobePath: 'ffprobe',
        diagnosticMessage: null,
      },
      renderJobs: [],
      activeRenderJob: null,
    });

    const router = createDesktopRouter(createMemoryHistory({ initialEntries: ['/project'] }));
    render(<RouterProvider router={router} />);

    const nav = await screen.findByLabelText('Project workflow stages');
    const tracksBtn = nav.querySelector('button:nth-child(2)')!;
    const templateBtn = nav.querySelector('button:nth-child(4)')!;
    expect(tracksBtn.textContent).toContain('2');
    expect(tracksBtn.querySelector('svg.lucide-check')).toBeNull();
    expect(templateBtn.textContent).toContain('4');
    expect(templateBtn.querySelector('svg.lucide-check')).toBeNull();
  });

  it('traps Tab focus inside Dialog and restores focus to trigger on close', () => {
    function DialogHarness() {
      const [open, setOpen] = useState(false);
      return (
        <div>
          <button type="button" onClick={() => setOpen(true)}>
            Open Modal
          </button>
          <Dialog open={open} onClose={() => setOpen(false)} title="Focus Trap Test">
            <button type="button">Action One</button>
            <button type="button" onClick={() => setOpen(false)}>
              Action Two
            </button>
          </Dialog>
        </div>
      );
    }

    render(<DialogHarness />);
    const trigger = screen.getByRole('button', { name: 'Open Modal' });
    trigger.focus();
    fireEvent.click(trigger);

    const closeBtn = screen.getByRole('button', { name: 'Close dialog' });
    const actionTwo = screen.getByRole('button', { name: 'Action Two' });
    expect(document.activeElement).toBe(closeBtn);

    // Shift+Tab from first focusable wraps to last focusable
    fireEvent.keyDown(window, { key: 'Tab', shiftKey: true });
    expect(document.activeElement).toBe(actionTwo);

    // Tab from last focusable wraps to first focusable
    fireEvent.keyDown(window, { key: 'Tab', shiftKey: false });
    expect(document.activeElement).toBe(closeBtn);

    // Closing restores focus to trigger
    fireEvent.keyDown(window, { key: 'Escape' });
    expect(document.activeElement).toBe(trigger);
  });
});

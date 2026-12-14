import { createMemoryHistory, RouterProvider } from '@tanstack/react-router';
import { render, screen } from '@testing-library/react';
import axe from 'axe-core';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { useStudioStore, type WorkflowStage } from '../features/studio/model/studioStore';
import type * as DesktopIpcModule from '../lib/desktop-ipc';
import type { ProjectDto } from '../lib/desktop-ipc';
import { createDesktopRouter } from './router';

vi.mock('../lib/desktop-ipc', async () => {
  const actual = await vi.importActual<typeof DesktopIpcModule>('../lib/desktop-ipc');
  return {
    ...actual,
    desktopApi: {
      ...actual.desktopApi,
      listThemes: vi.fn(),
      listProjects: vi.fn(),
      getProject: vi.fn(),
      getTransitionTemplateSpec: vi.fn(),
      checkMediaTools: vi.fn(),
      getAppSettings: vi.fn(),
      getAppPaths: vi.fn(),
      listProjectRenderJobs: vi.fn(),
      onRenderProgress: vi.fn(async () => () => {}),
      onDragDropFiles: vi.fn(async () => () => {}),
    },
  };
});

const a11yProject: ProjectDto = {
  id: '11111111-1111-4111-8111-111111111111',
  name: 'Accessibility Set',
  folderId: null,
  status: 'media_imported',
  createdAt: '2026-12-11T10:00:00.000Z',
  updatedAt: '2026-12-11T10:00:00.000Z',
  cameraVideo: null,
  masterAudio: null,
  tracks: [
    { slot: 1, title: 'Opening', artist: 'DJ A', artworkRelativePath: null },
    { slot: 2, title: 'Closing', artist: 'DJ B', artworkRelativePath: null },
  ],
  sync: { offsetMs: 0, mode: 'manual', confidence: null, updatedAt: '2026-12-11T10:00:00.000Z' },
  templateId: 'transition',
  themeId: 'default',
  brandLabelOverride: null,
  latestRender: null,
};

async function expectNoA11yViolations(container: HTMLElement) {
  const results = await axe.run(container, {
    rules: {
      // jsdom does not compute CSS background/foreground pixel colors
      'color-contrast': { enabled: false },
    },
  });
  expect(results.violations).toEqual([]);
}

describe('Frontend Accessibility (axe-core)', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    useStudioStore.setState({
      initialized: true,
      projects: [a11yProject],
      folders: [],
      activeProjectId: a11yProject.id,
      activeStage: 'media',
      dirtySections: {},
      themes: [
        {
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
          typography: { fontFamily: 'Inter', titleWeight: 700, labelWeight: 500 },
        },
      ],
      templateSpec: null,
      mediaTools: {
        ffmpegAvailable: true,
        ffprobeAvailable: true,
        ffmpegVersion: '9.0',
        ffprobeVersion: '9.0',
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
      activeRenderJob: null,
      busyMessage: null,
      errorMessage: null,
      toasts: [],
    });
  });

  it('has zero axe-core violations across Dashboard, Project Stages, and Settings', async () => {
    const router = createDesktopRouter(createMemoryHistory({ initialEntries: ['/'] }));
    const { container } = render(<RouterProvider router={router} />);
    await screen.findByRole('heading', { name: 'Projects' });
    await expectNoA11yViolations(container);

    const stages: WorkflowStage[] = ['media', 'tracks', 'sync', 'template', 'render'];
    await router.navigate({ to: '/project' });
    await screen.findByRole('heading', { level: 1, name: 'Accessibility Set' });

    for (const stage of stages) {
      useStudioStore.getState().setActiveStage(stage);
      await expectNoA11yViolations(container);
    }

    await router.navigate({ to: '/settings' });
    await screen.findByRole('heading', { name: /Settings/i });
    await expectNoA11yViolations(container);
  });

  it('maintains single primary landmark, heading hierarchy, and workspace controls across desktop viewports', async () => {
    const viewports = [
      { width: 1440, height: 900 },
      { width: 1280, height: 800 },
      { width: 1024, height: 700 },
    ];
    for (const vp of viewports) {
      Object.defineProperty(window, 'innerWidth', { value: vp.width, configurable: true });
      Object.defineProperty(window, 'innerHeight', { value: vp.height, configurable: true });
      window.dispatchEvent(new Event('resize'));

      const router = createDesktopRouter(createMemoryHistory({ initialEntries: ['/project'] }));
      const { container, unmount } = render(<RouterProvider router={router} />);
      await screen.findByRole('heading', { level: 1, name: 'Accessibility Set' });

      expect(container.querySelectorAll('main')).toHaveLength(1);
      expect(container.querySelectorAll('aside')).toHaveLength(1);
      expect(container.querySelectorAll('h1')).toHaveLength(1);
      expect(
        screen.getByRole('heading', { level: 2, name: /1\. Source Media Import/i }),
      ).toBeVisible();
      unmount();
    }
  });
});

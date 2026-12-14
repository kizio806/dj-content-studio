import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { open, save } from '@tauri-apps/plugin-dialog';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { buildMediaUrl, desktopApi, formatIpcError, isTauriRuntime } from './desktop-ipc';
import { formatBytes, formatDateTime, formatDuration, slugifyFilename } from './utils';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(),
}));

vi.mock('@tauri-apps/api/webview', () => ({
  getCurrentWebview: vi.fn(),
}));

vi.mock('@tauri-apps/plugin-dialog', () => ({
  open: vi.fn(),
  save: vi.fn(),
}));

describe('desktop-ipc helpers', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('formats CommandErrorDto, Error, strings, and unknown values', () => {
    expect(formatIpcError('Raw error')).toBe('Raw error');
    expect(
      formatIpcError({
        code: 'VALIDATION_ERROR',
        message: 'Invalid path',
        details: 'escape detected',
        recoverable: false,
      }),
    ).toBe('Invalid path (escape detected)');
    expect(
      formatIpcError({
        code: 'NOT_FOUND',
        message: 'Missing',
        details: null,
        recoverable: true,
      }),
    ).toBe('Missing');
    expect(formatIpcError(new Error('Boom'))).toBe('Boom');
    expect(
      formatIpcError(new TypeError("Cannot read properties of undefined (reading 'invoke')")),
    ).toContain('Tauri desktop runtime is unavailable');
    expect(
      formatIpcError(
        new TypeError("Cannot read properties of undefined (reading 'transformCallback')"),
      ),
    ).toContain('Tauri desktop runtime is unavailable');
    expect(
      formatIpcError(
        new TypeError("Cannot read properties of undefined (reading '__TAURI_INTERNALS__')"),
      ),
    ).toContain('Tauri desktop runtime is unavailable');
    expect(isTauriRuntime()).toBe(false);

    const win = window as { __TAURI_INTERNALS__?: unknown };
    try {
      win.__TAURI_INTERNALS__ = { invoke: () => {} };
      expect(isTauriRuntime()).toBe(true);
      expect(
        formatIpcError(new TypeError("Cannot read properties of undefined (reading 'invoke')")),
      ).toBe("Cannot read properties of undefined (reading 'invoke')");
      win.__TAURI_INTERNALS__ = { invoke: 'not-a-function' };
      expect(isTauriRuntime()).toBe(false);
    } finally {
      delete win.__TAURI_INTERNALS__;
    }

    expect(
      formatIpcError({ code: 'EMPTY', message: '', details: 'ignored', recoverable: false }),
    ).toBe('An unexpected desktop operation error occurred');
    expect(formatIpcError({})).toBe('An unexpected desktop operation error occurred');
    expect(formatIpcError(42)).toBe('An unexpected desktop operation error occurred');
  });

  it('builds cross-platform appmedia URLs for Linux/macOS and Windows', () => {
    const origUa = navigator.userAgent;
    Object.defineProperty(navigator, 'userAgent', {
      value: 'Mozilla/5.0 X11 Linux',
      configurable: true,
    });
    expect(buildMediaUrl('p1', 'camera')).toBe('appmedia://localhost/p1/camera');
    expect(buildMediaUrl('p1', 'master_audio', { cacheBust: '123' })).toBe(
      'appmedia://localhost/p1/master-audio?v=123',
    );
    expect(buildMediaUrl('p1', 'artwork1')).toBe('appmedia://localhost/p1/artwork-1');
    expect(buildMediaUrl('p1', 'artwork2')).toBe('appmedia://localhost/p1/artwork-2');
    expect(buildMediaUrl('p1', 'render')).toBe('appmedia://localhost/p1/render');

    Object.defineProperty(navigator, 'userAgent', {
      value: 'Mozilla/5.0 Windows NT 10.0',
      configurable: true,
    });
    expect(buildMediaUrl('p1', 'render')).toBe('http://appmedia.localhost/p1/render');
    Object.defineProperty(navigator, 'userAgent', { value: origUa, configurable: true });
  });

  it('invokes typed Tauri commands and native dialogs', async () => {
    vi.mocked(invoke).mockResolvedValue([]);
    vi.mocked(open).mockResolvedValue('/tmp/cam.mp4');
    vi.mocked(save).mockResolvedValue('/tmp/out.mp4');
    vi.mocked(listen).mockResolvedValue(() => {});

    await desktopApi.listProjects();
    expect(invoke).toHaveBeenCalledWith('list_projects');

    await desktopApi.listFolders();
    expect(invoke).toHaveBeenCalledWith('list_folders');

    await desktopApi.createFolder('Club Sets');
    expect(invoke).toHaveBeenCalledWith('create_folder', { name: 'Club Sets' });

    await desktopApi.renameFolder('f1', 'Festival Archive');
    expect(invoke).toHaveBeenCalledWith('rename_folder', {
      folderId: 'f1',
      name: 'Festival Archive',
    });

    await desktopApi.deleteFolder('f1');
    expect(invoke).toHaveBeenCalledWith('delete_folder', { folderId: 'f1' });

    await desktopApi.moveProjectToFolder('p1', 'f1');
    expect(invoke).toHaveBeenCalledWith('move_project_to_folder', {
      projectId: 'p1',
      folderId: 'f1',
    });

    await desktopApi.createProject({
      name: 'Set',
      themeId: 'default',
      templateId: 'transition',
      folderId: null,
    });
    expect(invoke).toHaveBeenCalledWith('create_project', {
      input: { name: 'Set', themeId: 'default', templateId: 'transition', folderId: null },
    });

    await desktopApi.importCameraVideo('p1', '/tmp/cam.mp4');
    expect(invoke).toHaveBeenCalledWith('import_camera_video', {
      projectId: 'p1',
      sourcePath: '/tmp/cam.mp4',
    });

    await desktopApi.importMasterAudio('p1', '/tmp/m.wav');
    expect(invoke).toHaveBeenCalledWith('import_master_audio', {
      projectId: 'p1',
      sourcePath: '/tmp/m.wav',
    });

    await desktopApi.checkMediaTools();
    expect(invoke).toHaveBeenCalledWith('check_media_tools');

    await desktopApi.updateTracks('p1', { tracks: [{ slot: 1, title: 'T1', artist: null }] });
    expect(invoke).toHaveBeenCalledWith('update_tracks', {
      projectId: 'p1',
      input: { tracks: [{ slot: 1, title: 'T1', artist: null }] },
    });

    await desktopApi.importTrackArtwork('p1', 1, '/tmp/a.png');
    expect(invoke).toHaveBeenCalledWith('import_track_artwork', {
      projectId: 'p1',
      slot: 1,
      sourcePath: '/tmp/a.png',
    });

    await desktopApi.readRekordboxCollection('/tmp/rb.xml');
    expect(invoke).toHaveBeenCalledWith('read_rekordbox_collection', { xmlPath: '/tmp/rb.xml' });

    await desktopApi.updateSyncOffset('p1', 150);
    expect(invoke).toHaveBeenCalledWith('update_sync_offset', { projectId: 'p1', offsetMs: 150 });

    await desktopApi.listThemes();
    expect(invoke).toHaveBeenCalledWith('list_themes');

    await desktopApi.getTransitionTemplateSpec();
    expect(invoke).toHaveBeenCalledWith('get_transition_template_spec');

    const tplInput = {
      templateId: 'transition' as const,
      themeId: 'default',
      brandLabelOverride: null,
      clearBrandOverride: true,
    };
    await desktopApi.updateTemplateSettings('p1', tplInput);
    expect(invoke).toHaveBeenCalledWith('update_template_settings', {
      projectId: 'p1',
      input: tplInput,
    });

    await desktopApi.startRender('p1');
    expect(invoke).toHaveBeenCalledWith('start_render', { projectId: 'p1' });

    await desktopApi.cancelRender('j1');
    expect(invoke).toHaveBeenCalledWith('cancel_render', { jobId: 'j1' });

    await desktopApi.getRenderJob('j1');
    expect(invoke).toHaveBeenCalledWith('get_render_job', { jobId: 'j1' });

    await desktopApi.listProjectRenderJobs('p1');
    expect(invoke).toHaveBeenCalledWith('list_project_render_jobs', { projectId: 'p1' });

    await desktopApi.exportRenderOutput('p1', '/tmp/out.mp4');
    expect(invoke).toHaveBeenCalledWith('export_render_output', {
      projectId: 'p1',
      destPath: '/tmp/out.mp4',
    });

    await desktopApi.getAppSettings();
    expect(invoke).toHaveBeenCalledWith('get_app_settings');

    const settingsPayload = {
      ffmpegCustomPath: null,
      ffprobeCustomPath: null,
    };
    await desktopApi.updateAppSettings(settingsPayload);
    expect(invoke).toHaveBeenCalledWith('update_app_settings', { settings: settingsPayload });

    await desktopApi.getAppPaths();
    expect(invoke).toHaveBeenCalledWith('get_app_paths');

    await desktopApi.getProject('p1');
    expect(invoke).toHaveBeenCalledWith('get_project', { projectId: 'p1' });

    const evHandler = vi.fn();
    const unlisten = await desktopApi.onRenderProgress(evHandler);
    expect(typeof unlisten).toBe('function');
    const listenCb = vi.mocked(listen).mock.calls[0]?.[1];
    listenCb?.({ event: 'render://progress', id: 1, payload: { jobId: 'j1' } } as never);
    expect(evHandler).toHaveBeenCalledWith({ jobId: 'j1' });

    vi.mocked(listen).mockRejectedValueOnce(new Error('No Tauri event runtime'));
    const noopEventUnsub = await desktopApi.onRenderProgress(evHandler);
    expect(typeof noopEventUnsub).toBe('function');
    noopEventUnsub();

    expect(await desktopApi.pickCameraVideo()).toBe('/tmp/cam.mp4');
    expect(open).toHaveBeenLastCalledWith(
      expect.objectContaining({
        multiple: false,
        directory: false,
        title: 'Select Camera Video (MP4 / MOV)',
        filters: [{ name: 'Video', extensions: ['mp4', 'mov'] }],
      }),
    );

    expect(await desktopApi.pickMasterAudio()).toBe('/tmp/cam.mp4');
    expect(open).toHaveBeenLastCalledWith(
      expect.objectContaining({
        multiple: false,
        directory: false,
        title: 'Select Master Audio (WAV)',
        filters: [{ name: 'WAV Audio', extensions: ['wav'] }],
      }),
    );

    expect(await desktopApi.pickArtworkImage()).toBe('/tmp/cam.mp4');
    expect(open).toHaveBeenLastCalledWith(
      expect.objectContaining({
        multiple: false,
        directory: false,
        title: 'Select Track Artwork',
        filters: [{ name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'webp'] }],
      }),
    );

    expect(await desktopApi.pickRekordboxXml()).toBe('/tmp/cam.mp4');
    expect(open).toHaveBeenLastCalledWith(
      expect.objectContaining({
        multiple: false,
        directory: false,
        title: 'Select Exported Rekordbox XML (Read-Only)',
        filters: [{ name: 'Rekordbox XML', extensions: ['xml'] }],
      }),
    );

    expect(await desktopApi.pickExportDestination('out.mp4')).toBe('/tmp/out.mp4');
    expect(save).toHaveBeenLastCalledWith(
      expect.objectContaining({
        title: 'Export Rendered MP4',
        defaultPath: 'out.mp4',
        filters: [{ name: 'MP4 Video', extensions: ['mp4'] }],
      }),
    );

    vi.mocked(open).mockResolvedValueOnce(null);
    expect(await desktopApi.pickCameraVideo()).toBeNull();
    vi.mocked(open).mockResolvedValueOnce(null);
    expect(await desktopApi.pickMasterAudio()).toBeNull();
    vi.mocked(open).mockResolvedValueOnce(null);
    expect(await desktopApi.pickArtworkImage()).toBeNull();
    vi.mocked(open).mockResolvedValueOnce(null);
    expect(await desktopApi.pickRekordboxXml()).toBeNull();
    vi.mocked(save).mockResolvedValueOnce(null);
    expect(await desktopApi.pickExportDestination('out.mp4')).toBeNull();

    // Drag-and-drop file listener wiring + safe non-Tauri fallback
    const onDropHandler = vi.fn();
    let dragCb: ((ev: { payload: unknown }) => void) | undefined;
    vi.mocked(getCurrentWebview).mockReturnValueOnce({
      onDragDropEvent: vi.fn(async (cb) => {
        dragCb = cb;
        return () => {};
      }),
    } as never);
    const unsubDrag = await desktopApi.onDragDropFiles(onDropHandler);
    expect(typeof unsubDrag).toBe('function');
    dragCb?.({ payload: { type: 'enter', paths: ['/tmp/a.mp4'] } });
    dragCb?.({ payload: { type: 'over' } });
    dragCb?.({ payload: { type: 'drop', paths: ['/tmp/b.mp4'] } });
    dragCb?.({ payload: { type: 'leave' } });
    expect(onDropHandler).toHaveBeenNthCalledWith(1, { type: 'enter', paths: ['/tmp/a.mp4'] });
    expect(onDropHandler).toHaveBeenNthCalledWith(2, { type: 'over' });
    expect(onDropHandler).toHaveBeenNthCalledWith(3, { type: 'drop', paths: ['/tmp/b.mp4'] });
    expect(onDropHandler).toHaveBeenNthCalledWith(4, { type: 'leave' });

    vi.mocked(getCurrentWebview).mockImplementationOnce(() => {
      throw new Error('No Tauri webview');
    });
    const noopUnsub = await desktopApi.onDragDropFiles(onDropHandler);
    expect(typeof noopUnsub).toBe('function');
    noopUnsub();

    // Shared formatting utilities
    expect(formatBytes(Number.NaN)).toBe('0 B');
    expect(formatBytes(-1)).toBe('0 B');
    expect(formatBytes(0)).toBe('0 B');
    expect(formatBytes(512)).toBe('512 B');
    expect(formatBytes(1024)).toBe('1.0 KB');
    expect(formatBytes(2048)).toBe('2.0 KB');
    expect(formatBytes(1024 * 1024)).toBe('1.0 MB');
    expect(formatBytes(5 * 1024 * 1024)).toBe('5.0 MB');
    expect(formatBytes(1024 * 1024 * 1024)).toBe('1.00 GB');
    expect(formatBytes(2 * 1024 * 1024 * 1024)).toBe('2.00 GB');
    expect(formatDuration(-1)).toBe('0:00.0');
    expect(formatDuration(65.4)).toBe('1:05.4');
    expect(formatDuration(3665)).toBe('1:01:05.0');
    expect(formatDateTime('not-a-date')).toBe('not-a-date');
    const formattedIso = formatDateTime('2026-12-11T10:00:00.000Z');
    expect(formattedIso).not.toBe('2026-12-11T10:00:00.000Z');
    expect(formattedIso).toContain('2026');
    expect(slugifyFilename('  Saturday Set #1!  ')).toBe('saturday-set-1');
    expect(slugifyFilename('---hello---')).toBe('hello');
    expect(slugifyFilename('   ')).toBe('dj-studio');
    expect(slugifyFilename('***')).toBe('dj-studio');
  });
});

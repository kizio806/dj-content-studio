import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { open, save } from '@tauri-apps/plugin-dialog';
import type {
  AppPathsInfoDto,
  AppSettingsDto,
  CommandErrorDto,
  CreateProjectInputDto,
  FolderDto,
  MediaKindDto,
  MediaToolsStatusDto,
  ProjectDto,
  RekordboxTrackDto,
  RenderEventDto,
  RenderJobDto,
  TemplateSpecDto,
  ThemeConfigDto,
  UpdateTemplateSettingsInputDto,
  UpdateTracksInputDto,
} from '../bindings/contracts.generated';

export type {
  AppPathsInfoDto,
  AppSettingsDto,
  CommandErrorDto,
  CreateProjectInputDto,
  FolderDto,
  MediaKindDto,
  MediaToolsStatusDto,
  ProjectDto,
  RekordboxTrackDto,
  RenderEventDto,
  RenderJobDto,
  TemplateSpecDto,
  ThemeConfigDto,
  UpdateTemplateSettingsInputDto,
  UpdateTracksInputDto,
};

export function isTauriRuntime(): boolean {
  if (typeof window === 'undefined') return false;
  const internals = (window as { __TAURI_INTERNALS__?: { invoke?: unknown } }).__TAURI_INTERNALS__;
  return Boolean(internals && typeof internals.invoke === 'function');
}

export function formatIpcError(err: unknown): string {
  if (typeof err === 'string') return err;
  if (err instanceof Error) {
    if (
      !isTauriRuntime() &&
      err instanceof TypeError &&
      (err.message.includes('__TAURI_INTERNALS__') ||
        err.message.includes("reading 'invoke'") ||
        err.message.includes("reading 'transformCallback'"))
    ) {
      return "Tauri desktop runtime is unavailable in a standard browser tab. Launch the native app with 'pnpm dev' or run the compiled desktop executable.";
    }
    return err.message;
  }
  if (err && typeof err === 'object') {
    const maybeCmd = err as Partial<CommandErrorDto>;
    if (typeof maybeCmd.message === 'string' && maybeCmd.message.length > 0) {
      return maybeCmd.details ? `${maybeCmd.message} (${maybeCmd.details})` : maybeCmd.message;
    }
  }
  return 'An unexpected desktop operation error occurred';
}

export function buildMediaUrl(
  projectId: string,
  kind: MediaKindDto,
  options?: { cacheBust?: string },
): string {
  const pathKind =
    kind === 'master_audio'
      ? 'master-audio'
      : kind === 'artwork1'
        ? 'artwork-1'
        : kind === 'artwork2'
          ? 'artwork-2'
          : kind;
  const isWindows =
    typeof navigator !== 'undefined' && navigator.userAgent.toLowerCase().includes('windows');
  const base = isWindows
    ? `http://appmedia.localhost/${projectId}/${pathKind}`
    : `appmedia://localhost/${projectId}/${pathKind}`;
  if (options?.cacheBust) {
    return `${base}?v=${encodeURIComponent(options.cacheBust)}`;
  }
  return base;
}

export const desktopApi = {
  // Projects & Folders
  createProject: (input: CreateProjectInputDto) => invoke<ProjectDto>('create_project', { input }),
  listProjects: () => invoke<ProjectDto[]>('list_projects'),
  getProject: (projectId: string) => invoke<ProjectDto>('get_project', { projectId }),
  listFolders: () => invoke<FolderDto[]>('list_folders'),
  createFolder: (name: string) => invoke<FolderDto>('create_folder', { name }),
  renameFolder: (folderId: string, name: string) =>
    invoke<FolderDto>('rename_folder', { folderId, name }),
  deleteFolder: (folderId: string) => invoke<void>('delete_folder', { folderId }),
  moveProjectToFolder: (projectId: string, folderId: string | null) =>
    invoke<ProjectDto>('move_project_to_folder', { projectId, folderId }),

  // Media Import & Inspection
  importCameraVideo: (projectId: string, sourcePath: string) =>
    invoke<ProjectDto>('import_camera_video', { projectId, sourcePath }),
  importMasterAudio: (projectId: string, sourcePath: string) =>
    invoke<ProjectDto>('import_master_audio', { projectId, sourcePath }),
  checkMediaTools: () => invoke<MediaToolsStatusDto>('check_media_tools'),

  // Tracks & Read-Only Rekordbox
  updateTracks: (projectId: string, input: UpdateTracksInputDto) =>
    invoke<ProjectDto>('update_tracks', { projectId, input }),
  importTrackArtwork: (projectId: string, slot: 1 | 2, sourcePath: string) =>
    invoke<ProjectDto>('import_track_artwork', { projectId, slot, sourcePath }),
  readRekordboxCollection: (xmlPath: string) =>
    invoke<RekordboxTrackDto[]>('read_rekordbox_collection', { xmlPath }),

  // Synchronization
  updateSyncOffset: (projectId: string, offsetMs: number) =>
    invoke<ProjectDto>('update_sync_offset', { projectId, offsetMs }),

  // Templates & Themes
  listThemes: () => invoke<ThemeConfigDto[]>('list_themes'),
  getTransitionTemplateSpec: () => invoke<TemplateSpecDto>('get_transition_template_spec'),
  updateTemplateSettings: (projectId: string, input: UpdateTemplateSettingsInputDto) =>
    invoke<ProjectDto>('update_template_settings', { projectId, input }),

  // Rendering & Export
  startRender: (projectId: string) => invoke<RenderJobDto>('start_render', { projectId }),
  cancelRender: (jobId: string) => invoke<RenderJobDto>('cancel_render', { jobId }),
  getRenderJob: (jobId: string) => invoke<RenderJobDto>('get_render_job', { jobId }),
  listProjectRenderJobs: (projectId: string) =>
    invoke<RenderJobDto[]>('list_project_render_jobs', { projectId }),
  exportRenderOutput: (projectId: string, destPath: string) =>
    invoke<string>('export_render_output', { projectId, destPath }),

  // System & Settings
  getAppSettings: () => invoke<AppSettingsDto>('get_app_settings'),
  updateAppSettings: (settings: AppSettingsDto) =>
    invoke<AppSettingsDto>('update_app_settings', { settings }),
  getAppPaths: () => invoke<AppPathsInfoDto>('get_app_paths'),

  // Events
  onRenderProgress: async (handler: (event: RenderEventDto) => void): Promise<UnlistenFn> => {
    try {
      return await listen<RenderEventDto>('render://progress', (ev) => handler(ev.payload));
    } catch {
      return () => {};
    }
  },

  onDragDropFiles: async (
    handler: (event: { type: 'enter' | 'over' | 'drop' | 'leave'; paths?: string[] }) => void,
  ): Promise<UnlistenFn> => {
    try {
      return await getCurrentWebview().onDragDropEvent((ev) => {
        const payload = ev.payload;
        if (payload.type === 'enter' || payload.type === 'drop') {
          handler({ type: payload.type, paths: payload.paths });
        } else {
          handler({ type: payload.type });
        }
      });
    } catch {
      return () => {};
    }
  },

  // Native Dialogs
  pickCameraVideo: async (): Promise<string | null> => {
    const selected = await open({
      multiple: false,
      directory: false,
      title: 'Select Camera Video (MP4 / MOV)',
      filters: [{ name: 'Video', extensions: ['mp4', 'mov'] }],
    });
    return typeof selected === 'string' ? selected : null;
  },

  pickMasterAudio: async (): Promise<string | null> => {
    const selected = await open({
      multiple: false,
      directory: false,
      title: 'Select Master Audio (WAV)',
      filters: [{ name: 'WAV Audio', extensions: ['wav'] }],
    });
    return typeof selected === 'string' ? selected : null;
  },

  pickArtworkImage: async (): Promise<string | null> => {
    const selected = await open({
      multiple: false,
      directory: false,
      title: 'Select Track Artwork',
      filters: [{ name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'webp'] }],
    });
    return typeof selected === 'string' ? selected : null;
  },

  pickRekordboxXml: async (): Promise<string | null> => {
    const selected = await open({
      multiple: false,
      directory: false,
      title: 'Select Exported Rekordbox XML (Read-Only)',
      filters: [{ name: 'Rekordbox XML', extensions: ['xml'] }],
    });
    return typeof selected === 'string' ? selected : null;
  },

  pickExportDestination: async (defaultFilename: string): Promise<string | null> => {
    const selected = await save({
      title: 'Export Rendered MP4',
      defaultPath: defaultFilename,
      filters: [{ name: 'MP4 Video', extensions: ['mp4'] }],
    });
    return selected ?? null;
  },
};

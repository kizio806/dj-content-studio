import { create } from 'zustand';
import type { ToastMessage } from '../../../components/ui/Toast';
import {
  type AppPathsInfoDto,
  type AppSettingsDto,
  type CreateProjectInputDto,
  desktopApi,
  type FolderDto,
  formatIpcError,
  type MediaToolsStatusDto,
  type ProjectDto,
  type RenderEventDto,
  type RenderJobDto,
  type TemplateSpecDto,
  type ThemeConfigDto,
  type UpdateTemplateSettingsInputDto,
  type UpdateTracksInputDto,
} from '../../../lib/desktop-ipc';

export type WorkflowStage = 'media' | 'tracks' | 'sync' | 'template' | 'render';
export type EditableSection = 'tracks' | 'sync' | 'template';

export interface StudioState {
  initialized: boolean;
  projects: ProjectDto[];
  folders: FolderDto[];
  activeProjectId: string | null;
  activeStage: WorkflowStage;
  dirtySections: Partial<Record<EditableSection, boolean>>;
  confirmedStagesByProject: Record<string, Partial<Record<'tracks' | 'template', boolean>>>;
  themes: ThemeConfigDto[];
  templateSpec: TemplateSpecDto | null;
  mediaTools: MediaToolsStatusDto | null;
  appSettings: AppSettingsDto | null;
  appPaths: AppPathsInfoDto | null;
  renderJobs: RenderJobDto[];
  activeRenderJob: RenderJobDto | null;
  busyMessage: string | null;
  errorMessage: string | null;
  toasts: ToastMessage[];

  initialize: () => Promise<void>;
  selectProject: (projectId: string) => Promise<void>;
  clearActiveProject: () => void;
  setActiveStage: (stage: WorkflowStage) => void;
  setSectionDirty: (section: EditableSection, dirty: boolean) => void;
  createProject: (input: CreateProjectInputDto) => Promise<ProjectDto | null>;
  createFolder: (name: string) => Promise<FolderDto | null>;
  renameFolder: (folderId: string, name: string) => Promise<boolean>;
  deleteFolder: (folderId: string) => Promise<boolean>;
  moveProjectToFolder: (projectId: string, folderId: string | null) => Promise<boolean>;
  importCameraVideo: (projectId: string, sourcePath: string) => Promise<boolean>;
  importMasterAudio: (projectId: string, sourcePath: string) => Promise<boolean>;
  saveTracks: (projectId: string, input: UpdateTracksInputDto) => Promise<boolean>;
  importTrackArtwork: (projectId: string, slot: 1 | 2, sourcePath: string) => Promise<boolean>;
  saveSyncOffset: (projectId: string, offsetMs: number) => Promise<boolean>;
  updateTemplateSettings: (
    projectId: string,
    input: UpdateTemplateSettingsInputDto,
  ) => Promise<boolean>;
  startRender: (projectId: string) => Promise<void>;
  cancelRender: (jobId: string) => Promise<void>;
  exportRender: (projectId: string, destPath: string) => Promise<string | null>;
  refreshMediaTools: () => Promise<void>;
  saveSettings: (settings: AppSettingsDto) => Promise<boolean>;
  handleRenderEvent: (event: RenderEventDto) => Promise<void>;
  pushToast: (message: string, tone?: ToastMessage['tone']) => void;
  dismissToast: (id: string) => void;
  clearError: () => void;
}

export const ACTIVE_JOB_STATUSES = ['queued', 'preparing', 'processing', 'validating'];
const TERMINAL_JOB_STATUSES = ['completed', 'failed', 'cancelled', 'interrupted'];

function upsertProject(projects: ProjectDto[], updated: ProjectDto): ProjectDto[] {
  const exists = projects.some((p) => p.id === updated.id);
  return exists ? projects.map((p) => (p.id === updated.id ? updated : p)) : [updated, ...projects];
}

function pickActiveJob(jobs: RenderJobDto[]): RenderJobDto | null {
  return jobs.find((j) => ACTIVE_JOB_STATUSES.includes(j.status)) ?? jobs[0] ?? null;
}

let toastSeq = 0;
const toastTimers = new Map<string, ReturnType<typeof setTimeout>>();

export const useStudioStore = create<StudioState>((set, get) => {
  async function mutateProject(
    action: () => Promise<ProjectDto>,
    options: { busyMessage?: string; rethrow?: boolean; successToast?: string } = {},
  ): Promise<boolean> {
    set({
      errorMessage: null,
      ...(options.busyMessage !== undefined ? { busyMessage: options.busyMessage } : {}),
    });
    try {
      const project = await action();
      set((state) => ({
        projects: upsertProject(state.projects, project),
        ...(options.busyMessage !== undefined ? { busyMessage: null } : {}),
      }));
      if (options.successToast) {
        get().pushToast(options.successToast, 'success');
      }
      return true;
    } catch (err) {
      set({
        errorMessage: formatIpcError(err),
        ...(options.busyMessage !== undefined ? { busyMessage: null } : {}),
      });
      if (options.rethrow) {
        throw err;
      }
      return false;
    }
  }

  return {
    initialized: false,
    projects: [],
    folders: [],
    activeProjectId: null,
    activeStage: 'media',
    dirtySections: {},
    confirmedStagesByProject: {},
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

    clearError: () => set({ errorMessage: null }),

    pushToast: (message, tone = 'success') => {
      const id = `toast-${++toastSeq}`;
      set((state) => ({
        toasts: [...state.toasts.slice(-3), { id, message, tone }],
      }));
      const timer = setTimeout(() => {
        toastTimers.delete(id);
        get().dismissToast(id);
      }, 4000);
      toastTimers.set(id, timer);
    },

    dismissToast: (id) => {
      const timer = toastTimers.get(id);
      if (timer !== undefined) {
        clearTimeout(timer);
        toastTimers.delete(id);
      }
      set((state) => ({
        toasts: state.toasts.filter((t) => t.id !== id),
      }));
    },

    setActiveStage: (stage) =>
      set((state) => {
        if (stage === 'template' && state.activeProjectId) {
          return {
            activeStage: stage,
            confirmedStagesByProject: {
              ...state.confirmedStagesByProject,
              [state.activeProjectId]: {
                ...state.confirmedStagesByProject[state.activeProjectId],
                template: true,
              },
            },
          };
        }
        return { activeStage: stage };
      }),

    setSectionDirty: (section, dirty) =>
      set((state) => {
        if (Boolean(state.dirtySections[section]) === dirty) {
          return state;
        }
        return { dirtySections: { ...state.dirtySections, [section]: dirty } };
      }),

    clearActiveProject: () =>
      set({
        activeProjectId: null,
        dirtySections: {},
        renderJobs: [],
        activeRenderJob: null,
      }),

    initialize: async () => {
      set({ errorMessage: null, busyMessage: 'Loading desktop studio…' });
      try {
        const [themes, projects, folders, templateSpec, mediaTools, appSettings, appPaths] =
          await Promise.all([
            desktopApi.listThemes(),
            desktopApi.listProjects(),
            desktopApi.listFolders(),
            desktopApi.getTransitionTemplateSpec(),
            desktopApi.checkMediaTools(),
            desktopApi.getAppSettings(),
            desktopApi.getAppPaths(),
          ]);

        const firstId = projects[0]?.id ?? null;
        const renderJobs = firstId ? await desktopApi.listProjectRenderJobs(firstId) : [];

        set({
          initialized: true,
          themes,
          projects,
          folders,
          activeProjectId: firstId,
          templateSpec,
          mediaTools,
          appSettings,
          appPaths,
          renderJobs,
          activeRenderJob: pickActiveJob(renderJobs),
          busyMessage: null,
        });
      } catch (err) {
        set({
          initialized: true,
          errorMessage: formatIpcError(err),
          busyMessage: null,
        });
      }
    },

    selectProject: async (projectId) => {
      set({
        activeProjectId: projectId,
        dirtySections: {},
        renderJobs: [],
        activeRenderJob: null,
        errorMessage: null,
      });
      try {
        const jobs = await desktopApi.listProjectRenderJobs(projectId);
        if (get().activeProjectId !== projectId) return;
        set({ renderJobs: jobs, activeRenderJob: pickActiveJob(jobs) });
      } catch (err) {
        if (get().activeProjectId !== projectId) return;
        set({ errorMessage: formatIpcError(err) });
      }
    },

    createProject: async (input) => {
      set({ errorMessage: null, busyMessage: 'Creating project…' });
      try {
        const project = await desktopApi.createProject(input);
        set((state) => ({
          projects: upsertProject(state.projects, project),
          activeProjectId: project.id,
          activeStage: 'media',
          dirtySections: {},
          renderJobs: [],
          activeRenderJob: null,
          busyMessage: null,
        }));
        get().pushToast(`Created project "${project.name}"`, 'success');
        return project;
      } catch (err) {
        set({ errorMessage: formatIpcError(err), busyMessage: null });
        return null;
      }
    },

    createFolder: async (name) => {
      set({ errorMessage: null });
      try {
        const folder = await desktopApi.createFolder(name);
        set((state) => ({
          folders: [...state.folders, folder].sort((a, b) => a.name.localeCompare(b.name)),
        }));
        get().pushToast(`Created folder "${folder.name}"`, 'success');
        return folder;
      } catch (err) {
        set({ errorMessage: formatIpcError(err) });
        return null;
      }
    },

    renameFolder: async (folderId, name) => {
      set({ errorMessage: null });
      try {
        const updated = await desktopApi.renameFolder(folderId, name);
        set((state) => ({
          folders: state.folders
            .map((f) => (f.id === folderId ? updated : f))
            .sort((a, b) => a.name.localeCompare(b.name)),
        }));
        get().pushToast(`Renamed folder to "${updated.name}"`, 'success');
        return true;
      } catch (err) {
        set({ errorMessage: formatIpcError(err) });
        return false;
      }
    },

    deleteFolder: async (folderId) => {
      set({ errorMessage: null });
      try {
        await desktopApi.deleteFolder(folderId);
        set((state) => ({
          folders: state.folders.filter((f) => f.id !== folderId),
          projects: state.projects.map((p) =>
            p.folderId === folderId ? { ...p, folderId: null } : p,
          ),
        }));
        get().pushToast('Folder deleted (projects kept as Unfiled)', 'info');
        return true;
      } catch (err) {
        set({ errorMessage: formatIpcError(err) });
        return false;
      }
    },

    moveProjectToFolder: async (projectId, folderId) =>
      mutateProject(() => desktopApi.moveProjectToFolder(projectId, folderId), {
        successToast: folderId ? 'Moved project to folder' : 'Removed project from folder',
      }),

    importCameraVideo: (projectId, sourcePath) =>
      mutateProject(() => desktopApi.importCameraVideo(projectId, sourcePath), {
        busyMessage: 'Importing and inspecting camera video…',
        successToast: 'Camera video imported',
      }),

    importMasterAudio: (projectId, sourcePath) =>
      mutateProject(() => desktopApi.importMasterAudio(projectId, sourcePath), {
        busyMessage: 'Importing and inspecting master WAV…',
        successToast: 'Master audio WAV imported',
      }),

    saveTracks: async (projectId, input) => {
      const ok = await mutateProject(() => desktopApi.updateTracks(projectId, input), {
        busyMessage: 'Saving track metadata…',
        successToast: 'Track metadata saved',
      });
      if (ok) {
        get().setSectionDirty('tracks', false);
        set((state) => ({
          confirmedStagesByProject: {
            ...state.confirmedStagesByProject,
            [projectId]: { ...state.confirmedStagesByProject[projectId], tracks: true },
          },
        }));
      }
      return ok;
    },

    importTrackArtwork: async (projectId, slot, sourcePath) => {
      const ok = await mutateProject(
        () => desktopApi.importTrackArtwork(projectId, slot, sourcePath),
        {
          busyMessage: `Processing Track ${slot} artwork…`,
          successToast: `Track ${slot} artwork updated`,
        },
      );
      if (ok) {
        set((state) => ({
          confirmedStagesByProject: {
            ...state.confirmedStagesByProject,
            [projectId]: { ...state.confirmedStagesByProject[projectId], tracks: true },
          },
        }));
      }
      return ok;
    },

    saveSyncOffset: async (projectId, offsetMs) => {
      const ok = await mutateProject(() => desktopApi.updateSyncOffset(projectId, offsetMs), {
        rethrow: true,
        successToast: 'Sync offset saved',
      });
      if (ok) {
        get().setSectionDirty('sync', false);
      }
      return ok;
    },

    updateTemplateSettings: async (projectId, input) => {
      const ok = await mutateProject(() => desktopApi.updateTemplateSettings(projectId, input), {
        successToast: 'Template settings updated',
      });
      if (ok) {
        get().setSectionDirty('template', false);
        set((state) => ({
          confirmedStagesByProject: {
            ...state.confirmedStagesByProject,
            [projectId]: { ...state.confirmedStagesByProject[projectId], template: true },
          },
        }));
      }
      return ok;
    },

    startRender: async (projectId) => {
      set({ errorMessage: null });
      try {
        const job = await desktopApi.startRender(projectId);
        set((state) =>
          state.activeProjectId === projectId
            ? {
                activeRenderJob: job,
                renderJobs: [job, ...state.renderJobs.filter((j) => j.id !== job.id)],
              }
            : state,
        );
      } catch (err) {
        set({ errorMessage: formatIpcError(err) });
      }
    },

    cancelRender: async (jobId) => {
      set({ errorMessage: null });
      try {
        const job = await desktopApi.cancelRender(jobId);
        set((state) =>
          state.activeProjectId === job.projectId
            ? {
                activeRenderJob: job,
                renderJobs: state.renderJobs.map((j) => (j.id === job.id ? job : j)),
              }
            : state,
        );
      } catch (err) {
        set({ errorMessage: formatIpcError(err) });
      }
    },

    exportRender: async (projectId, destPath) => {
      set({ errorMessage: null, busyMessage: 'Exporting MP4…' });
      try {
        const exported = await desktopApi.exportRenderOutput(projectId, destPath);
        set({ busyMessage: null });
        get().pushToast('MP4 exported successfully', 'success');
        return exported;
      } catch (err) {
        set({ errorMessage: formatIpcError(err), busyMessage: null });
        return null;
      }
    },

    refreshMediaTools: async () => {
      try {
        const mediaTools = await desktopApi.checkMediaTools();
        set({ mediaTools });
      } catch (err) {
        set({ errorMessage: formatIpcError(err) });
      }
    },

    saveSettings: async (settings) => {
      set({ errorMessage: null, busyMessage: 'Saving settings…' });
      try {
        const saved = await desktopApi.updateAppSettings(settings);
        const mediaTools = await desktopApi.checkMediaTools();
        set({ appSettings: saved, mediaTools, busyMessage: null });
        get().pushToast('Settings saved', 'success');
        return true;
      } catch (err) {
        set({ errorMessage: formatIpcError(err), busyMessage: null });
        return false;
      }
    },

    handleRenderEvent: async (event) => {
      if (get().activeProjectId !== event.projectId) return;

      const patchJob = (job: RenderJobDto): RenderJobDto =>
        job.id === event.jobId
          ? {
              ...job,
              status: event.status,
              progressPercent: event.progressPercent,
              stage: event.stage,
              errorMessage: event.errorMessage ?? null,
            }
          : job;

      set((prev) => ({
        activeRenderJob: prev.activeRenderJob ? patchJob(prev.activeRenderJob) : null,
        renderJobs: prev.renderJobs.map(patchJob),
      }));

      if (TERMINAL_JOB_STATUSES.includes(event.status)) {
        try {
          const [project, jobs] = await Promise.all([
            desktopApi.getProject(event.projectId),
            desktopApi.listProjectRenderJobs(event.projectId),
          ]);
          set((prev) => ({
            projects: upsertProject(prev.projects, project),
            ...(prev.activeProjectId === event.projectId
              ? {
                  renderJobs: jobs,
                  activeRenderJob: jobs.find((j) => j.id === event.jobId) ?? jobs[0] ?? null,
                }
              : {}),
          }));
        } catch (err) {
          set({ errorMessage: formatIpcError(err) });
        }
      }
    },
  };
});

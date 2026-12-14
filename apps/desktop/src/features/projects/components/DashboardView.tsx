import { useNavigate } from '@tanstack/react-router';
import {
  ArrowRight,
  Disc3,
  Film,
  Folder,
  FolderOpen,
  FolderPlus,
  Music,
  Pencil,
  Plus,
  RefreshCw,
  Search,
  Trash2,
} from 'lucide-react';
import { useMemo, useState } from 'react';
import { z } from 'zod';
import { Alert } from '../../../components/ui/Alert';
import { Button } from '../../../components/ui/Button';
import { Card } from '../../../components/ui/Card';
import { Dialog } from '../../../components/ui/Dialog';
import { EmptyState } from '../../../components/ui/EmptyState';
import { FieldError, FieldLabel, SelectInput, TextInput } from '../../../components/ui/Input';
import { StatusBadge } from '../../../components/ui/StatusBadge';
import {
  buildMediaUrl,
  type CreateProjectInputDto,
  type FolderDto,
  type ProjectDto,
} from '../../../lib/desktop-ipc';
import { formatDateTime, formatDuration } from '../../../lib/utils';
import { useStudioStore } from '../../studio/model/studioStore';
import { CreateProjectDialog } from './CreateProjectDialog';

type FilterKind = 'all' | 'rendered' | 'in_progress';
type FolderFilter = 'all' | 'unfiled' | string;

export function DashboardView() {
  const navigate = useNavigate();
  const initialized = useStudioStore((s) => s.initialized);
  const projects = useStudioStore((s) => s.projects);
  const folders = useStudioStore((s) => s.folders);
  const activeProjectId = useStudioStore((s) => s.activeProjectId);
  const dirtySections = useStudioStore((s) => s.dirtySections);
  const themes = useStudioStore((s) => s.themes);
  const errorMessage = useStudioStore((s) => s.errorMessage);
  const initialize = useStudioStore((s) => s.initialize);
  const selectProject = useStudioStore((s) => s.selectProject);
  const createProject = useStudioStore((s) => s.createProject);
  const createFolder = useStudioStore((s) => s.createFolder);
  const renameFolder = useStudioStore((s) => s.renameFolder);
  const deleteFolder = useStudioStore((s) => s.deleteFolder);
  const moveProjectToFolder = useStudioStore((s) => s.moveProjectToFolder);

  const [createOpen, setCreateOpen] = useState(false);
  const [searchQuery, setSearchQuery] = useState('');
  const [filterKind, setFilterKind] = useState<FilterKind>('all');
  const [folderFilter, setFolderFilter] = useState<FolderFilter>('all');
  const [pendingSwitchId, setPendingSwitchId] = useState<string | null>(null);
  const [openingProjectId, setOpeningProjectId] = useState<string | null>(null);

  const [folderModalOpen, setFolderModalOpen] = useState(false);
  const [editingFolder, setEditingFolder] = useState<FolderDto | null>(null);
  const [folderNameInput, setFolderNameInput] = useState('');
  const [folderInputError, setFolderInputError] = useState<string | null>(null);
  const [deletingFolder, setDeletingFolder] = useState<FolderDto | null>(null);

  const hasUnsavedChanges = Object.values(dirtySections).some(Boolean);

  const existingProjectNames = useMemo(() => projects.map((p) => p.name), [projects]);

  const folderCounts = useMemo(() => {
    const counts = new Map<string, number>();
    let unfiled = 0;
    for (const p of projects) {
      if (p.folderId) {
        counts.set(p.folderId, (counts.get(p.folderId) ?? 0) + 1);
      } else {
        unfiled += 1;
      }
    }
    return { counts, unfiled };
  }, [projects]);

  const filteredProjects = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    return projects.filter((p) => {
      if (folderFilter === 'unfiled' && p.folderId !== null) return false;
      if (folderFilter !== 'all' && folderFilter !== 'unfiled' && p.folderId !== folderFilter) {
        return false;
      }
      if (filterKind === 'rendered' && p.status !== 'rendered') return false;
      if (filterKind === 'in_progress' && p.status === 'rendered') return false;
      if (!q) return true;
      const trackText = p.tracks
        .map((t) => t.title)
        .join(' ')
        .toLowerCase();
      return p.name.toLowerCase().includes(q) || trackText.includes(q);
    });
  }, [projects, searchQuery, filterKind, folderFilter]);

  const openProjectInWorkspace = async (projectId: string) => {
    if (openingProjectId) return;
    setOpeningProjectId(projectId);
    try {
      await selectProject(projectId);
      void navigate({ to: '/project' });
    } finally {
      setOpeningProjectId(null);
    }
  };

  const handleRequestOpen = (projectId: string) => {
    if (activeProjectId && activeProjectId !== projectId && hasUnsavedChanges) {
      setPendingSwitchId(projectId);
      return;
    }
    void openProjectInWorkspace(projectId);
  };

  const handleConfirmSwitch = async () => {
    if (!pendingSwitchId) return;
    const nextId = pendingSwitchId;
    setPendingSwitchId(null);
    await openProjectInWorkspace(nextId);
  };

  const handleCreate = async (input: CreateProjectInputDto) => {
    const created = await createProject(input);
    if (created) {
      setCreateOpen(false);
      void navigate({ to: '/project' });
    }
  };

  const openNewFolderModal = () => {
    setEditingFolder(null);
    setFolderNameInput('');
    setFolderInputError(null);
    setFolderModalOpen(true);
  };

  const openRenameFolderModal = (folder: FolderDto) => {
    setEditingFolder(folder);
    setFolderNameInput(folder.name);
    setFolderInputError(null);
    setFolderModalOpen(true);
  };

  const folderNameSchema = z
    .string()
    .trim()
    .min(1, 'Folder name is required')
    .max(60, 'Folder name must be 60 characters or fewer');

  const handleFolderSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    const parsed = folderNameSchema.safeParse(folderNameInput);
    if (!parsed.success) {
      setFolderInputError(parsed.error.issues[0]?.message ?? 'Invalid folder name');
      return;
    }
    const trimmed = parsed.data;
    const duplicate = folders.some(
      (f) => f.id !== editingFolder?.id && f.name.trim().toLowerCase() === trimmed.toLowerCase(),
    );
    if (duplicate) {
      setFolderInputError('A folder with this name already exists');
      return;
    }

    if (editingFolder) {
      const ok = await renameFolder(editingFolder.id, trimmed);
      if (ok) {
        setFolderModalOpen(false);
      }
    } else {
      const created = await createFolder(trimmed);
      if (created) {
        setFolderModalOpen(false);
        setFolderFilter(created.id);
      }
    }
  };

  const handleConfirmDeleteFolder = async () => {
    if (!deletingFolder) return;
    const targetId = deletingFolder.id;
    const ok = await deleteFolder(targetId);
    setDeletingFolder(null);
    if (ok && folderFilter === targetId) {
      setFolderFilter('all');
    }
  };

  const activeFolderObj =
    folderFilter !== 'all' && folderFilter !== 'unfiled'
      ? (folders.find((f) => f.id === folderFilter) ?? null)
      : null;

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-4 border-b border-border-subtle pb-5">
        <div>
          <h1 className="text-xl font-semibold tracking-tight text-primary">Projects</h1>
          <p className="mt-1 text-xs text-secondary">
            Manage local DJ performance workspaces and organize sets into folders.
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <Button variant="secondary" onClick={openNewFolderModal}>
            <FolderPlus className="h-4 w-4" aria-hidden="true" />
            New Folder
          </Button>
          <Button variant="accent" onClick={() => setCreateOpen(true)}>
            <Plus className="h-4 w-4" aria-hidden="true" />
            New Project
          </Button>
        </div>
      </div>

      {initialized && (folders.length > 0 || projects.length > 0) && (
        <div
          className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-border-default bg-panel px-3 py-2.5"
          aria-label="Project folders"
        >
          <div className="flex flex-wrap items-center gap-1.5">
            <Button
              size="sm"
              variant={folderFilter === 'all' ? 'secondary' : 'ghost'}
              onClick={() => setFolderFilter('all')}
            >
              All ({projects.length})
            </Button>
            <Button
              size="sm"
              variant={folderFilter === 'unfiled' ? 'secondary' : 'ghost'}
              onClick={() => setFolderFilter('unfiled')}
            >
              Unfiled ({folderCounts.unfiled})
            </Button>
            {folders.map((folder) => {
              const count = folderCounts.counts.get(folder.id) ?? 0;
              const selected = folderFilter === folder.id;
              return (
                <Button
                  key={folder.id}
                  size="sm"
                  variant={selected ? 'secondary' : 'ghost'}
                  onClick={() => setFolderFilter(folder.id)}
                >
                  <Folder className="h-3.5 w-3.5" aria-hidden="true" />
                  <span>
                    {folder.name} ({count})
                  </span>
                </Button>
              );
            })}
          </div>

          {activeFolderObj && (
            <div className="flex items-center gap-1">
              <Button
                size="sm"
                variant="ghost"
                aria-label={`Rename folder ${activeFolderObj.name}`}
                onClick={() => openRenameFolderModal(activeFolderObj)}
              >
                <Pencil className="h-3.5 w-3.5" aria-hidden="true" />
                Rename
              </Button>
              <Button
                size="sm"
                variant="ghost"
                aria-label={`Delete folder ${activeFolderObj.name}`}
                onClick={() => setDeletingFolder(activeFolderObj)}
              >
                <Trash2 className="h-3.5 w-3.5 text-rose-400" aria-hidden="true" />
                Delete
              </Button>
            </div>
          )}
        </div>
      )}

      {!initialized && (
        <Card>
          <p className="text-sm text-secondary">Loading local project library…</p>
        </Card>
      )}

      {initialized && errorMessage && projects.length === 0 && (
        <Alert tone="error">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <span>
              Unable to load local projects cleanly. Retry after resolving the error above.
            </span>
            <Button variant="secondary" size="sm" onClick={() => void initialize()}>
              <RefreshCw className="h-3.5 w-3.5" aria-hidden="true" />
              Retry
            </Button>
          </div>
        </Alert>
      )}

      {initialized && projects.length === 0 && (
        <EmptyState
          icon={FolderOpen}
          title="No projects in your studio library yet"
          description="Create a project to import a camera video, align a master WAV audio recording, configure track cover overlays, and render a 9:16 MP4 locally."
          action={
            <Button variant="accent" onClick={() => setCreateOpen(true)}>
              <Plus className="h-4 w-4" aria-hidden="true" />
              Create Your First Project
            </Button>
          }
        />
      )}

      {initialized && projects.length > 0 && (
        <div className="space-y-4">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="relative w-full max-w-xs">
              <Search
                className="pointer-events-none absolute left-3 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-muted"
                aria-hidden="true"
              />
              <TextInput
                aria-label="Filter projects"
                placeholder="Search by project or track title…"
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                className="pl-8 text-xs"
              />
            </div>

            <div className="flex items-center gap-1.5" role="group" aria-label="Status filter">
              {(
                [
                  ['all', 'All'],
                  ['in_progress', 'In Progress'],
                  ['rendered', 'Rendered'],
                ] as const
              ).map(([key, label]) => (
                <Button
                  key={key}
                  size="sm"
                  variant={filterKind === key ? 'secondary' : 'ghost'}
                  onClick={() => setFilterKind(key)}
                >
                  {label}
                </Button>
              ))}
            </div>
          </div>

          {filteredProjects.length === 0 ? (
            <Card>
              <p className="text-sm text-secondary">
                {searchQuery.trim()
                  ? `No projects match "${searchQuery}".`
                  : 'No projects in this folder yet.'}
              </p>
            </Card>
          ) : (
            <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
              {filteredProjects.map((project) => (
                <ProjectLibraryCard
                  key={project.id}
                  project={project}
                  folders={folders}
                  isActive={project.id === activeProjectId}
                  onOpen={() => handleRequestOpen(project.id)}
                  onMoveToFolder={(nextFolderId) =>
                    void moveProjectToFolder(project.id, nextFolderId)
                  }
                />
              ))}
            </div>
          )}
        </div>
      )}

      <CreateProjectDialog
        open={createOpen}
        onClose={() => setCreateOpen(false)}
        themes={themes}
        folders={folders}
        defaultFolderId={activeFolderObj?.id ?? null}
        existingProjectNames={existingProjectNames}
        onCreateProject={handleCreate}
      />

      <Dialog
        open={folderModalOpen}
        onClose={() => setFolderModalOpen(false)}
        title={editingFolder ? 'Rename Folder' : 'New Project Folder'}
        description="Group related DJ sets together. Deleting a folder later never deletes its projects."
      >
        <form onSubmit={(e) => void handleFolderSubmit(e)} className="space-y-4">
          <div>
            <FieldLabel htmlFor="folder-name-input">Folder name</FieldLabel>
            <TextInput
              id="folder-name-input"
              placeholder="e.g. Festival Reels 2026"
              autoFocus
              value={folderNameInput}
              onChange={(e) => {
                setFolderNameInput(e.target.value);
                setFolderInputError(null);
              }}
            />
            <FieldError message={folderInputError ?? undefined} />
          </div>
          <div className="flex justify-end gap-2 pt-2">
            <Button variant="secondary" onClick={() => setFolderModalOpen(false)}>
              Cancel
            </Button>
            <Button type="submit" variant="accent">
              {editingFolder ? 'Save Folder' : 'Create Folder'}
            </Button>
          </div>
        </form>
      </Dialog>

      <Dialog
        open={Boolean(deletingFolder)}
        onClose={() => setDeletingFolder(null)}
        title="Delete Folder"
        description={
          deletingFolder
            ? `Delete "${deletingFolder.name}"? All projects inside remain safe and move back to Unfiled.`
            : undefined
        }
      >
        <div className="flex justify-end gap-2 pt-2">
          <Button variant="secondary" onClick={() => setDeletingFolder(null)}>
            Cancel
          </Button>
          <Button variant="danger" onClick={() => void handleConfirmDeleteFolder()}>
            Delete Folder
          </Button>
        </div>
      </Dialog>

      <Dialog
        open={Boolean(pendingSwitchId)}
        onClose={() => setPendingSwitchId(null)}
        title="Unsaved Changes in Current Project"
        description="Switching to another project will discard unsaved form or offset edits in the current workspace."
      >
        <div className="flex justify-end gap-2 pt-2">
          <Button variant="secondary" onClick={() => setPendingSwitchId(null)}>
            Keep Editing
          </Button>
          <Button variant="danger" onClick={() => void handleConfirmSwitch()}>
            Discard & Switch
          </Button>
        </div>
      </Dialog>
    </div>
  );
}

function ProjectLibraryCard({
  project,
  folders,
  isActive,
  onOpen,
  onMoveToFolder,
}: {
  project: ProjectDto;
  folders: FolderDto[];
  isActive: boolean;
  onOpen: () => void;
  onMoveToFolder: (folderId: string | null) => void;
}) {
  const track1 = project.tracks.find((t) => t.slot === 1);
  const track2 = project.tracks.find((t) => t.slot === 2);
  const hasArtwork1 = Boolean(track1?.artworkRelativePath);

  return (
    <Card
      className={
        isActive
          ? 'flex flex-col justify-between border-accent/60 bg-panel transition-colors'
          : 'flex flex-col justify-between transition-colors hover:border-border-strong'
      }
    >
      <div>
        <div className="flex items-start gap-3">
          <div className="h-12 w-12 shrink-0 overflow-hidden rounded-md border border-border-default bg-panel-alt">
            {hasArtwork1 ? (
              <img
                src={buildMediaUrl(project.id, 'artwork1', { cacheBust: project.updatedAt })}
                alt={track1?.title ?? project.name}
                className="h-full w-full object-cover"
              />
            ) : (
              <div className="flex h-full w-full items-center justify-center text-muted">
                <Disc3 className="h-5 w-5" aria-hidden="true" />
              </div>
            )}
          </div>

          <div className="min-w-0 flex-1">
            <div className="flex items-center justify-between gap-2">
              <h2 className="truncate text-sm font-semibold text-primary">{project.name}</h2>
            </div>
            <div className="mt-1 flex flex-wrap items-center gap-2">
              <StatusBadge status={project.status} />
              {isActive && <span className="text-[11px] font-medium text-accent">Active</span>}
            </div>
          </div>
        </div>

        <div className="mt-4 space-y-1.5 border-t border-border-subtle pt-3 text-xs text-secondary">
          <p className="truncate">
            {track1?.title ?? 'Track 1'} &rarr; {track2?.title ?? 'Track 2'}
          </p>
          <div className="flex flex-wrap items-center gap-3 text-[11px] text-muted tabular-nums">
            <span className="inline-flex items-center gap-1">
              <Film className="h-3 w-3" aria-hidden="true" />
              {project.cameraVideo
                ? formatDuration(project.cameraVideo.metadata.durationSeconds)
                : 'No video'}
            </span>
            <span className="inline-flex items-center gap-1">
              <Music className="h-3 w-3" aria-hidden="true" />
              {project.masterAudio
                ? `${Math.round(project.masterAudio.metadata.sampleRate / 1000)} kHz`
                : 'No WAV'}
            </span>
          </div>
          <p className="text-[11px] text-muted">Updated {formatDateTime(project.updatedAt)}</p>
        </div>
      </div>

      <div className="mt-4 flex flex-wrap items-center justify-between gap-2 border-t border-border-subtle pt-3">
        {folders.length > 0 ? (
          <SelectInput
            aria-label={`Folder for ${project.name}`}
            value={project.folderId ?? ''}
            onChange={(e) => onMoveToFolder(e.target.value ? e.target.value : null)}
            className="h-8 w-auto max-w-[140px] py-1 text-[11px]"
          >
            <option value="">Unfiled</option>
            {folders.map((folder) => (
              <option key={folder.id} value={folder.id}>
                {folder.name}
              </option>
            ))}
          </SelectInput>
        ) : (
          <span />
        )}
        <Button size="sm" variant={isActive ? 'accent' : 'secondary'} onClick={onOpen}>
          Open Studio
          <ArrowRight className="h-3.5 w-3.5" aria-hidden="true" />
        </Button>
      </div>
    </Card>
  );
}

import { zodResolver } from '@hookform/resolvers/zod';
import { useEffect, useMemo } from 'react';
import { useForm } from 'react-hook-form';
import { z } from 'zod';
import { Button } from '../../../components/ui/Button';
import { Dialog } from '../../../components/ui/Dialog';
import { FieldError, FieldLabel, SelectInput, TextInput } from '../../../components/ui/Input';
import type { CreateProjectInputDto, FolderDto, ThemeConfigDto } from '../../../lib/desktop-ipc';

interface CreateProjectValues {
  name: string;
  themeId: string;
  folderId: string;
}

interface CreateProjectDialogProps {
  open: boolean;
  onClose: () => void;
  themes: ThemeConfigDto[];
  folders?: FolderDto[];
  defaultFolderId?: string | null;
  existingProjectNames?: string[];
  onCreateProject: (input: CreateProjectInputDto) => Promise<void>;
}

export function CreateProjectDialog({
  open,
  onClose,
  themes,
  folders = [],
  defaultFolderId = null,
  existingProjectNames = [],
  onCreateProject,
}: CreateProjectDialogProps) {
  const defaultThemeId = themes[0]?.id ?? 'default';

  const schema = useMemo(() => {
    const normalizedExisting = new Set(existingProjectNames.map((n) => n.trim().toLowerCase()));
    return z.object({
      name: z
        .string()
        .trim()
        .min(1, 'Project name is required')
        .max(80, 'Project name must be 80 characters or fewer')
        .refine(
          (val) => !normalizedExisting.has(val.toLowerCase()),
          'A project with this name already exists. Choose a unique name.',
        ),
      themeId: z.string().min(1),
      folderId: z.string(),
    });
  }, [existingProjectNames]);

  const {
    register,
    handleSubmit,
    reset,
    formState: { errors, isSubmitting },
  } = useForm<CreateProjectValues>({
    resolver: zodResolver(schema),
    defaultValues: {
      name: '',
      themeId: defaultThemeId,
      folderId: defaultFolderId ?? '',
    },
  });

  useEffect(() => {
    if (open) {
      reset({
        name: '',
        themeId: themes[0]?.id ?? 'default',
        folderId: defaultFolderId ?? '',
      });
    }
  }, [open, themes, defaultFolderId, reset]);

  const submit = handleSubmit(async (values) => {
    await onCreateProject({
      name: values.name,
      themeId: values.themeId,
      templateId: 'transition',
      folderId: values.folderId ? values.folderId : null,
    });
  });

  return (
    <Dialog
      open={open}
      onClose={onClose}
      title="New DJ Video Project"
      description="Create a unique local project workspace to import recordings, configure top cover overlays, and render a 9:16 MP4."
    >
      <form onSubmit={(e) => void submit(e)} className="space-y-4">
        <div>
          <FieldLabel htmlFor="create-project-name">Project name</FieldLabel>
          <TextInput
            id="create-project-name"
            placeholder="e.g. Saturday Warehouse Set"
            autoFocus
            {...register('name')}
          />
          <FieldError message={errors.name?.message} />
        </div>

        <div>
          <FieldLabel htmlFor="create-project-folder">Folder (optional)</FieldLabel>
          <SelectInput id="create-project-folder" {...register('folderId')}>
            <option value="">Unfiled (No Folder)</option>
            {folders.map((folder) => (
              <option key={folder.id} value={folder.id}>
                {folder.name}
              </option>
            ))}
          </SelectInput>
        </div>

        <div>
          <FieldLabel htmlFor="create-project-theme">Overlay palette</FieldLabel>
          <SelectInput id="create-project-theme" {...register('themeId')}>
            {themes.length > 0 ? (
              themes.map((t) => (
                <option key={t.id} value={t.id}>
                  {t.name}
                </option>
              ))
            ) : (
              <option value="default">Studio Default</option>
            )}
          </SelectInput>
        </div>

        <div className="flex items-center justify-end gap-2 pt-2">
          <Button variant="secondary" onClick={onClose} disabled={isSubmitting}>
            Cancel
          </Button>
          <Button type="submit" variant="accent" disabled={isSubmitting}>
            {isSubmitting ? 'Creating…' : 'Create Project'}
          </Button>
        </div>
      </form>
    </Dialog>
  );
}

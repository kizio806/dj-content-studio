import { zodResolver } from '@hookform/resolvers/zod';
import { Disc3, Image as ImageIcon, Lock, Search } from 'lucide-react';
import { useEffect, useMemo, useState } from 'react';
import { useForm } from 'react-hook-form';
import { z } from 'zod';
import { Alert } from '../../../components/ui/Alert';
import { Button } from '../../../components/ui/Button';
import { Card, PanelHeader, SubCard } from '../../../components/ui/Card';
import { FieldError, FieldLabel, TextInput } from '../../../components/ui/Input';
import {
  buildMediaUrl,
  desktopApi,
  formatIpcError,
  type ProjectDto,
  type RekordboxTrackDto,
  type UpdateTracksInputDto,
} from '../../../lib/desktop-ipc';

const tracksFormSchema = z.object({
  track1Title: z.string().trim().min(1, 'Track 1 title is required').max(120),
  track2Title: z.string().trim().min(1, 'Track 2 title is required').max(120),
});

type TracksFormValues = z.infer<typeof tracksFormSchema>;

interface TrackEditorSectionProps {
  project: ProjectDto;
  onSaveTracks: (projectId: string, input: UpdateTracksInputDto) => Promise<boolean>;
  onImportArtwork: (projectId: string, slot: 1 | 2, sourcePath: string) => Promise<boolean>;
  onDirtyChange?: (dirty: boolean) => void;
}

export function TrackEditorSection({
  project,
  onSaveTracks,
  onImportArtwork,
  onDirtyChange,
}: TrackEditorSectionProps) {
  const t1 = project.tracks.find((t) => t.slot === 1);
  const t2 = project.tracks.find((t) => t.slot === 2);

  const [rekordboxTracks, setRekordboxTracks] = useState<RekordboxTrackDto[]>([]);
  const [rekordboxFilter, setRekordboxFilter] = useState('');
  const [rekordboxError, setRekordboxError] = useState<string | null>(null);

  const {
    register,
    handleSubmit,
    reset,
    setValue,
    formState: { errors, isSubmitting, isDirty },
  } = useForm<TracksFormValues>({
    resolver: zodResolver(tracksFormSchema),
    defaultValues: {
      track1Title: t1?.title ?? 'Track 1',
      track2Title: t2?.title ?? 'Track 2',
    },
  });

  useEffect(() => {
    reset({
      track1Title: t1?.title ?? 'Track 1',
      track2Title: t2?.title ?? 'Track 2',
    });
    setRekordboxTracks([]);
    setRekordboxFilter('');
    setRekordboxError(null);
  }, [project.id, t1?.title, t2?.title, reset]);

  useEffect(() => {
    onDirtyChange?.(isDirty);
  }, [isDirty, onDirtyChange]);

  const filteredRekordbox = useMemo(() => {
    const q = rekordboxFilter.trim().toLowerCase();
    const list = q
      ? rekordboxTracks.filter(
          (t) => t.title.toLowerCase().includes(q) || (t.artist ?? '').toLowerCase().includes(q),
        )
      : rekordboxTracks;
    return list.slice(0, 50);
  }, [rekordboxTracks, rekordboxFilter]);

  const submit = handleSubmit(async (values) => {
    const ok = await onSaveTracks(project.id, {
      tracks: [
        {
          slot: 1,
          title: values.track1Title,
          artist: null,
        },
        {
          slot: 2,
          title: values.track2Title,
          artist: null,
        },
      ],
    });
    if (ok) {
      reset(values);
    }
  });

  const handlePickArt = async (slot: 1 | 2) => {
    const selected = await desktopApi.pickArtworkImage();
    if (selected) {
      await onImportArtwork(project.id, slot, selected);
    }
  };

  const handleReadRekordboxXml = async () => {
    setRekordboxError(null);
    const xmlPath = await desktopApi.pickRekordboxXml();
    if (!xmlPath) return;
    try {
      const tracks = await desktopApi.readRekordboxCollection(xmlPath);
      setRekordboxTracks(tracks);
      setRekordboxFilter('');
    } catch (err) {
      setRekordboxError(formatIpcError(err));
    }
  };

  const applyRekordboxTrack = (slot: 1 | 2, track: RekordboxTrackDto) => {
    const opts = { shouldDirty: true, shouldValidate: true };
    if (slot === 1) {
      setValue('track1Title', track.title, opts);
    } else {
      setValue('track2Title', track.title, opts);
    }
  };

  return (
    <Card>
      <PanelHeader
        title="2. Track Titles & Artwork"
        description="Configure the two square covers and track titles overlaid at the top of your 1080×1920 video."
        badge={
          isDirty ? (
            <span className="rounded border border-amber-700/80 bg-amber-950/50 px-2 py-0.5 text-[11px] font-medium text-amber-300">
              Unsaved changes
            </span>
          ) : undefined
        }
        actions={
          <Button variant="secondary" size="sm" onClick={() => void handleReadRekordboxXml()}>
            <Disc3 className="h-3.5 w-3.5" aria-hidden="true" />
            Load Rekordbox XML (Read-Only)
          </Button>
        }
      />

      {rekordboxError && (
        <Alert tone="error" className="mb-4">
          {rekordboxError}
        </Alert>
      )}

      {rekordboxTracks.length > 0 && (
        <SubCard className="mb-5">
          <div className="mb-3 flex flex-wrap items-center justify-between gap-3">
            <div className="flex items-center gap-2">
              <Lock className="h-3.5 w-3.5 text-emerald-400" aria-hidden="true" />
              <span className="text-xs font-medium text-primary">
                Rekordbox XML Inspection ({rekordboxTracks.length} tracks) — Read-Only
              </span>
            </div>
            <div className="flex items-center gap-2">
              <div className="relative">
                <Search
                  className="pointer-events-none absolute left-2.5 top-1/2 h-3 w-3 -translate-y-1/2 text-muted"
                  aria-hidden="true"
                />
                <TextInput
                  aria-label="Filter Rekordbox tracks"
                  placeholder="Filter title or artist…"
                  value={rekordboxFilter}
                  onChange={(e) => setRekordboxFilter(e.target.value)}
                  className="h-8 w-52 pl-7 text-xs"
                />
              </div>
              <Button variant="ghost" size="sm" onClick={() => setRekordboxTracks([])}>
                Close list
              </Button>
            </div>
          </div>

          <div className="max-h-52 divide-y divide-border-subtle overflow-y-auto rounded border border-border-default bg-app text-xs">
            {filteredRekordbox.map((rb) => (
              <div
                key={rb.trackId}
                className="flex flex-wrap items-center justify-between gap-2 px-3 py-2"
              >
                <div className="min-w-0 flex-1">
                  <p className="truncate font-medium text-primary">{rb.title}</p>
                  <p className="truncate text-muted">
                    {rb.artist ?? 'Unknown Artist'}
                    {rb.bpm ? ` · ${rb.bpm} BPM` : ''}
                  </p>
                </div>
                <div className="flex shrink-0 gap-1.5">
                  <Button size="sm" variant="secondary" onClick={() => applyRekordboxTrack(1, rb)}>
                    Use as Track 1
                  </Button>
                  <Button size="sm" variant="secondary" onClick={() => applyRekordboxTrack(2, rb)}>
                    Use as Track 2
                  </Button>
                </div>
              </div>
            ))}
          </div>
        </SubCard>
      )}

      <form onSubmit={(e) => void submit(e)} className="space-y-5">
        <div className="grid gap-5 lg:grid-cols-2">
          {([1, 2] as const).map((slot) => {
            const track = slot === 1 ? t1 : t2;
            const titleKey = slot === 1 ? 'track1Title' : 'track2Title';
            const titleErr = errors[titleKey]?.message;
            const hasArt = Boolean(track?.artworkRelativePath);

            return (
              <SubCard key={slot} className="space-y-4">
                <div className="flex items-start justify-between gap-3">
                  <div>
                    <h3 className="text-sm font-medium text-primary">
                      Track {slot} {slot === 1 ? '(Outgoing)' : '(Incoming)'}
                    </h3>
                    <p className="text-[11px] text-muted">
                      PNG, JPG, or WebP &middot; Normalized to 440×440 PNG
                    </p>
                  </div>
                  <Button variant="secondary" size="sm" onClick={() => void handlePickArt(slot)}>
                    <ImageIcon className="h-3.5 w-3.5" aria-hidden="true" />
                    {hasArt ? 'Replace Artwork' : 'Select Artwork'}
                  </Button>
                </div>

                <div className="flex items-center gap-4">
                  <div className="h-20 w-20 shrink-0 overflow-hidden rounded-md border border-border-default bg-app">
                    {hasArt ? (
                      <img
                        src={buildMediaUrl(project.id, slot === 1 ? 'artwork1' : 'artwork2', {
                          cacheBust: project.updatedAt,
                        })}
                        alt={`Track ${slot} artwork`}
                        className="h-full w-full object-cover"
                      />
                    ) : (
                      <div className="flex h-full w-full items-center justify-center text-xs font-semibold text-muted">
                        0{slot}
                      </div>
                    )}
                  </div>
                  <div className="text-xs text-secondary">
                    <p className="font-medium text-primary">
                      {hasArt ? '440×440 PNG normalized' : 'No artwork imported'}
                    </p>
                    <p className="mt-1 text-[11px] text-muted">
                      {hasArt
                        ? 'Square cover is ready for overlay compositing.'
                        : `Fallback badge "0${slot}" is used if no artwork is selected.`}
                    </p>
                  </div>
                </div>

                <div className="space-y-3">
                  <div>
                    <FieldLabel htmlFor={`track-${slot}-title`}>Track {slot} Title</FieldLabel>
                    <TextInput id={`track-${slot}-title`} {...register(titleKey)} />
                    <FieldError message={titleErr} />
                  </div>
                </div>
              </SubCard>
            );
          })}
        </div>

        <div className="flex items-center justify-between gap-4 border-t border-border-subtle pt-4">
          <p className="text-xs text-muted">
            {isDirty
              ? 'Save Track Metadata before moving to final rendering.'
              : 'Track metadata is saved to local project storage.'}
          </p>
          <Button type="submit" variant="accent" disabled={isSubmitting}>
            Save Tracks
          </Button>
        </div>
      </form>
    </Card>
  );
}

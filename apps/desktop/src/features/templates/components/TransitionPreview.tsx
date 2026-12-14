import {
  buildMediaUrl,
  type ProjectDto,
  type TemplateSpecDto,
  type ThemeConfigDto,
} from '../../../lib/desktop-ipc';

interface TransitionPreviewProps {
  project: ProjectDto;
  theme: ThemeConfigDto | undefined;
  templateSpec?: TemplateSpecDto | null;
}

export function TransitionPreview({ project, theme, templateSpec }: TransitionPreviewProps) {
  const palette = theme?.palette ?? {
    background: '#0E0F12',
    surface: '#181A20',
    textPrimary: '#F4F4F6',
    textSecondary: '#A1A7B3',
    accent: '#E5E7EB',
    border: '#2A2E38',
  };
  const track1 = project.tracks.find((t) => t.slot === 1);
  const track2 = project.tracks.find((t) => t.slot === 2);

  const frameWidth = templateSpec?.videoRegion.width ?? 1080;
  const frameHeight = templateSpec?.videoRegion.height ?? 1920;

  return (
    <div
      className="relative mx-auto flex aspect-[9/16] w-64 flex-col overflow-hidden rounded-lg border bg-black text-xs shadow-xl"
      style={{
        borderColor: palette.border,
        fontFamily: theme?.typography.fontFamily,
      }}
    >
      {/* Full-frame vertical video layer underneath */}
      <div className="flex flex-1 flex-col items-center justify-center bg-gradient-to-b from-zinc-900/90 via-black to-zinc-950 px-4 pt-24 text-center text-[11px] text-secondary">
        <span>{project.cameraVideo ? '9:16 Full-Frame Camera Video' : 'No Camera Video'}</span>
        <span className="mt-1 text-[10px] text-muted tabular-nums">
          {frameWidth}×{frameHeight} full-frame + top overlay
        </span>
      </div>

      {/* Transparent top overlay: 2 covers + title only below each cover */}
      <div
        className="pointer-events-none absolute inset-x-0 top-0 p-3"
        style={{
          background: `linear-gradient(180deg, ${palette.background}b8 0%, ${palette.background}57 72%, transparent 100%)`,
        }}
      >
        <div className="grid grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] items-start gap-2">
          {[track1, track2].map((track, idx) => {
            const slot = (idx + 1) as 1 | 2;
            const hasArt = Boolean(track?.artworkRelativePath);
            return (
              <div
                key={slot}
                className={
                  slot === 2
                    ? 'col-start-3 flex min-w-0 flex-col items-center text-center'
                    : 'col-start-1 flex min-w-0 flex-col items-center text-center'
                }
              >
                <div
                  className="aspect-square w-full overflow-hidden rounded border"
                  style={{ backgroundColor: palette.surface, borderColor: palette.border }}
                >
                  {hasArt ? (
                    <img
                      src={buildMediaUrl(project.id, slot === 1 ? 'artwork1' : 'artwork2', {
                        cacheBust: project.updatedAt,
                      })}
                      alt={track?.title ?? `Track ${slot}`}
                      className="h-full w-full object-cover"
                    />
                  ) : (
                    <div
                      className="flex h-full items-center justify-center font-semibold"
                      style={{ color: palette.textSecondary }}
                    >
                      0{slot}
                    </div>
                  )}
                </div>
                <p
                  className="mt-1.5 max-w-full truncate rounded px-1.5 py-0.5 text-[10px] font-semibold"
                  style={{
                    color: palette.textPrimary,
                    backgroundColor: `${palette.background}b8`,
                  }}
                >
                  {track?.title ?? `Track ${slot}`}
                </p>
              </div>
            );
          })}

          <div
            className="col-start-2 row-start-1 mt-6 flex h-6 w-6 items-center justify-center rounded-full border text-[10px]"
            style={{
              backgroundColor: `${palette.surface}c7`,
              borderColor: palette.accent,
              color: palette.textPrimary,
            }}
          >
            &rarr;
          </div>
        </div>
      </div>
    </div>
  );
}

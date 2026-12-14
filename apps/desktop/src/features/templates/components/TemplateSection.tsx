import { Card, PanelHeader, SubCard } from '../../../components/ui/Card';
import { FieldLabel, SelectInput } from '../../../components/ui/Input';
import type {
  ProjectDto,
  TemplateSpecDto,
  ThemeConfigDto,
  UpdateTemplateSettingsInputDto,
} from '../../../lib/desktop-ipc';
import { cn } from '../../../lib/utils';
import { TransitionPreview } from './TransitionPreview';

interface TemplateSectionProps {
  project: ProjectDto;
  themes: ThemeConfigDto[];
  templateSpec?: TemplateSpecDto | null;
  onUpdateTemplate: (projectId: string, input: UpdateTemplateSettingsInputDto) => Promise<boolean>;
}

export function TemplateSection({
  project,
  themes,
  templateSpec,
  onUpdateTemplate,
}: TemplateSectionProps) {
  const activeTheme = themes.find((t) => t.id === project.themeId);

  const applyTheme = async (themeId: string) => {
    await onUpdateTemplate(project.id, {
      templateId: 'transition',
      themeId,
      brandLabelOverride: null,
      clearBrandOverride: true,
    });
  };

  return (
    <Card>
      <PanelHeader
        title="4. Video Overlay Style & Preview"
        description="Your camera recording fills the full 1080×1920 vertical frame with the two track covers and track titles overlaid cleanly at the top."
      />

      <div className="grid gap-6 lg:grid-cols-[1fr_290px]">
        <div className="space-y-5">
          <div>
            <FieldLabel htmlFor="theme-select">Overlay Palette</FieldLabel>
            <SelectInput
              id="theme-select"
              value={project.themeId}
              onChange={(e) => void applyTheme(e.target.value)}
            >
              {themes.map((t) => (
                <option key={t.id} value={t.id}>
                  {t.name} ({t.id})
                </option>
              ))}
            </SelectInput>
          </div>

          {themes.length > 0 && (
            <div className="grid gap-2.5 sm:grid-cols-2" role="group" aria-label="Overlay presets">
              {themes.map((theme) => {
                const selected = theme.id === project.themeId;
                return (
                  <button
                    key={theme.id}
                    type="button"
                    onClick={() => void applyTheme(theme.id)}
                    className={cn(
                      'flex items-center justify-between rounded-md border px-3 py-2.5 text-left text-xs transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-focus-ring',
                      selected
                        ? 'border-accent bg-selected text-primary'
                        : 'border-border-default bg-panel-alt text-secondary hover:bg-hover hover:text-primary',
                    )}
                  >
                    <div className="min-w-0">
                      <p className="truncate font-medium text-primary">{theme.name}</p>
                      <p className="truncate text-[11px] text-muted">{theme.id}</p>
                    </div>
                    <div className="flex shrink-0 items-center gap-1">
                      {[theme.palette.background, theme.palette.surface, theme.palette.accent].map(
                        (hex, idx) => (
                          <span
                            key={`${theme.id}-${idx}`}
                            className="h-3.5 w-3.5 rounded-sm border border-white/15"
                            style={{ backgroundColor: hex }}
                          />
                        ),
                      )}
                    </div>
                  </button>
                );
              })}
            </div>
          )}

          <SubCard>
            <h3 className="text-xs font-medium text-primary">Video Overlay Specification</h3>
            <dl className="mt-2.5 grid grid-cols-2 gap-x-4 gap-y-1.5 text-xs tabular-nums">
              <dt className="text-muted">Layout</dt>
              <dd className="text-primary">{templateSpec?.name ?? 'Video Overlay'}</dd>
              <dt className="text-muted">Video frame</dt>
              <dd className="text-primary">
                {templateSpec?.videoRegion.width ?? 1080}×{templateSpec?.videoRegion.height ?? 1920}{' '}
                (9:16) @ {templateSpec?.fps ?? 30} FPS
              </dd>
              <dt className="text-muted">Top overlay</dt>
              <dd className="text-primary">
                2 × {templateSpec?.artworkSize ?? 220}px covers &middot; titles only
              </dd>
              <dt className="text-muted">Audio output</dt>
              <dd className="text-secondary">AAC 48 kHz master WAV (camera audio stripped)</dd>
            </dl>
          </SubCard>
        </div>

        <TransitionPreview project={project} theme={activeTheme} templateSpec={templateSpec} />
      </div>
    </Card>
  );
}

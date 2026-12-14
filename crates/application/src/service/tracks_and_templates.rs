use crate::mapper::{from_template_dto, to_project_dto, to_template_spec_dto, to_theme_dto};
use crate::service::ApplicationService;
use djcs_contracts::{
    ProjectDto, TemplateSpecDto, ThemeConfigDto, UpdateTemplateSettingsInputDto,
    UpdateTracksInputDto,
};
use djcs_domain::{DomainResult, ProjectId, ThemeId, Timestamp, TrackSlot};
use djcs_projects::TrackUpdate;
use djcs_templates::TRANSITION_TEMPLATE_SPEC;
use tracing::info;

impl ApplicationService {
    pub async fn update_tracks(
        &self,
        project_id_raw: &str,
        input: UpdateTracksInputDto,
    ) -> DomainResult<ProjectDto> {
        let project_id = ProjectId::parse(project_id_raw)?;
        let mut project = self.load_project_or_err(project_id).await?;

        let updates = input
            .tracks
            .into_iter()
            .map(|t| {
                Ok(TrackUpdate {
                    slot: TrackSlot::from_u8(t.slot)?,
                    title: t.title,
                    artist: t.artist,
                })
            })
            .collect::<DomainResult<Vec<_>>>()?;

        project.update_tracks(&updates, Timestamp::now())?;
        self.project_repo.save_project(&project).await?;
        info!(project_id = %project_id, "Updated track metadata");
        Ok(to_project_dto(&project))
    }

    pub async fn update_sync_offset(
        &self,
        project_id_raw: &str,
        offset_ms: i32,
    ) -> DomainResult<ProjectDto> {
        let project_id = ProjectId::parse(project_id_raw)?;
        let mut project = self.load_project_or_err(project_id).await?;
        project.update_sync_offset(offset_ms, Timestamp::now())?;
        self.project_repo.save_project(&project).await?;
        info!(project_id = %project_id, offset_ms, "Saved synchronization offset");
        Ok(to_project_dto(&project))
    }

    pub async fn update_template_settings(
        &self,
        project_id_raw: &str,
        input: UpdateTemplateSettingsInputDto,
    ) -> DomainResult<ProjectDto> {
        let project_id = ProjectId::parse(project_id_raw)?;
        let mut project = self.load_project_or_err(project_id).await?;

        let theme_id = match input.theme_id {
            Some(ref raw) => {
                let parsed = ThemeId::parse(raw)?;
                let _ = self.theme_repo.load_theme(&parsed).await?;
                Some(parsed)
            }
            None => None,
        };
        let template_id = input.template_id.map(from_template_dto);
        let brand_update = if input.clear_brand_override {
            Some(None)
        } else {
            input.brand_label_override.map(Some)
        };

        project.update_template_settings(template_id, theme_id, brand_update, Timestamp::now())?;
        self.project_repo.save_project(&project).await?;
        Ok(to_project_dto(&project))
    }

    pub async fn list_themes(&self) -> DomainResult<Vec<ThemeConfigDto>> {
        let themes = self.theme_repo.list_themes().await?;
        Ok(themes.iter().map(to_theme_dto).collect())
    }

    #[must_use]
    pub fn get_transition_template_spec(&self) -> TemplateSpecDto {
        to_template_spec_dto(&TRANSITION_TEMPLATE_SPEC)
    }
}

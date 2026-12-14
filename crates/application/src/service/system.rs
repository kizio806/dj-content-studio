use crate::mapper::to_media_tools_status_dto;
use crate::service::ApplicationService;
use djcs_contracts::{AppSettingsDto, MediaToolsStatusDto};
use djcs_domain::DomainResult;

impl ApplicationService {
    pub async fn check_media_tools(&self) -> DomainResult<MediaToolsStatusDto> {
        let status = self.media_inspector.check_tools().await?;
        Ok(to_media_tools_status_dto(&status))
    }

    pub async fn recover_interrupted_jobs(&self) -> DomainResult<usize> {
        self.render_scheduler.recover_interrupted_jobs().await
    }

    pub async fn get_settings(&self) -> DomainResult<AppSettingsDto> {
        self.settings_store.get_settings().await
    }

    pub async fn save_settings(&self, settings: AppSettingsDto) -> DomainResult<AppSettingsDto> {
        self.settings_store.save_settings(&settings).await?;
        Ok(settings)
    }
}

use crate::mapper::{from_template_dto, to_folder_dto, to_project_dto};
use crate::service::ApplicationService;
use djcs_contracts::{CreateProjectInputDto, FolderDto, ProjectDto};
use djcs_domain::{DomainError, DomainResult, FolderId, ProjectId, ThemeId, Timestamp};
use djcs_projects::{validate_folder_name, validate_project_name, Folder, Project};
use tracing::info;

impl ApplicationService {
    pub async fn create_project(&self, input: CreateProjectInputDto) -> DomainResult<ProjectDto> {
        let valid_name = validate_project_name(&input.name)?;
        if self
            .project_repo
            .project_name_exists(&valid_name, None)
            .await?
        {
            return Err(DomainError::conflict(format!(
                "A project named \"{valid_name}\" already exists. Choose a unique project name."
            )));
        }

        let theme_id = ThemeId::parse(&input.theme_id)?;
        // Verify selected theme exists cleanly before creating project
        let _ = self.theme_repo.load_theme(&theme_id).await?;
        let template_id = from_template_dto(input.template_id);

        let folder_id = match input.folder_id.as_deref() {
            Some(raw) if !raw.trim().is_empty() => {
                let parsed = FolderId::parse(raw)?;
                if self.project_repo.find_folder_by_id(parsed).await?.is_none() {
                    return Err(DomainError::not_found("Selected folder was not found"));
                }
                Some(parsed)
            }
            _ => None,
        };

        let now = Timestamp::now();
        let mut project = Project::create(&valid_name, theme_id, template_id, now)?;
        if folder_id.is_some() {
            project.move_to_folder(folder_id, now);
        }
        self.project_repo.save_project(&project).await?;
        info!(project_id = %project.id, theme_id = %project.theme_id, "Project created");
        Ok(to_project_dto(&project))
    }

    pub async fn list_projects(&self) -> DomainResult<Vec<ProjectDto>> {
        let projects = self.project_repo.list_projects().await?;
        Ok(projects.iter().map(to_project_dto).collect())
    }

    pub async fn get_project(&self, project_id_raw: &str) -> DomainResult<ProjectDto> {
        let project_id = ProjectId::parse(project_id_raw)?;
        let project = self.load_project_or_err(project_id).await?;
        Ok(to_project_dto(&project))
    }

    pub async fn list_folders(&self) -> DomainResult<Vec<FolderDto>> {
        let folders = self.project_repo.list_folders().await?;
        Ok(folders.iter().map(to_folder_dto).collect())
    }

    pub async fn create_folder(&self, name: &str) -> DomainResult<FolderDto> {
        let valid_name = validate_folder_name(name)?;
        if self
            .project_repo
            .folder_name_exists(&valid_name, None)
            .await?
        {
            return Err(DomainError::conflict(format!(
                "A folder named \"{valid_name}\" already exists"
            )));
        }
        let folder = Folder::create(&valid_name, Timestamp::now())?;
        self.project_repo.save_folder(&folder).await?;
        info!(folder_id = %folder.id, "Project folder created");
        Ok(to_folder_dto(&folder))
    }

    pub async fn rename_folder(&self, folder_id_raw: &str, name: &str) -> DomainResult<FolderDto> {
        let folder_id = FolderId::parse(folder_id_raw)?;
        let mut folder = self
            .project_repo
            .find_folder_by_id(folder_id)
            .await?
            .ok_or_else(|| DomainError::not_found("Folder not found"))?;
        let valid_name = validate_folder_name(name)?;
        if self
            .project_repo
            .folder_name_exists(&valid_name, Some(folder_id))
            .await?
        {
            return Err(DomainError::conflict(format!(
                "A folder named \"{valid_name}\" already exists"
            )));
        }
        folder.rename(&valid_name, Timestamp::now())?;
        self.project_repo.save_folder(&folder).await?;
        Ok(to_folder_dto(&folder))
    }

    pub async fn delete_folder(&self, folder_id_raw: &str) -> DomainResult<()> {
        let folder_id = FolderId::parse(folder_id_raw)?;
        let deleted = self.project_repo.delete_folder(folder_id).await?;
        if !deleted {
            return Err(DomainError::not_found("Folder not found"));
        }
        info!(folder_id = %folder_id, "Project folder deleted (contained projects unfiled)");
        Ok(())
    }

    pub async fn move_project_to_folder(
        &self,
        project_id_raw: &str,
        folder_id_raw: Option<&str>,
    ) -> DomainResult<ProjectDto> {
        let project_id = ProjectId::parse(project_id_raw)?;
        let mut project = self.load_project_or_err(project_id).await?;
        let folder_id = match folder_id_raw {
            Some(raw) if !raw.trim().is_empty() => {
                let parsed = FolderId::parse(raw)?;
                if self.project_repo.find_folder_by_id(parsed).await?.is_none() {
                    return Err(DomainError::not_found("Destination folder was not found"));
                }
                Some(parsed)
            }
            _ => None,
        };
        project.move_to_folder(folder_id, Timestamp::now());
        self.project_repo.save_project(&project).await?;
        Ok(to_project_dto(&project))
    }
}

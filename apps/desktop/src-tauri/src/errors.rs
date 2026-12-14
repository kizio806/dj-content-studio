use djcs_contracts::CommandErrorDto;
use djcs_domain::DomainError;

pub type CommandResult<T> = Result<T, CommandErrorDto>;

pub fn map_err(err: DomainError) -> CommandErrorDto {
    CommandErrorDto::from(err)
}

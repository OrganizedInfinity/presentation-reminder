pub type BotError = Box<dyn std::error::Error + Send + Sync>;

#[derive(Debug, thiserror::Error)]
pub enum DomainError {
    #[error("{0} was not found")]
    NotFound(&'static str),
    #[error("that presentation slot was already advanced")]
    AlreadyAdvanced,
    #[error("schedule is archived")]
    Archived,
    #[error("invalid date: {0}")]
    InvalidDate(String),
    #[error("{0} is not a class day for this schedule")]
    NotClassDay(String),
    #[error("the requested date is not one of the upcoming session dates")]
    DateNotInQueue,
    #[error("{0}")]
    InvalidInput(String),
    #[error("{0}")]
    Conflict(&'static str),
}

impl DomainError {
    pub fn user_message(&self) -> String {
        self.to_string()
    }
}

impl From<rusqlite::Error> for DomainError {
    fn from(value: rusqlite::Error) -> Self {
        tracing::error!(error = %value, "database error");
        DomainError::InvalidInput("a database error occurred".to_string())
    }
}

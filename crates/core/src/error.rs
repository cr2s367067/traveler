use std::path::PathBuf;

use crate::plans::FieldError;

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("prompt file missing: {path}")]
    PromptMissing { path: PathBuf },
    #[error("prompt file unreadable: {path}: {source}")]
    PromptUnreadable {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("Unknown skill \"{name}\". Valid skills: {}.", .valid.join(", "))]
    UnknownSkill {
        name: String,
        valid: Vec<&'static str>,
    },
    #[error("No plan with id \"{id}\".")]
    PlanNotFound { id: String },
    #[error("Plan not saved. Fix these fields and resubmit.")]
    InvalidPlan { errors: Vec<FieldError> },
    #[error("Invalid cursor \"{cursor}\". Use next_cursor from a previous list.")]
    InvalidCursor { cursor: String },
    #[error("Travel data not imported. Fix these entries and run the import again.")]
    InvalidDataset { errors: Vec<FieldError> },
    #[error("cannot read travel data file {path}: {source}")]
    DatasetUnreadable {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Invalid input. Fix these fields and call again.")]
    InvalidInput { errors: Vec<FieldError> },
    #[error("No destination with id \"{id}\".")]
    DestinationNotFound { id: String },
    #[error("storage error: {0}")]
    Storage(String),
}

impl From<sqlx::Error> for CoreError {
    fn from(e: sqlx::Error) -> Self {
        CoreError::Storage(e.to_string())
    }
}

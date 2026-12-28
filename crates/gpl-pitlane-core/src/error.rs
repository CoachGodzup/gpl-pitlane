use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum GplError {
    #[error("ISO error: {0}")]
    Iso(String),

    #[error("ISO does not contain a valid GPL installation: {reason}")]
    InvalidGplIso { reason: String },

    #[error("Patch error: {patch_name} — {reason}")]
    Patch { patch_name: String, reason: String },

    #[error("Patch dependency not met: {0}")]
    PatchDependency(String),

    #[error("Patch '{0}' cannot be applied: no verified download is available for it")]
    PatchUnavailable(String),

    #[error("Patch '{0}' is already applied")]
    PatchAlreadyApplied(String),

    #[error("Patch '{patch_name}' failed ({cause}) and the rollback failed too: {rollback}")]
    RollbackFailed {
        patch_name: String,
        cause: String,
        rollback: String,
    },

    #[error("Unknown language '{0}'. Use one of: US, UK, GER, FRA, ITA, SPA")]
    UnknownLanguage(String),

    #[error("Config error: {0}")]
    Config(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Download error: {0}")]
    Download(String),

    #[error("Zip error: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("Serialization error: {0}")]
    Serde(#[from] toml::de::Error),

    #[error("Target path does not exist: {0}")]
    TargetPathNotFound(PathBuf),

    #[error("Installation already exists at {path}. Use --force to overwrite.")]
    InstallationExists { path: PathBuf },

    #[error("Cancelled by user")]
    Cancelled,
}

pub type Result<T> = std::result::Result<T, GplError>;

use thiserror::Error;

pub type Result<T> = std::result::Result<T, VuuutError>;

/// Ghost error taxonomy, mirroring the Node error classes that the
/// JSON API exposes (`errors: [{message, errorType, context}]`).
#[derive(Debug, Error)]
pub enum VuuutError {
    #[error("{message}")]
    ValidationError { message: String, context: Option<String> },
    #[error("{message}")]
    NotFoundError { message: String, context: Option<String> },
    #[error("{message}")]
    UnauthorizedError { message: String, context: Option<String> },
    #[error("{message}")]
    NoPermissionError { message: String, context: Option<String> },
    #[error("{0}")]
    BadRequest(String),
    /// A limit the *host* has placed on this site has been reached — see
    /// [`crate::limits`]. Kept separate from `NoPermissionError` because the
    /// answer is different: nothing about who is asking would change it, and
    /// the only way through is to change the plan, which is what `help`
    /// points at. `details` carries Ghost's `errorDetails`: the limit's name,
    /// its ceiling and the current total, which is what lets a client say
    /// "47 of 50 staff users" rather than just refusing.
    #[error("{message}")]
    HostLimitError {
        message: String,
        details: serde_json::Value,
        help: Option<String>,
    },
    #[error("Incorrect data passed to {name}")]
    IncorrectUsage { name: String, message: String },
    #[error("Theme error: {0}")]
    ThemeError(String),
    #[error("Config error: {0}")]
    ConfigError(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Database error: {0}")]
    Db(String),
    #[error("{0}")]
    Render(String),
    #[error("{0}")]
    Internal(String),
    #[error("{0}")]
    EmailError(String),
    #[error("Data transfer error: {0}")]
    DataImportError(String),
}

/// The old name of [`VuuutError`]. Remove once nothing uses it.
pub type GhostError = VuuutError;

impl VuuutError {
    /// HTTP status code matching Ghost's error semantics.
    pub fn status_code(&self) -> u16 {
        match self {
            VuuutError::ValidationError { .. }
            | VuuutError::IncorrectUsage { .. }
            | VuuutError::BadRequest(_) => 422,
            VuuutError::NotFoundError { .. } => 404,
            VuuutError::UnauthorizedError { .. } => 401,
            VuuutError::NoPermissionError { .. } | VuuutError::HostLimitError { .. } => 403,
            _ => 500,
        }
    }

    pub fn error_type(&self) -> &'static str {
        match self {
            VuuutError::ValidationError { .. } => "ValidationError",
            VuuutError::NotFoundError { .. } => "NotFoundError",
            VuuutError::UnauthorizedError { .. } => "UnauthorizedError",
            VuuutError::NoPermissionError { .. } => "NoPermissionError",
            VuuutError::IncorrectUsage { .. } => "IncorrectUsageError",
            VuuutError::BadRequest(_) => "BadRequestError",
            VuuutError::HostLimitError { .. } => "HostLimitError",
            VuuutError::ThemeError(_) => "ThemeError",
            VuuutError::ConfigError(_) => "ConfigurationError",
            VuuutError::Io(_) | VuuutError::Db(_) | VuuutError::Internal(_) => "InternalServerError",
            VuuutError::Render(_) => "TemplateError",
            VuuutError::EmailError(_) => "EmailError",
            VuuutError::DataImportError(_) => "DataImportError",
        }
    }

    pub fn message(&self) -> String {
        match self {
            VuuutError::ValidationError { message, .. } => message.clone(),
            VuuutError::NotFoundError { message, .. } => message.clone(),
            VuuutError::UnauthorizedError { message, .. } => message.clone(),
            VuuutError::NoPermissionError { message, .. } => message.clone(),
            VuuutError::BadRequest(m) => m.clone(),
            VuuutError::HostLimitError { message, .. } => message.clone(),
            VuuutError::IncorrectUsage { message, .. } => message.clone(),
            VuuutError::ThemeError(m) => m.clone(),
            VuuutError::ConfigError(m) => m.clone(),
            VuuutError::Db(m) => m.clone(),
            VuuutError::Render(m) => m.clone(),
            VuuutError::Internal(m) => m.clone(),
            VuuutError::EmailError(m) => m.clone(),
            VuuutError::DataImportError(m) => m.clone(),
            VuuutError::Io(e) => e.to_string(),
        }
    }

    pub fn context(&self) -> Option<&str> {
        match self {
            VuuutError::ValidationError { context, .. }
            | VuuutError::NotFoundError { context, .. }
            | VuuutError::UnauthorizedError { context, .. }
            | VuuutError::NoPermissionError { context, .. } => context.as_deref(),
            _ => None,
        }
    }

    /// Serialize to Ghost's API error shape.
    pub fn to_api_json(&self) -> serde_json::Value {
        let mut body = serde_json::json!({
            "message": self.message(),
            "errorType": self.error_type(),
            "context": self.context(),
        });
        // A host limit carries two extra fields Ghost's clients read: what the
        // limit was, and where to go about it.
        if let VuuutError::HostLimitError { details, help, .. } = self {
            body["errorDetails"] = details.clone();
            if let Some(help) = help {
                body["help"] = serde_json::json!(help);
            }
        }
        body
    }
}

impl serde::Serialize for VuuutError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        self.to_api_json().serialize(serializer)
    }
}

impl From<serde_json::Error> for VuuutError {
    fn from(e: serde_json::Error) -> Self {
        VuuutError::BadRequest(format!("JSON error: {e}"))
    }
}

impl From<serde_yaml::Error> for VuuutError {
    fn from(e: serde_yaml::Error) -> Self {
        VuuutError::BadRequest(format!("YAML error: {e}"))
    }
}

impl From<hex::FromHexError> for VuuutError {
    fn from(e: hex::FromHexError) -> Self {
        VuuutError::BadRequest(format!("hex error: {e}"))
    }
}

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use crkovnik_core::api::ErrorBody;

pub type ApiResult<T> = Result<T, ApiError>;

#[derive(Debug)]
pub enum ApiError {
    Unauthorized,
    NotFound,
    /// Zahteve ni mogoče izvesti; igralec dobi razlago.
    Rejected(StatusCode, &'static str, String),
    Internal(String),
}

impl ApiError {
    pub fn invalid(code: &'static str, message: impl Into<String>) -> Self {
        Self::Rejected(StatusCode::UNPROCESSABLE_ENTITY, code, message.into())
    }

    pub fn conflict(code: &'static str, message: impl Into<String>) -> Self {
        Self::Rejected(StatusCode::CONFLICT, code, message.into())
    }

    /// Vrstica s tem ključem že obstaja.
    pub fn is_duplicate(&self) -> bool {
        matches!(self, Self::Internal(m) if m.contains("UNIQUE constraint failed"))
    }
}

impl From<worker::Error> for ApiError {
    fn from(e: worker::Error) -> Self {
        Self::Internal(e.to_string())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            Self::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "Prijava ni več veljavna.".to_owned(),
            ),
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "not_found",
                "Tega ni mogoče najti.".to_owned(),
            ),
            Self::Rejected(status, code, message) => (status, code, message),
            Self::Internal(detail) => {
                worker::console_error!("napaka strežnika: {detail}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal",
                    "Na strežniku je šlo nekaj narobe. Poskusi znova.".to_owned(),
                )
            }
        };
        let body = ErrorBody {
            code: code.to_owned(),
            message,
        };
        (status, Json(body)).into_response()
    }
}

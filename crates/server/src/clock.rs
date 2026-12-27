use axum::{extract::FromRequestParts, http::request::Parts};
use chrono::{DateTime, NaiveDate, Utc};
use crkovnik_core::calendar;

use crate::{AppState, error::ApiError};

pub fn utc_now() -> DateTime<Utc> {
    DateTime::from_timestamp_millis(worker::Date::now().as_millis() as i64).unwrap_or_default()
}

/// Današnji igralni dan. Testi ga lahko premaknejo z glavo `x-test-now`, a le,
/// če strežnik teče s spremenljivko `TEST_CLOCK=1`; objavljeni je nima.
pub struct Today(pub NaiveDate);

impl FromRequestParts<AppState> for Today {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let test_clock = state
            .env
            .var("TEST_CLOCK")
            .is_ok_and(|v| v.to_string() == "1");
        let shifted = parts
            .headers
            .get("x-test-now")
            .filter(|_| test_clock)
            .and_then(|v| v.to_str().ok()?.parse().ok());
        Ok(Self(calendar::game_date(shifted.unwrap_or_else(utc_now))))
    }
}

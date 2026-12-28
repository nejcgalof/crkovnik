use std::fmt::Display;

use crkovnik_core::api::ErrorBody;
use gloo_net::http::{Method, RequestBuilder, Response};
use serde::{Serialize, de::DeserializeOwned};

use crate::store;

/// Naslov strežnika se določi ob gradnji.
pub const BASE: &str = match option_env!("CRKOVNIK_API_URL") {
    Some(url) if !url.is_empty() => url,
    _ => "http://localhost:8787",
};

pub type ApiResult<T> = Result<T, ErrorBody>;

fn error(code: &str, message: &str) -> ErrorBody {
    ErrorBody {
        code: code.to_owned(),
        message: message.to_owned(),
    }
}

fn offline(_: impl Display) -> ErrorBody {
    error("offline", "Ni povezave s strežnikom. Preveri internet.")
}

async fn send(method: Method, path: &str, body: Option<&impl Serialize>) -> ApiResult<Response> {
    let mut request =
        RequestBuilder::new(&format!("{}/v1{path}", BASE.trim_end_matches('/'))).method(method);
    if let Some(session) = store::session() {
        request = request.header("authorization", &format!("Bearer {}", session.token));
    }
    let response = match body {
        Some(body) => request.json(body).map_err(offline)?.send().await,
        None => request.send().await,
    }
    .map_err(offline)?;
    if response.ok() {
        Ok(response)
    } else {
        Err(response
            .json()
            .await
            .unwrap_or_else(|_| error("internal", "Strežnik trenutno ne deluje. Poskusi pozneje.")))
    }
}

pub async fn get<T: DeserializeOwned>(path: &str) -> ApiResult<T> {
    let response = send(Method::GET, path, None::<&()>).await?;
    response.json().await.map_err(offline)
}

pub async fn post<T: DeserializeOwned>(path: &str, body: &impl Serialize) -> ApiResult<T> {
    let response = send(Method::POST, path, Some(body)).await?;
    response.json().await.map_err(offline)
}

/// Zahtevek, na katerega strežnik ne odgovori s podatki.
pub async fn post_only(path: &str, body: &impl Serialize) -> ApiResult<()> {
    send(Method::POST, path, Some(body)).await.map(|_| ())
}

pub async fn put(path: &str, body: &impl Serialize) -> ApiResult<()> {
    send(Method::PUT, path, Some(body)).await.map(|_| ())
}

pub async fn patch<T: DeserializeOwned>(path: &str, body: &impl Serialize) -> ApiResult<T> {
    let response = send(Method::PATCH, path, Some(body)).await?;
    response.json().await.map_err(offline)
}

pub async fn delete(path: &str) -> ApiResult<()> {
    send(Method::DELETE, path, None::<&()>).await.map(|_| ())
}

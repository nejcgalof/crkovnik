//! Strežnik igre Črkovnik. Besedo dneva pozna samo strežnik; aplikacija dobi
//! le oznake črk, rešitev pa šele po koncu igre.

mod auth;
mod clock;
mod dictionary;
mod error;
mod games;
mod groups;
mod history;
mod invites;
mod moves;
mod players;
mod standings;

use axum::{
    Router,
    http::{HeaderName, Method, header},
    routing::{delete, get, post, put},
};
use tower_http::cors::{Any, CorsLayer};
use tower_service::Service;
use worker::{Context, D1Database, Env, HttpRequest, ScheduleContext, ScheduledEvent, event};

use error::{ApiError, ApiResult};

#[derive(Clone)]
pub struct AppState {
    env: Env,
}

impl AppState {
    fn db(&self) -> ApiResult<D1Database> {
        Ok(self.env.d1("DB")?)
    }
}

fn router(env: Env) -> Router {
    // Aplikacija se predstavi z žetonom v glavi in ne s piškotkom, zato je
    // dostop z vseh izvorov varen.
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            HeaderName::from_static("x-test-now"),
        ]);
    Router::new()
        .route("/v1/health", get(|| async { env!("CARGO_PKG_VERSION") }))
        .route("/v1/players", post(players::register))
        .route("/v1/login/salt", post(players::salt))
        .route("/v1/login", post(players::login))
        .route("/v1/me/password", put(players::change_password))
        .route(
            "/v1/me",
            get(players::me)
                .patch(players::rename)
                .delete(players::remove),
        )
        .route("/v1/me/stats", get(games::stats))
        .route("/v1/today", get(games::today))
        .route("/v1/today/guesses", post(games::guess))
        .route("/v1/groups", get(groups::list).post(groups::create))
        .route("/v1/groups/join", post(groups::join))
        .route("/v1/groups/{id}/membership", delete(groups::leave))
        .route("/v1/groups/{id}/days/{date}", get(standings::day))
        .route(
            "/v1/groups/{id}/days/{date}/players/{player}",
            get(moves::show),
        )
        .route(
            "/v1/groups/{id}/days/{date}/players/{player}/reaction",
            put(moves::react),
        )
        .route("/v1/groups/{id}/history", get(history::show))
        .route("/v1/groups/{id}/weeks/{date}", get(standings::week))
        .route("/v1/groups/{id}/invites", post(invites::invite))
        .route("/v1/inbox", get(invites::inbox))
        .route("/v1/invites/{group}/accept", post(invites::accept))
        .route("/v1/invites/{group}", delete(invites::decline))
        .route("/v1/invite-codes/{code}", get(invites::preview))
        .route("/s/{code}", get(invites::landing))
        .route("/.well-known/assetlinks.json", get(invites::asset_links))
        .route("/v1/winners", get(standings::announcement))
        .fallback(|| async { ApiError::NotFound })
        .layer(cors)
        .with_state(AppState { env })
}

#[event(fetch)]
async fn fetch(
    req: HttpRequest,
    env: Env,
    _ctx: Context,
) -> worker::Result<axum::http::Response<axum::body::Body>> {
    Ok(router(env).call(req).await?)
}

#[event(scheduled)]
async fn scheduled(_event: ScheduledEvent, env: Env, _ctx: ScheduleContext) {
    let today = crkovnik_core::calendar::game_date(clock::utc_now());
    let done = match env.d1("DB") {
        Ok(db) => standings::record_winners(&db, today, None).await,
        Err(e) => Err(e.into()),
    };
    if let Err(e) = done {
        worker::console_error!("razglasitev zmagovalcev ni uspela: {e:?}");
    }
}

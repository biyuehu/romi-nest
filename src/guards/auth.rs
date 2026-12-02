use axum::{
  extract::{FromRequestParts, State},
  http::{StatusCode, request::Parts},
  response::IntoResponse,
};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use sea_orm::EntityTrait;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{app::RomiState, entity::romi_users};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub enum AccessLevel {
  Visitor,
  User,
  Admin,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../client/output.ts")]
pub struct AuthUser {
  pub id: u32,
  pub username: String,
  pub url: Option<String>,
  pub created: u32,
  pub is_admin: bool,
  pub exp: u32,
  pub status: u8,
}
#[derive(Debug, Clone)]
pub struct Access {
  pub user: Option<AuthUser>,
  pub level: AccessLevel,
}

impl Default for Access {
  fn default() -> Self {
    Self { user: None, level: AccessLevel::Visitor }
  }
}

#[derive(Debug)]
pub struct ApiError(pub StatusCode, pub String);

impl IntoResponse for ApiError {
  fn into_response(self) -> axum::response::Response {
    (self.0, self.1).into_response()
  }
}

impl FromRequestParts<RomiState> for Access {
  type Rejection = ApiError;

  async fn from_request_parts(
    parts: &mut Parts,
    state: &RomiState,
  ) -> Result<Self, Self::Rejection> {
    let State(RomiState { conn, secret, .. }) = State::from_request_parts(parts, state)
      .await
      .map_err(|_| ApiError(StatusCode::INTERNAL_SERVER_ERROR, "state missing".into()))?;

    let token = parts
      .headers
      .get("Authorization")
      .and_then(|v| v.to_str().ok())
      .and_then(|s| s.strip_prefix("Bearer "))
      .map(str::to_string);

    if let Some(token) = token {
      match decode::<AuthUser>(
        &token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::new(Algorithm::HS256),
      ) {
        Ok(data) => {
          let mut claims = data.claims;
          match romi_users::Entity::find_by_id(claims.id).one(&conn).await {
            Ok(Some(user)) if user.is_deleted == "0" => {
              claims.status = 0;
              claims.is_admin = user.is_admin == "1";
              Ok(Self {
                level: if claims.is_admin { AccessLevel::Admin } else { AccessLevel::User },
                user: Some(claims),
              })
            }
            _ => Ok(Self::default()),
          }
        }
        Err(_) => Ok(Self::default()),
      }
    } else {
      Ok(Self::default())
    }
  }
}

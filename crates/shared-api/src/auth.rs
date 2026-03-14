use axum::http::request::Parts;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthClaims {
    pub sub: Uuid,
    pub email: String,
    pub org_id: Option<Uuid>,
    pub role: String,
    pub exp: i64,
}

#[derive(Debug)]
pub struct AuthError(pub String);

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let body = json!({
            "error": true,
            "message": self.0,
            "status": 401,
        });
        (StatusCode::UNAUTHORIZED, Json(body)).into_response()
    }
}

/// Extract auth claims from the Authorization header.
/// Call this from route handlers that need authentication.
pub fn extract_claims_from_parts(parts: &Parts) -> Result<AuthClaims, AuthError> {
    let auth_header = parts
        .headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AuthError("Missing Authorization header".to_string()))?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| {
            AuthError("Invalid Authorization format, expected Bearer token".to_string())
        })?;

    if token.is_empty() {
        return Err(AuthError("Empty token".to_string()));
    }

    // TODO: Implement actual JWT validation (decode + verify signature)
    // For now, placeholder that rejects all tokens
    tracing::warn!("JWT validation not yet implemented");
    Err(AuthError("JWT validation not yet implemented".to_string()))
}

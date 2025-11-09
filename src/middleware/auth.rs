use axum::{
    extract::Request,
    http::{header, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

use crate::utils::jwt::validate_token;

pub async fn auth_middleware(mut req: Request, next: Next) -> Result<Response, Response> {
    let auth_header = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok());

    let token = match auth_header {
        Some(header_value) => {
            if let Some(token) = header_value.strip_prefix("Bearer ") {
                token
            } else {
                return Err((
                    StatusCode::UNAUTHORIZED,
                    Json(json!({
                        "statusCode": 401,
                        "message": "Invalid authorization header format"
                    })),
                )
                    .into_response());
            }
        }
        None => {
            return Err((
                StatusCode::UNAUTHORIZED,
                Json(json!({
                    "statusCode": 401,
                    "message": "Unauthorized"
                })),
            )
                .into_response());
        }
    };

    match validate_token(token) {
        Ok(claims) => {
            req.extensions_mut().insert(claims);
            Ok(next.run(req).await)
        }
        Err(_) => Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({
                "statusCode": 401,
                "message": "Unauthorized"
            })),
        )
            .into_response()),
    }
}
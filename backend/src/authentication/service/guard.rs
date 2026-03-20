use axum::{
    extract::Request,
    http::{header, StatusCode},
    middleware::Next,
    response::Response,
    body::Body,
};

use crate::authentication::service::jwt_service::decode_jwt_token;


pub async fn guard(
    mut request: Request<Body>,
    next: Next,
) -> Result<Response, StatusCode> {

    let auth_header = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;


    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let token_data = decode_jwt_token(token.to_string())?;

    request.extensions_mut().insert(token_data.claims);

    Ok(next.run(request).await)
}
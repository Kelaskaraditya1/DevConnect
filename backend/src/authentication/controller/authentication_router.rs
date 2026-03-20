use axum::{Router, middleware, routing::{get, post}};
use crate::authentication::service::{authentication_service::{get_user_by_username, login, signup}, guard::{ guard}};

pub fn authentication_router()->Router{
    let public_router = Router::new()
        .route("/api/v1/signup",post(signup))
        .route("/api/v1/login",post(login));

    let private_route = Router::new()
        .route("/api/v1/users/{username}",get(get_user_by_username))
        .layer(middleware::from_fn(guard));


    return  public_router.merge(private_route);
}
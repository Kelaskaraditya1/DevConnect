use axum::{Extension};
use axum::http::Method;
use axum::{Json, Router, routing::get};
use sea_orm::Database;
use serde::Serialize;
use serde::Deserialize;
use tower_http::cors::{Any, CorsLayer};
use crate::authentication::controller::authentication_router;
use crate::posts::controller::posts_controller::post_controller;

pub mod keys;
pub mod expections;
pub mod authentication;
pub mod posts;


#[derive(Debug,Serialize,Deserialize)]
struct Health{
    message:String,
    status:String,
    health:String
}

#[axum::debug_handler]
async fn health()->Json<Health>{
    Json(
        Health {
            message:"DevConnect running on port 8000".to_string(),
            status:"up".to_string(),
            health:"healthy".to_string()
        }
    )
}

#[tokio::main]
async fn main() {

let ip_address = keys::keys::IP_ADDRESS.to_string();
let database_url = keys::keys::DATABASE_URL.to_string();
let database_connection = Database::connect(database_url).await;

let cors_policy = CorsLayer::new()
    .allow_methods([Method::GET,Method::POST,Method::PUT,Method::DELETE,Method::PATCH,Method::OPTIONS])
    .allow_origin(Any)
    .allow_headers(Any);

if database_connection.is_ok(){
    println!("connected to database sucessfully");
}else{
    println!("Failed to connect to database");
}


let app = Router::new()
    .route("/api/v1/health",get(health))
    .merge(authentication_router::authentication_router())
    .merge(post_controller())
    .layer(Extension(database_connection.unwrap()))
    .layer(cors_policy);

    let listner = tokio::net::TcpListener::bind(ip_address).await.unwrap();

    axum::serve(listner,app).await.unwrap();


}



use axum::{Router, middleware, routing::{delete, get, post, put}};
use crate::{authentication::service::guard::guard, posts::service::posts_service::{add_post, delete_post, get_post_by_id, get_posts_by_userid, update_post}};

pub fn post_controller()->Router{

    return  Router::new()
        .route("/api/v1/posts/add", post(add_post))
        .route("/api/v1/posts/{user_id}", get(get_posts_by_userid))
        .route("/api/v1/post/{post_id}",get(get_post_by_id))
        .route("/api/v1/posts/delete/{post_id}",delete(delete_post))
        .route("/api/v1/posts/update/{post_id}",put(update_post))
        .layer(middleware::from_fn(guard));

    

}
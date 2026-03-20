
use axum::{Extension, Json, debug_handler, extract::Path, http::StatusCode};
use chrono::Utc;
use entity::post::{self, Column, Model};
use sea_orm::{ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::{expections::expections::ApiError, posts::{dto::post_request_dto::AddPost}};
use entity::prelude::{Users,Post};

#[axum::debug_handler]
pub async fn add_post(
    Extension(db):Extension<DatabaseConnection>,
    Json(add_post):Json<AddPost>
)->Result<Json<Model>,ApiError>{

    if add_post.title.is_empty(){
        return Err(
            ApiError{
                status_code:StatusCode::BAD_REQUEST,
                message:"Title is missing".to_string()
            }
        );
    }

    if add_post.user_id.to_string().is_empty(){
        return Err(
            ApiError{
                status_code:StatusCode::BAD_REQUEST,
                message:"UserId is missing".to_string()
            }
        );
    }

    let user_with_id = Users::find_by_id(add_post.user_id)
        .one(&db)
        .await
        .map_err(
            |error| ApiError{
                status_code:StatusCode::INTERNAL_SERVER_ERROR,
                message:error.to_string()
            }
        )?;

        if user_with_id.is_some(){

            let post_model = post::ActiveModel{
                post_id:Set(uuid::Uuid::new_v4()),
                title:Set(add_post.title),
                content:Set(add_post.content),
                media_url:Set("xyz".to_string()),
                user_id:Set(add_post.user_id),
                created_at:Set(Utc::now().naive_local())
            };

            let post_response = post_model.insert(&db).await.unwrap();

            return Ok(Json(post_response));

        }else{
            return Err(
                ApiError{
                status_code:StatusCode::INTERNAL_SERVER_ERROR,
                message:format!("User with userId:{} does not exist",add_post.user_id)
                }
            );
        }



}

#[axum::debug_handler]
pub async fn get_posts_by_userid(
Path(user_id):Path<uuid::Uuid>,
Extension(db):Extension<DatabaseConnection>
)->Result<Json<Vec<Model>>,ApiError>{

    if user_id.to_string().is_empty(){
        return Err(
            ApiError{
                status_code:StatusCode::BAD_REQUEST,
                message:"enter proper UserId".to_string()
            }
        );
    }

    let users = Users::find_by_id(user_id)
        .one(&db)
        .await
        .map_err(
            |error| ApiError{
                status_code:StatusCode::INTERNAL_SERVER_ERROR,
                message:error.to_string()
            }
        )?;

        if users.is_some(){
            let posts = Post::find()
                .filter(Column::UserId.eq(user_id))
                .all(&db)
                .await
                .map_err(
                    |error| ApiError{
                        status_code:StatusCode::INTERNAL_SERVER_ERROR,
                        message:error.to_string()
                    }
                )?;

                return Ok(Json(posts));
        }else{
            return Err(
                ApiError {
                    status_code:StatusCode::INTERNAL_SERVER_ERROR,
                    message:format!("user with userId {} not found",user_id)
                }
            )
        }
}

pub async fn get_post_by_id(
    Extension(db): Extension<DatabaseConnection>,
    Path(post_id):Path<Uuid>
)->Result<Json<Model>,ApiError>{

        if post_id.to_string().is_empty(){
        return Err(
            ApiError{
                status_code:StatusCode::BAD_REQUEST,
                message:"enter proper UserId".to_string()
            }
        );
    }

    let post = Post::find_by_id(post_id)
        .one(&db)
        .await
        .map_err(
            |error| ApiError{
                status_code:StatusCode::INTERNAL_SERVER_ERROR,
                message:error.to_string()
            }
        )?;

        if post.is_some(){
            return Ok(Json(post.unwrap()));
        }else{
            return Err(
                ApiError { status_code: StatusCode::INTERNAL_SERVER_ERROR,
                     message: format!("unable to find post with post id {}",post_id) 
                    }
            );
        }

}

#[derive(Debug,Serialize,Deserialize)]
pub struct DeleteResponse{
    status_code:u16,
    message:String
}

#[debug_handler]
pub async fn delete_post(
Extension(db):Extension<DatabaseConnection>,
Path(post_id):Path<uuid::Uuid>
)->Result<Json<DeleteResponse>,ApiError>{

    if post_id.to_string().is_empty(){
        return Err(
            ApiError{
                status_code:StatusCode::BAD_REQUEST,
                message:"enter proper UserId".to_string()
            }
        );
    }

    let post = Post::find_by_id(post_id)
        .one(&db)
        .await
        .map_err(
            |error| ApiError{
                status_code:StatusCode::INTERNAL_SERVER_ERROR,
                message:error.to_string()

            }
        )?;   

        if post.is_some(){
                Post::delete_by_id(post_id)
        .exec(&db)
        .await
        .unwrap();

    return Ok(
        Json(DeleteResponse{
            status_code:200,
            message:"Deleted Sucessfully".to_string()
        })
    );
    }else{
        return Err(
            ApiError { status_code: StatusCode::INTERNAL_SERVER_ERROR, message: format!("post with id {} not found",post_id) }
        );
    }

}

#[derive(Debug,Serialize,Deserialize)]
pub struct UpdatePostRequest{
    pub title:String,
    pub content:String
}

#[debug_handler]
pub async fn update_post(
    Extension(db): Extension<DatabaseConnection>,
    Path(post_id):Path<Uuid>,
    Json(update_post):Json<UpdatePostRequest>)->Result<Json<Model>,ApiError>{

            if post_id.to_string().is_empty(){
        return Err(
            ApiError{
                status_code:StatusCode::BAD_REQUEST,
                message:"enter proper UserId".to_string()
            }
        );
    }

    let post = Post::find_by_id(post_id)
        .one(&db)
        .await
        .unwrap();

    if post.is_some(){

        let mut post_to_update:entity::post::ActiveModel = post.unwrap().into();

        post_to_update.title = Set(update_post.title);
        post_to_update.content = Set(update_post.content);

        let updated_post = post_to_update.update(&db).await.unwrap();

        return Ok(Json(updated_post));
    }else{
        return Err(
            ApiError { status_code: StatusCode::INTERNAL_SERVER_ERROR,
                 message: format!("post with id {} not found",post_id) 
                }
        );
    }   

    




}
use axum::{Extension, Json, extract::{Multipart, Path}, http::StatusCode};
use entity::users::{self, Column, Model};
use sea_orm::{ActiveModelTrait, ActiveValue::Set, ColumnTrait, Condition, DatabaseConnection, EntityTrait, QueryFilter};
use expections::ApiError;
use entity::prelude::Users;

use crate::{authentication::{dto::{request_dto::{LoginRequest, SignupRequest}, response_dto::LoginResponse}, service::jwt_service}, expections::expections};

#[axum::debug_handler]
pub async fn signup(
    Extension(db):Extension<DatabaseConnection>,
    Json(signup_request): Json<SignupRequest>,
    mut multipart:Multipart
)->Result<Json<Model>,ApiError>{

    let field = multipart.next_field()
        .await
        .map_err(|_| ApiError {
            status_code: StatusCode::BAD_REQUEST,
            message: "Invalid multipart data".to_string()
        })?
        .ok_or(ApiError {
            status_code: StatusCode::BAD_REQUEST,
            message: "No file uploaded".to_string()
        })?;

    // Step 2: Read file bytes into Vec<u8>
    let mut buffer = Vec::new();
    field.data()
        .map_err(|_| ApiError {
            status_code: StatusCode::BAD_REQUEST,
            message: "Cannot read file data".to_string()
        })?
        .read_to_end(&mut buffer)
        .map_err(|_| ApiError {
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
            message: "File read error".to_string()
        })?;

    

    let user_with_contact = Users::find()
        .filter(Column::Contact.eq(&signup_request.contact))
        .one(&db)
        .await
        .map_err(
            |error| ApiError{
                status_code:StatusCode::BAD_REQUEST,
                message:error.to_string()
            }
        )?;

        if user_with_contact.is_some(){
            println!("contact already taken");
             return Err(
                ApiError { 
                    status_code: StatusCode::BAD_REQUEST, 
                    message: "contact already taken".to_string() 
                }
            );
        }

        let user_with_email = Users::find()
            .filter(Column::Email.eq(&signup_request.email))
            .one(&db)
            .await
            .map_err(
                |error|{
                    ApiError{
                        status_code:StatusCode::BAD_REQUEST,
                        message:error.to_string()
                    }
                }
            )?;

            if user_with_email.is_some(){
                return Err(
                    ApiError{
                        status_code:StatusCode::BAD_REQUEST,
                        message:"email already taken".to_string()
                    }
                );
            }

            let user_with_username = Users::find()
                .filter(Column::Username.eq(&signup_request.username))
                .one(&db)
                .await
                .map_err(
                    |error|{
                                            ApiError{
                        status_code:StatusCode::BAD_REQUEST,
                        message:error.to_string()
                    }
                    }
                )?;

                if user_with_username.is_some(){
                return Err(
                    ApiError{
                        status_code:StatusCode::BAD_REQUEST,
                        message:"username already taken".to_string()
                    }
                );
            }

            let user_model = users::ActiveModel{
                user_id:Set(uuid::Uuid::new_v4()),
                name:Set(signup_request.name),
                contact:Set(signup_request.contact),
                email:Set(signup_request.email),
                status:Set(signup_request.status),
                username:Set(signup_request.username),
                password:Set(signup_request.password),
                created_at:Set(chrono::Utc::now().naive_utc())
            };

            let user = user_model.insert(&db).await.unwrap();
            return Ok(Json(user));

}

#[axum::debug_handler]
pub async fn login(
    Extension(db):Extension<DatabaseConnection>,
    Json(login_request):Json<LoginRequest>
)->Result<Json<LoginResponse>,ApiError>{

    let user = Users::find()
        .filter(
            Condition::any()
                            .add(Column::Email.eq(&login_request.username))
                            .add(Column::Username.eq(&login_request.username))   
        )
        .filter(Column::Password.eq(login_request.password))
        .one(&db)
        .await
        .unwrap();

    if user.is_some(){

        let user = user.unwrap();
        let jwt_token = jwt_service::encode_jwt_token(user.username.clone())
        .map_err(
               |_| ApiError{
                status_code:StatusCode::INTERNAL_SERVER_ERROR,
                message:"Failed to generate Jwt Token".to_string()
            }
        );
        let auth_type = "Bearer".to_string();

        return Ok(
            Json(
                LoginResponse { user, jwt_token: jwt_token.unwrap(), auth_type }
            )
        )
        
            }else{
        Err(
            ApiError{
                status_code:StatusCode::UNAUTHORIZED,
                message:"Invalid username or password".to_string()
            }
        )
    }
}

#[axum::debug_handler]
pub async fn get_user_by_username(
    Extension(db):Extension<DatabaseConnection>,
    Path(username):Path<String>
)->Result<Json<Model>,ApiError>{

    if  username.is_empty() {
        return Err(
            ApiError{
                status_code:StatusCode::BAD_REQUEST,
                message:"enter proper username".to_string()
            }
        );
    }

    let user_of_username = Users::find()
        .filter(Column::Username.eq(&username))
        .one(&db)
        .await
        .map_err(
            |error| ApiError{
                status_code:StatusCode::BAD_REQUEST,
                message:error.to_string()
            }
        )?;

        if user_of_username.is_some(){
            Ok(Json(user_of_username.unwrap()))
        }else{
            Err(
                ApiError {
                    status_code:StatusCode::BAD_REQUEST,
                    message:format!("User with {} doesnot exist",username)
                 }
            )
        }

        let array 

}
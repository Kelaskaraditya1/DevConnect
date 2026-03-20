use serde::{Deserialize, Serialize};


#[derive(Debug,Serialize,Deserialize)]
pub struct LoginResponse{
    pub user:entity::users::Model,
    pub jwt_token:String,
    pub auth_type:String
}
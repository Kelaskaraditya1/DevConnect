use serde::{Deserialize, Serialize};


#[derive(Debug,Serialize,Deserialize)]
pub struct AddPost{
    pub title:String,
    pub content:String,
    pub user_id:uuid::Uuid
}
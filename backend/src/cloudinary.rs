use cloudinary::Cloudinary;
use axum::http::StatusCode;
use crate::error::ApiError;

pub async fn upload_to_cloudinary(buffer: Vec<u8>) -> Result<String, ApiError> {
    let client = Cloudinary::from_url(&format!(
        "cloudinary://{}:{}@{}", 
        std::env::var("CLOUDINARY_API_KEY")?,
        std::env::var("CLOUDINARY_API_SECRET")?, 
        std::env::var("CLOUDINARY_CLOUD_NAME")?
    ));

    let result = client
        .upload_from_buffer(buffer, &std::collections::BTreeMap::new())
        .await
        .map_err(|_| ApiError {
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
            message: "Cloudinary upload failed".to_string()
        })?;

    Ok(result.secure_url.unwrap_or(result.url))
}

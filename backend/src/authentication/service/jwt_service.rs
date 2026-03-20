    use std::time::Duration;

    use axum::http::StatusCode;
    use chrono::Utc;
    use jsonwebtoken::{DecodingKey, EncodingKey, Header, TokenData, Validation, decode, encode};
    use serde::{Deserialize, Serialize};

    use crate::keys;

    #[derive(Debug,Serialize,Deserialize,Clone)]
    pub struct Claims{

        pub sub:String,
        pub iat:usize,
        pub exp:usize

    }

    pub fn encode_jwt_token(subject:String)->Result<String,StatusCode>{

        let current_time = Utc::now();

        let expiration_time = Duration::from_hours(7*24);

        let claims = Claims{
            sub:subject,
            iat:current_time.timestamp() as usize,
            exp:(current_time + expiration_time).timestamp() as usize
        };

        let jwt_secret_key = keys::keys::JWT_SECRET_KEY.clone();

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(jwt_secret_key.as_ref())
        )
        .map_err(
            |_| StatusCode::INTERNAL_SERVER_ERROR)

    }


    pub fn decode_jwt_token(jwt_token:String)->Result<TokenData<Claims>,StatusCode>{

        let secret_key = keys::keys::JWT_SECRET_KEY.clone();

        decode( &jwt_token, 
            &DecodingKey::from_secret(secret_key.as_ref()),
                &Validation::default() )
                .map_err(|_| StatusCode::UNAUTHORIZED)

    }
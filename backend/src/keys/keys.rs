use std::env;

use lazy_static::lazy_static;

lazy_static!{

    pub static ref IP_ADDRESS:String = get_ip_address();
    pub static ref DATABASE_URL:String = get_database_url(); 
    pub static ref JWT_SECRET_KEY:String = get_jwt_secret();

}

fn get_ip_address()->String{

    dotenvy::dotenv().ok();

    let address = env::var("ADDRESS").expect("No value found for ADDRESS");
    let port = env::var("PORT").expect("No value found for PORT");

    address + &port
}

fn get_database_url()->String{
    dotenvy::dotenv().ok();
     env::var("DATABASE_URL").expect("No value found for DATABASE_URL")
}

fn get_jwt_secret()->String{
    dotenvy::dotenv().ok();

    env::var("JWT_SECRET").expect("No value found for the key JWT_SECRET")
}
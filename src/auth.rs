use crate::config::{Config, User};
use actix_web::{dev::ServiceRequest, web, Error, Result};
use actix_web_httpauth::extractors::basic::BasicAuth;
use bcrypt::verify;
use std::sync::Arc;

pub type ConfigData = Arc<Config>;

pub fn authenticate_user(config: &Config, username: &str, password: &str) -> Option<User> {
    config
        .users
        .iter()
        .find(|user| {
            user.username == username && verify(password, &user.password_hash).unwrap_or(false)
        })
        .cloned()
}

pub async fn basic_auth_validator(
    req: ServiceRequest,
    credentials: BasicAuth,
) -> Result<ServiceRequest, (Error, ServiceRequest)> {
    let config = req.app_data::<web::Data<ConfigData>>().unwrap();

    let username = credentials.user_id();
    let password = credentials.password().unwrap_or("");

    match authenticate_user(config, username, password) {
        Some(_user) => Ok(req),
        None => Err((
            actix_web::error::ErrorUnauthorized("Invalid credentials"),
            req,
        )),
    }
}

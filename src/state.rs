use std::sync::Arc;

use sqlx::PgPool;
use tera::Tera;

use crate::auth::neon::NeonAuth;
use crate::throttle::Pembatas;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub tera: Arc<Tera>,
    pub neon: NeonAuth,
    pub throttle: Arc<Pembatas>,
}

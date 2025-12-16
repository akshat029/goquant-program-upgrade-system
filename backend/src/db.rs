use sqlx::{Pool, Postgres};

pub type DbPool = Pool<Postgres>;

pub async fn init_pool() -> anyhow::Result<Option<DbPool>> {
    let db_url = match std::env::var("DATABASE_URL") {
        Ok(url) => url,
        Err(_) => {
            tracing::warn!("DATABASE_URL not set, running without database");
            return Ok(None);
        }
    };
    let pool = Pool::<Postgres>::connect(&db_url).await?;
    Ok(Some(pool))
}

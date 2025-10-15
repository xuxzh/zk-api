use diesel::prelude::*;
use deadpool_diesel::{Manager, Pool as DeadPool, Runtime};
use once_cell::sync::OnceCell;

pub type DbPool = DeadPool<Manager<PgConnection>>;

static DB_POOL: OnceCell<DbPool> = OnceCell::new();

pub fn init_db_pool(database_url: &str) -> Result<DbPool, Box<dyn std::error::Error>> {
    let manager = Manager::new(database_url, Runtime::Tokio1);
    let pool = DeadPool::builder(manager)
        .max_size(20)
        .build()?;
    
    Ok(pool)
}

pub fn get_db_pool() -> &'static DbPool {
    DB_POOL.get().expect("Database pool not initialized")
}

pub async fn setup_database(config: &crate::config::Config) -> Result<DbPool, Box<dyn std::error::Error>> {
    let pool = init_db_pool(&config.database_url())?;
    
    // 存储到全局变量
    DB_POOL.set(pool.clone()).map_err(|_| "Failed to set database pool")?;
    
    Ok(pool)
}
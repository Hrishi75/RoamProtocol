use sqlx::PgPool;

pub async fn init_pool() -> PgPool {
    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set in .env");

    PgPool::connect(&database_url)
        .await
        .expect("Failed to connect to Supabase database")
}

pub async fn run_migrations(pool: &PgPool) {
    let migration_sql = include_str!("../migrations/001_initial.sql");

    for statement in migration_sql.split(';') {
        let trimmed = statement.trim();
        if !trimmed.is_empty() {
            if let Err(e) = sqlx::query(trimmed).execute(pool).await {
                let err_str = e.to_string();
                if !err_str.contains("already exists")
                    && !err_str.contains("duplicate key")
                {
                    tracing::warn!("Migration statement error (may be OK): {}", err_str);
                }
            }
        }
    }

    tracing::info!("Database migrations complete");
}

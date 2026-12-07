use std::path::Path;

use anyhow::Result;
use r2d2_sqlite::SqliteConnectionManager;

pub mod models;
pub mod queries;

pub type Pool = r2d2::Pool<SqliteConnectionManager>;

const MIGRATION: &str = include_str!("../../migrations/0001_init.sql");

pub fn init_pool(path: &Path) -> Result<Pool> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }

    let manager = manager_for_file(path);
    let pool = r2d2::Pool::builder().max_size(8).build(manager)?;

    {
        let conn = pool.get()?;
        conn.execute_batch(MIGRATION)?;
    }

    Ok(pool)
}

#[cfg(test)]
pub fn memory_pool() -> Result<Pool> {
    let manager = SqliteConnectionManager::memory().with_init(|conn| {
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;")
    });
    let pool = r2d2::Pool::builder().max_size(1).build(manager)?;
    {
        let conn = pool.get()?;
        conn.execute_batch(MIGRATION)?;
    }
    Ok(pool)
}

fn manager_for_file(path: &Path) -> SqliteConnectionManager {
    SqliteConnectionManager::file(path).with_init(|conn| {
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;")
    })
}

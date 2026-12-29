use crate::error::Result;
use rusqlite::Connection;
use std::path::{Path, PathBuf};

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let conn = Connection::open(path)?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS folders (
                id   INTEGER PRIMARY KEY,
                path TEXT NOT NULL UNIQUE
            );",
        )?;

        Ok(Self { conn })
    }

    pub fn add_folder(&self, path: &Path) -> Result<bool> {
        let path = path.to_string_lossy();
        let inserted = self.conn.execute(
            "INSERT OR IGNORE INTO folders (path) VALUES (?1)",
            [path.as_ref()],
        )?;
        Ok(inserted > 0)
    }

    pub fn remove_folder(&self, path: &Path) -> Result<bool> {
        let path = path.to_string_lossy();
        let deleted = self
            .conn
            .execute("DELETE FROM folders WHERE path = ?1", [path.as_ref()])?;
        Ok(deleted > 0)
    }

    pub fn folders(&self) -> Result<Vec<PathBuf>> {
        let mut stmt = self
            .conn
            .prepare("SELECT path FROM folders ORDER BY path")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;

        let mut folders = Vec::new();
        for row in rows {
            folders.push(PathBuf::from(row?));
        }
        Ok(folders)
    }
}

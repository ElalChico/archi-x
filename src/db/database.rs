use rusqlite::{Connection, params, OptionalExtension, Row};
use anyhow::{Result, Context};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use chrono::{Local, TimeZone};
use crate::core::models::{FileEntry, Category, FileKind, SearchFilter, DuplicateGroup, AppConfig, Blake3Hash, MediaTheme};

const DB_VERSION: u32 = 6;

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA cache_size = -32768; PRAGMA temp_store = MEMORY;")?;
        let mut db = Database { conn: Mutex::new(conn) };
        db.migrate()?;
        Ok(db)
    }

    pub fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap()
    }

    fn migrate(&mut self) -> Result<()> {
        let mut conn = self.conn();
        let version: u32 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap_or(0);
        if version < DB_VERSION {
            let tx = conn.transaction()?;

            tx.execute_batch(r#"
                CREATE TABLE IF NOT EXISTS files (
                    id INTEGER PRIMARY KEY,
                    path TEXT NOT NULL UNIQUE,
                    name TEXT NOT NULL,
                    name_lower TEXT NOT NULL,
                    size INTEGER NOT NULL,
                    modified INTEGER NOT NULL,
                    created INTEGER NOT NULL,
                    hash BLOB,
                    category INTEGER NOT NULL,
                    kind INTEGER NOT NULL,
                    mime TEXT NOT NULL,
                    tags TEXT NOT NULL DEFAULT '[]',
                    is_hidden INTEGER NOT NULL DEFAULT 0,
                    is_symlink INTEGER NOT NULL DEFAULT 0,
                    parent_id INTEGER,
                    depth INTEGER NOT NULL DEFAULT 0,
                    thumbnail TEXT,
                    theme INTEGER NOT NULL DEFAULT 0,
                    is_backup INTEGER NOT NULL DEFAULT 0,
                    is_deleted INTEGER NOT NULL DEFAULT 0
                );
                CREATE INDEX IF NOT EXISTS idx_files_path ON files(path);
                CREATE INDEX IF NOT EXISTS idx_files_name_lower ON files(name_lower);
                CREATE INDEX IF NOT EXISTS idx_files_hash ON files(hash);
                CREATE INDEX IF NOT EXISTS idx_files_category ON files(category);
                CREATE INDEX IF NOT EXISTS idx_files_kind ON files(kind);
                CREATE INDEX IF NOT EXISTS idx_files_parent ON files(parent_id);
                CREATE INDEX IF NOT EXISTS idx_files_modified ON files(modified);
                CREATE INDEX IF NOT EXISTS idx_files_size ON files(size);
                CREATE INDEX IF NOT EXISTS idx_files_theme ON files(theme);
                CREATE INDEX IF NOT EXISTS idx_files_backup ON files(is_backup);
            "#)?;

            tx.execute_batch(r#"
                ALTER TABLE files ADD COLUMN theme INTEGER NOT NULL DEFAULT 0;
            "#)?;

            tx.execute_batch(r#"
                ALTER TABLE files ADD COLUMN is_backup INTEGER NOT NULL DEFAULT 0;
            "#)?;

            tx.execute_batch(r#"
                CREATE INDEX IF NOT EXISTS idx_files_backup ON files(is_backup);
            "#)?;

            tx.execute_batch(r#"
                ALTER TABLE files ADD COLUMN is_deleted INTEGER NOT NULL DEFAULT 0;
            "#)?;

            tx.execute_batch(r#"
                CREATE INDEX IF NOT EXISTS idx_files_deleted ON files(is_deleted);
            "#)?;

            tx.execute_batch(r#"
                CREATE VIRTUAL TABLE IF NOT EXISTS files_fts USING fts5(
                    name, path, tags, content='files', content_rowid='id'
                );
                CREATE TRIGGER IF NOT EXISTS files_ai AFTER INSERT ON files BEGIN
                    INSERT INTO files_fts(rowid, name, path, tags) VALUES (new.id, new.name, new.path, new.tags);
                END;
                CREATE TRIGGER IF NOT EXISTS files_ad AFTER DELETE ON files BEGIN
                    INSERT INTO files_fts(files_fts, rowid, name, path, tags) VALUES ('delete', old.id, old.name, old.path, old.tags);
                END;
                CREATE TRIGGER IF NOT EXISTS files_au AFTER UPDATE ON files BEGIN
                    INSERT INTO files_fts(files_fts, rowid, name, path, tags) VALUES ('delete', old.id, old.name, old.path, old.tags);
                    INSERT INTO files_fts(rowid, name, path, tags) VALUES (new.id, new.name, new.path, new.tags);
                END;
            "#)?;

            tx.execute_batch(r#"
                CREATE TABLE IF NOT EXISTS config (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                );
            "#)?;

            tx.execute_batch(r#"
                CREATE TABLE IF NOT EXISTS thumbnails (
                    file_id INTEGER PRIMARY KEY,
                    path TEXT NOT NULL,
                    size INTEGER NOT NULL,
                    created INTEGER NOT NULL,
                    FOREIGN KEY(file_id) REFERENCES files(id) ON DELETE CASCADE
                );
            "#)?;

            tx.pragma_update(None, "user_version", DB_VERSION)?;
            tx.commit()?;
        }
        Ok(())
    }

    pub fn upsert_file(&self, entry: &FileEntry) -> Result<i64> {
        let hash_bytes = entry.hash.as_ref().map(|h| h.0.as_bytes().to_vec());
        let tags_json = serde_json::to_string(&entry.tags)?;
        let modified_ts = entry.modified.timestamp();
        let created_ts = entry.created.timestamp();

        let conn = self.conn();
        conn.execute(
            r#"
            INSERT INTO files (path, name, name_lower, size, modified, created, hash, category, kind, mime, tags, is_hidden, is_symlink, parent_id, depth, thumbnail, theme, is_backup, is_deleted)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)
            ON CONFLICT(path) DO UPDATE SET
                name=excluded.name, name_lower=excluded.name_lower, size=excluded.size,
                modified=excluded.modified, created=excluded.created, hash=excluded.hash,
                category=excluded.category, kind=excluded.kind, mime=excluded.mime,
                tags=excluded.tags, is_hidden=excluded.is_hidden, is_symlink=excluded.is_symlink,
                parent_id=excluded.parent_id, depth=excluded.depth, thumbnail=excluded.thumbnail,
                theme=excluded.theme, is_backup=excluded.is_backup, is_deleted=excluded.is_deleted
            "#,
            params![
                entry.path.to_string_lossy().to_string(),
                entry.name,
                entry.name_lower,
                entry.size as i64,
                modified_ts,
                created_ts,
                hash_bytes,
                entry.category as u8,
                entry.kind as u8,
                entry.mime,
                tags_json,
                entry.is_hidden as i32,
                entry.is_symlink as i32,
                entry.parent_id,
                entry.depth as i32,
                entry.thumbnail.as_ref().map(|p| p.to_string_lossy().to_string()),
                entry.theme as u8,
                entry.is_backup as i32,
                entry.is_deleted as i32,
            ],
        )?;

        Ok(conn.last_insert_rowid())
    }

    pub fn get_file_by_id(&self, id: i64) -> Result<Option<FileEntry>> {
        let conn = self.conn();
        conn.query_row(
            "SELECT * FROM files WHERE id = ?1",
            params![id],
            |row| self.row_to_entry(row),
        ).optional().context("get_file_by_id")
    }

    pub fn get_file_by_path(&self, path: &Path) -> Result<Option<FileEntry>> {
        let conn = self.conn();
        conn.query_row(
            "SELECT * FROM files WHERE path = ?1",
            params![path.to_string_lossy().to_string()],
            |row| self.row_to_entry(row),
        ).optional().context("get_file_by_path")
    }

    pub fn get_file_by_hash(&self, hash: &Blake3Hash) -> Result<Option<FileEntry>> {
        let conn = self.conn();
        conn.query_row(
            "SELECT * FROM files WHERE hash = ?1",
            params![hash.0.as_bytes()],
            |row| self.row_to_entry(row),
        ).optional().context("get_file_by_hash")
    }

    pub fn get_duplicates(&self, min_count: usize) -> Result<Vec<DuplicateGroup>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT hash, size, COUNT(*) as cnt FROM files WHERE hash IS NOT NULL GROUP BY hash HAVING cnt >= ?1 ORDER BY size DESC"
        )?;
        let rows = stmt.query_map(params![min_count as i32], |row| {
            let hash_bytes: Vec<u8> = row.get(0)?;
            let size: i64 = row.get(1)?;
            let count: i32 = row.get(2)?;
            let arr: [u8; 32] = hash_bytes.as_slice().try_into().map_err(|_| rusqlite::Error::InvalidColumnType(0, "hash".into(), rusqlite::types::Type::Blob))?;
            Ok((Blake3Hash(blake3::Hash::from_bytes(arr)), size as u64, count as usize))
        })?;

        let mut groups = Vec::new();
        for row in rows {
            let (hash, size, count) = row?;
            let files = self.get_files_by_hash(&hash)?;
            groups.push(DuplicateGroup { hash, size, count, files, keeper_index: None });
        }
        Ok(groups)
    }

    fn get_files_by_hash(&self, hash: &Blake3Hash) -> Result<Vec<FileEntry>> {
        let conn = self.conn();
        let mut stmt = conn.prepare("SELECT * FROM files WHERE hash = ?1 ORDER BY created ASC")?;
        let rows = stmt.query_map(params![hash.0.as_bytes()], |row| self.row_to_entry(row))?;
        let mut results = Vec::new();
        for row in rows {
            results.push(row?);
        }
        Ok(results)
    }

    pub fn search(&self, filter: &SearchFilter, limit: usize, offset: usize) -> Result<Vec<FileEntry>> {
        let mut sql = String::from("SELECT * FROM files WHERE 1=1");
        let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

        if !filter.query.is_empty() {
            sql.push_str(" AND id IN (SELECT rowid FROM files_fts WHERE files_fts MATCH ?)");
            params_vec.push(Box::new(filter.query.clone()));
        }

        if !filter.categories.is_empty() {
            let placeholders = filter.categories.iter().map(|_| "?").collect::<Vec<_>>().join(",");
            sql.push_str(&format!(" AND category IN ({})", placeholders));
            for c in &filter.categories {
                params_vec.push(Box::new(*c as u8));
            }
        }

        if !filter.kinds.is_empty() {
            let placeholders = filter.kinds.iter().map(|_| "?").collect::<Vec<_>>().join(",");
            sql.push_str(&format!(" AND kind IN ({})", placeholders));
            for k in &filter.kinds {
                params_vec.push(Box::new(*k as u8));
            }
        }

        if let Some(min) = filter.min_size {
            sql.push_str(" AND size >= ?");
            params_vec.push(Box::new(min as i64));
        }
        if let Some(max) = filter.max_size {
            sql.push_str(" AND size <= ?");
            params_vec.push(Box::new(max as i64));
        }
        if let Some(from) = filter.date_from {
            sql.push_str(" AND modified >= ?");
            params_vec.push(Box::new(from.timestamp()));
        }
        if let Some(to) = filter.date_to {
            sql.push_str(" AND modified <= ?");
            params_vec.push(Box::new(to.timestamp()));
        }

        if !filter.tags.is_empty() {
            for tag in &filter.tags {
                sql.push_str(" AND tags LIKE ?");
                params_vec.push(Box::new(format!("%\"{}\"%" , tag)));
            }
        }

        if filter.only_duplicates {
            sql.push_str(" AND hash IN (SELECT hash FROM files WHERE hash IS NOT NULL GROUP BY hash HAVING COUNT(*) > 1)");
        }

        sql.push_str(" ORDER BY modified DESC LIMIT ? OFFSET ?");
        params_vec.push(Box::new(limit as i64));
        params_vec.push(Box::new(offset as i64));

        let conn = self.conn();
        let param_refs: Vec<&dyn rusqlite::ToSql> = params_vec.iter().map(|b| b.as_ref()).collect();
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(&param_refs[..], |row| self.row_to_entry(row))?;
        let mut results = Vec::new();
        for row in rows {
            results.push(row?);
        }
        Ok(results)
    }

    pub fn count_search(&self, filter: &SearchFilter) -> Result<usize> {
        let mut sql = String::from("SELECT COUNT(*) FROM files WHERE 1=1");
        let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

        if !filter.query.is_empty() {
            sql.push_str(" AND id IN (SELECT rowid FROM files_fts WHERE files_fts MATCH ?)");
            params_vec.push(Box::new(filter.query.clone()));
        }
        if !filter.categories.is_empty() {
            let placeholders = filter.categories.iter().map(|_| "?").collect::<Vec<_>>().join(",");
            sql.push_str(&format!(" AND category IN ({})", placeholders));
            for c in &filter.categories { params_vec.push(Box::new(*c as u8)); }
        }
        if !filter.kinds.is_empty() {
            let placeholders = filter.kinds.iter().map(|_| "?").collect::<Vec<_>>().join(",");
            sql.push_str(&format!(" AND kind IN ({})", placeholders));
            for k in &filter.kinds { params_vec.push(Box::new(*k as u8)); }
        }
        if let Some(min) = filter.min_size { sql.push_str(" AND size >= ?"); params_vec.push(Box::new(min as i64)); }
        if let Some(max) = filter.max_size { sql.push_str(" AND size <= ?"); params_vec.push(Box::new(max as i64)); }
        if let Some(from) = filter.date_from { sql.push_str(" AND modified >= ?"); params_vec.push(Box::new(from.timestamp())); }
        if let Some(to) = filter.date_to { sql.push_str(" AND modified <= ?"); params_vec.push(Box::new(to.timestamp())); }
        if !filter.tags.is_empty() {
            for tag in &filter.tags { sql.push_str(" AND tags LIKE ?"); params_vec.push(Box::new(format!("%\"{}\"%" , tag))); }
        }
        if filter.only_duplicates { sql.push_str(" AND hash IN (SELECT hash FROM files WHERE hash IS NOT NULL GROUP BY hash HAVING COUNT(*) > 1)"); }

        let conn = self.conn();
        let param_refs: Vec<&dyn rusqlite::ToSql> = params_vec.iter().map(|b| b.as_ref()).collect();
        let count: i64 = conn.query_row(&sql, &param_refs[..], |r| r.get(0))?;
        Ok(count as usize)
    }

    pub fn get_children(&self, parent_id: i64) -> Result<Vec<FileEntry>> {
        let conn = self.conn();
        let mut stmt = conn.prepare("SELECT * FROM files WHERE parent_id = ?1 ORDER BY name_lower")?;
        let rows = stmt.query_map(params![parent_id], |row| self.row_to_entry(row))?;
        let mut results = Vec::new();
        for row in rows {
            results.push(row?);
        }
        Ok(results)
    }

    pub fn get_root_folders(&self) -> Result<Vec<FileEntry>> {
        let conn = self.conn();
        let mut stmt = conn.prepare("SELECT * FROM files WHERE parent_id IS NULL AND depth = 1 ORDER BY name_lower")?;
        let rows = stmt.query_map([], |row| self.row_to_entry(row))?;
        let mut results = Vec::new();
        for row in rows {
            results.push(row?);
        }
        Ok(results)
    }

    pub fn count_files_in_category(&self, category: Category) -> Result<i64> {
        let conn = self.conn();
        conn.query_row("SELECT COUNT(*) FROM files WHERE category = ?1", [category as u8], |r| r.get(0))
            .map_err(|e| e.into())
    }

    pub fn count_files_in_kind(&self, kind: FileKind) -> Result<i64> {
        let conn = self.conn();
        conn.query_row("SELECT COUNT(*) FROM files WHERE kind = ?1", [kind as u8], |r| r.get(0))
            .map_err(|e| e.into())
    }

    pub fn delete_file(&self, id: i64) -> Result<()> {
        let conn = self.conn();
        conn.execute("DELETE FROM files WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// Crear una nueva carpeta en disco y actualizar el índice
    pub fn create_folder(&self, parent_id: Option<i64>, name: &str) -> Result<FileEntry> {
        let parent_path = match parent_id {
            Some(id) => {
                let entry = self.get_file_by_id(id)?.ok_or_else(|| anyhow::anyhow!("Parent folder not found"))?;
                entry.path.clone()
            }
            None => self.get_config()?.root_path.clone(),
        };
        let new_path = parent_path.join(name);
        std::fs::create_dir_all(&new_path)?;

        let entry = FileEntry {
            id: 0,
            path: new_path.clone(),
            name: name.to_string(),
            name_lower: name.to_lowercase(),
            size: 0,
            modified: chrono::Local::now(),
            created: chrono::Local::now(),
            hash: None,
            category: Category::Temp, // Carpetas temporales hasta que se muevan
            kind: FileKind::Folder,
            mime: String::new(),
            tags: Vec::new(),
            is_hidden: false,
            is_symlink: false,
            parent_id,
            depth: parent_path.components().count() as u8 + 1,
            thumbnail: None,
            theme: MediaTheme::SinClasificar,
            is_backup: false,
            is_deleted: false,
        };
        let id = self.upsert_file(&entry)?;
        let mut entry = entry;
        entry.id = id;
        Ok(entry)
    }

    /// Renombrar una carpeta (o archivo) en disco y en el índice
    pub fn rename_entry(&self, id: i64, new_name: &str) -> Result<PathBuf> {
        let entry = self.get_file_by_id(id)?.ok_or_else(|| anyhow::anyhow!("Entry not found"))?;
        let parent = entry.path.parent().ok_or_else(|| anyhow::anyhow!("No parent"))?;
        let new_path = parent.join(new_name);

        std::fs::rename(&entry.path, &new_path)?;

        let mut updated = entry;
        updated.name = new_name.to_string();
        updated.name_lower = new_name.to_lowercase();
        self.upsert_file(&updated)?;

        Ok(new_path)
    }

    /// Borrar (mover a papelera) una carpeta en disco y del índice
    pub fn delete_entry(&self, id: i64) -> Result<()> {
        let entry = self.get_file_by_id(id)?.ok_or_else(|| anyhow::anyhow!("Entry not found"))?;

        // Borrar hijos primero (recursivo)
        let children = self.get_children(id);
        if let Ok(children) = children {
            for child in children {
                // Borrar hijos primero
                let _ = self.delete_entry(child.id);
            }
        }

        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            use winapi::um::shellapi::{SHFileOperationW, FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_SILENT};
            use winapi::um::shellapi::SHFILEOPSTRUCTW;
            use std::ffi::OsStr;
            use std::os::windows::ffi::OsStrExt;
            use std::ptr;

            let path: Vec<u16> = OsStr::new(entry.path.to_str().unwrap()).encode_wide().chain(Some(0)).collect();
            let mut op: SHFILEOPSTRUCTW = unsafe { std::mem::zeroed() };
            op.hwnd = ptr::null_mut();
            op.wFunc = FO_DELETE as u32;
            op.pFrom = path.as_ptr();
            op.fFlags = FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT;
            let result = unsafe { SHFileOperationW(&mut op) };
            if result != 0 {
                anyhow::bail!("SHFileOperation failed with code {}", result);
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            if entry.path.is_dir() {
                std::fs::remove_dir_all(&entry.path)?;
            } else {
                std::fs::remove_file(&entry.path)?;
            }
        }

        self.delete_file(id)?;
        Ok(())
    }

    pub fn update_tags(&self, id: i64, tags: &[String]) -> Result<()> {
        let conn = self.conn();
        let tags_json = serde_json::to_string(tags)?;
        conn.execute("UPDATE files SET tags = ?1 WHERE id = ?2", params![tags_json, id])?;
        Ok(())
    }

    pub fn update_thumbnail(&self, id: i64, thumb_path: &Path) -> Result<()> {
        let conn = self.conn();
        conn.execute("UPDATE files SET thumbnail = ?1 WHERE id = ?2", params![thumb_path.to_string_lossy().to_string(), id])?;
        Ok(())
    }

    pub fn get_config(&self) -> Result<AppConfig> {
        let conn = self.conn();
        let value: Option<String> = conn.query_row("SELECT value FROM config WHERE key = 'app'", [], |r| r.get(0)).optional()?;
        Ok(value.map(|v| serde_json::from_str(&v).unwrap_or_default()).unwrap_or_default())
    }

    pub fn set_config(&self, config: &AppConfig) -> Result<()> {
        let conn = self.conn();
        let value = serde_json::to_string(config)?;
        conn.execute("INSERT OR REPLACE INTO config (key, value) VALUES ('app', ?1)", params![value])?;
        Ok(())
    }

    fn row_to_entry(&self, row: &Row) -> Result<FileEntry, rusqlite::Error> {
        let hash_bytes: Option<Vec<u8>> = row.get("hash")?;
        let hash = hash_bytes.and_then(|b| {
            if b.len() == 32 {
                let arr: [u8; 32] = b.as_slice().try_into().ok()?;
                Some(Blake3Hash(blake3::Hash::from_bytes(arr)))
            } else { None }
        });
        let tags_json: String = row.get("tags")?;
        let tags = serde_json::from_str(&tags_json).unwrap_or_default();
        let thumbnail: Option<String> = row.get("thumbnail")?;
        let theme: u8 = row.get("theme")?;

        Ok(FileEntry {
            id: row.get("id")?,
            path: PathBuf::from(row.get::<_, String>("path")?),
            name: row.get("name")?,
            name_lower: row.get("name_lower")?,
            size: row.get::<_, i64>("size")? as u64,
            modified: Local.timestamp_opt(row.get::<_, i64>("modified")?, 0).single().unwrap_or_default(),
            created: Local.timestamp_opt(row.get::<_, i64>("created")?, 0).single().unwrap_or_default(),
            hash,
            category: Category::try_from(row.get::<_, u8>("category")?).unwrap_or(Category::Unknown),
            kind: FileKind::try_from(row.get::<_, u8>("kind")?).unwrap_or(FileKind::Other),
            mime: row.get("mime")?,
            tags,
            is_hidden: row.get::<_, i32>("is_hidden")? != 0,
            is_symlink: row.get::<_, i32>("is_symlink")? != 0,
            parent_id: row.get("parent_id")?,
            depth: row.get::<_, i32>("depth")? as u8,
            thumbnail: thumbnail.map(PathBuf::from),
            theme: MediaTheme::try_from(theme).unwrap_or(MediaTheme::SinClasificar),
            is_backup: row.get::<_, i32>("is_backup")? != 0,
            is_deleted: row.get::<_, i32>("is_deleted")? != 0,
        })
    }
}
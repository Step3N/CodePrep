use rusqlite::{Connection, params};
use r2d2::{Pool, PooledConnection};
use r2d2_sqlite::SqliteConnectionManager;
use std::path::PathBuf;


use crate::models::*;

pub type DbPool = Pool<SqliteConnectionManager>;
pub type DbConn = PooledConnection<SqliteConnectionManager>;

/// 初始化数据库连接池
pub fn init_db(app_dir: &PathBuf) -> Result<DbPool, String> {
    std::fs::create_dir_all(app_dir).map_err(|e| format!("创建应用目录失败: {}", e))?;

    let db_path = app_dir.join("codeprep.db");
    log::info!("数据库路径: {:?}", db_path);

    let manager = SqliteConnectionManager::file(&db_path);
    let pool = Pool::builder()
        .max_size(4)
        .build(manager)
        .map_err(|e| format!("创建数据库连接池失败: {}", e))?;

    // 初始化表结构
    let conn = pool.get().map_err(|e| format!("获取数据库连接失败: {}", e))?;
    migrate(&conn)?;

    Ok(pool)
}

/// 数据库迁移
fn migrate(conn: &Connection) -> Result<(), String> {
    // 包索引缓存
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS packages_cache (
            id              TEXT PRIMARY KEY,
            name            TEXT NOT NULL,
            version         TEXT NOT NULL,
            description     TEXT DEFAULT '',
            tags            TEXT DEFAULT '',
            category        TEXT DEFAULT '',
            source          TEXT NOT NULL CHECK(source IN ('chocolatey', 'winget')),
            download_count  INTEGER DEFAULT 0,
            icon_url        TEXT DEFAULT '',
            home_url        TEXT DEFAULT '',
            license_info    TEXT DEFAULT '',
            sort_order      INTEGER DEFAULT 0,
            last_updated    TEXT NOT NULL DEFAULT (datetime('now'))
        );

        CREATE INDEX IF NOT EXISTS idx_packages_name ON packages_cache(name);
        CREATE INDEX IF NOT EXISTS idx_packages_source ON packages_cache(source);
        CREATE INDEX IF NOT EXISTS idx_packages_category ON packages_cache(category);

        CREATE VIRTUAL TABLE IF NOT EXISTS packages_fts USING fts5(
            name, description, tags,
            content=packages_cache,
            content_rowid=rowid
        );

        CREATE TRIGGER IF NOT EXISTS packages_ai AFTER INSERT ON packages_cache BEGIN
            INSERT INTO packages_fts(rowid, name, description, tags)
            VALUES (new.rowid, new.name, new.description, new.tags);
        END;

        CREATE TRIGGER IF NOT EXISTS packages_ad AFTER DELETE ON packages_cache BEGIN
            INSERT INTO packages_fts(packages_fts, rowid, name, description, tags)
            VALUES ('delete', old.rowid, old.name, old.description, old.tags);
        END;

        CREATE TRIGGER IF NOT EXISTS packages_au AFTER UPDATE ON packages_cache BEGIN
            INSERT INTO packages_fts(packages_fts, rowid, name, description, tags)
            VALUES ('delete', old.rowid, old.name, old.description, old.tags);
            INSERT INTO packages_fts(rowid, name, description, tags)
            VALUES (new.rowid, new.name, new.description, new.tags);
        END;

        CREATE TABLE IF NOT EXISTS installed_packages (
            id                INTEGER PRIMARY KEY AUTOINCREMENT,
            package_name      TEXT NOT NULL,
            source            TEXT NOT NULL CHECK(source IN ('chocolatey', 'winget')),
            installed_version TEXT NOT NULL,
            install_date      TEXT NOT NULL DEFAULT (datetime('now')),
            install_path      TEXT DEFAULT '',
            disk_usage_bytes  INTEGER DEFAULT 0,
            last_updated      TEXT NOT NULL DEFAULT (datetime('now')),
            UNIQUE(package_name, source)
        );

        CREATE TABLE IF NOT EXISTS install_history (
            id           INTEGER PRIMARY KEY AUTOINCREMENT,
            package_name TEXT NOT NULL,
            action       TEXT NOT NULL CHECK(action IN ('install', 'uninstall', 'update', 'upgrade')),
            version      TEXT NOT NULL,
            source       TEXT NOT NULL DEFAULT 'chocolatey',
            timestamp    TEXT NOT NULL DEFAULT (datetime('now')),
            success      INTEGER NOT NULL DEFAULT 1,
            log_output   TEXT DEFAULT ''
        );

        CREATE TABLE IF NOT EXISTS disk_snapshot (
            id           INTEGER PRIMARY KEY AUTOINCREMENT,
            path         TEXT NOT NULL UNIQUE,
            total_bytes  INTEGER NOT NULL,
            scan_time    TEXT NOT NULL DEFAULT (datetime('now'))
        );

        CREATE TABLE IF NOT EXISTS settings (
            key   TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS package_versions (
            package_name TEXT NOT NULL,
            source TEXT NOT NULL CHECK(source IN ('chocolatey', 'winget')),
            version TEXT NOT NULL,
            UNIQUE(package_name, source, version)
        );
        CREATE INDEX IF NOT EXISTS idx_pkg_versions ON package_versions(package_name, source);

        CREATE TABLE IF NOT EXISTS env_backups (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            created_at  TEXT NOT NULL DEFAULT (datetime('now')),
            scope       TEXT NOT NULL CHECK(scope IN ('user', 'system')),
            description TEXT DEFAULT '',
            data        TEXT NOT NULL
        );"
    ).map_err(|e| format!("数据库迁移失败: {}", e))?;

    log::info!("数据库迁移完成");
    Ok(())
}

/// 数据库服务 - 封装所有数据操作
pub struct DatabaseService {
    pool: DbPool,
}

impl DatabaseService {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    fn conn(&self) -> Result<DbConn, String> {
        self.pool.get().map_err(|e| format!("获取连接失败: {}", e))
    }

    /// 用 LIKE 构建单列搜索条件（name / description / tags 之一）
    fn like_conditions(tokens: &[&str], column: &str, connector: &str) -> String {
        tokens.iter()
            .map(|t| {
                let escaped = t.replace('\'', "''");
                if t.len() <= 3 {
                    format!("LOWER({}) LIKE '{}%'", column, escaped)
                } else {
                    format!("LOWER({}) LIKE '%{}%'", column, escaped)
                }
            })
            .collect::<Vec<_>>()
            .join(connector)
    }

    // ── 包搜索 ──

    pub fn search_packages(&self, query: &SearchQuery) -> Result<SearchResult, String> {
        let conn = self.conn()?;
        let offset = (query.page.saturating_sub(1)) * query.page_size;

        // 分词：空格分隔，去空，小写
        let tokens: Vec<&str> = query.query.split_whitespace()
            .filter(|t| !t.is_empty())
            .collect();

        let where_clause = if tokens.is_empty() {
            // 无搜索词：按分类筛选
            match &query.category {
                Some(cat) if !cat.is_empty() => format!("WHERE pc.category = '{}'", cat.replace('\'', "''")),
                _ => String::new(),
            }
        } else {
            // 构建 AND 搜索：每个 token 必须在 name/description/tags 中至少一列匹配
            let name_cond = Self::like_conditions(&tokens, "pc.name", " AND ");
            let desc_cond = Self::like_conditions(&tokens, "pc.description", " AND ");
            let tags_cond = Self::like_conditions(&tokens, "pc.tags", " AND ");
            let full_and = format!("({}) OR ({}) OR ({})", name_cond, desc_cond, tags_cond);

            let category_filter = match &query.category {
                Some(cat) if !cat.is_empty() => format!(" AND pc.category = '{}'", cat.replace('\'', "''")),
                _ => String::new(),
            };

            format!("WHERE ({}){}", full_and, category_filter)
        };

        let base_sql = format!("SELECT pc.* FROM packages_cache pc {}", where_clause);

        // 空查询（预置浏览）按 sort_order 排序，搜索按相关度排序
        let order_clause: String = if query.query.is_empty() {
            "ORDER BY pc.sort_order ASC".to_string()
        } else {
            let first = tokens[0].to_lowercase().replace('\'', "''");
            format!(
                "ORDER BY CASE WHEN LOWER(pc.name) = '{}' THEN 0 WHEN LOWER(pc.name) LIKE '{}%' THEN 1 WHEN LOWER(pc.name) LIKE '%{}%' THEN 2 ELSE 3 END, pc.name",
                first, first, first
            )
        };

        // 先查 AND 条件
        let (count_sql, data_sql) = (
            format!("SELECT COUNT(*) FROM packages_cache pc {}", where_clause),
            format!("{} {} LIMIT ?1 OFFSET ?2", base_sql, order_clause),
        );

        let count: u64 = conn.query_row(&count_sql, [], |r| r.get(0))
            .map_err(|e| e.to_string())?;

        // AND 结果 0 条且搜索词非空 → 降级 OR 再查一次（catch 中文别名片段）
        let (final_count_sql, final_data_sql) = if count == 0 && !tokens.is_empty() {
            let or_name = Self::like_conditions(&tokens, "pc.name", " OR ");
            let or_desc = Self::like_conditions(&tokens, "pc.description", " OR ");
            let or_tags = Self::like_conditions(&tokens, "pc.tags", " OR ");
            let full_or = format!("({}) OR ({}) OR ({})", or_name, or_desc, or_tags);

            let category_filter = match &query.category {
                Some(cat) if !cat.is_empty() => format!(" AND pc.category = '{}'", cat.replace('\'', "''")),
                _ => String::new(),
            };
            let or_where = format!("WHERE ({}){}", full_or, category_filter);

            (
                format!("SELECT COUNT(*) FROM packages_cache pc {}", or_where),
                format!("SELECT pc.* FROM packages_cache pc {} {} LIMIT ?1 OFFSET ?2", or_where, order_clause),
            )
        } else {
            (count_sql, data_sql)
        };

        let final_count: u64 = if count == 0 && !tokens.is_empty() {
            conn.query_row(&final_count_sql, [], |r| r.get(0))
                .map_err(|e| e.to_string())?
        } else {
            count
        };

        let mut stmt = conn.prepare(&final_data_sql).map_err(|e| e.to_string())?;
        let rows = stmt.query_map(params![query.page_size, offset], |r| {
            Ok(Package {
                id: r.get::<_, String>(0)?,
                name: r.get::<_, String>(1)?,
                version: r.get::<_, String>(2)?,
                description: r.get::<_, String>(3)?,
                tags: r.get::<_, String>(4)?,
                category: r.get::<_, String>(5)?,
                source: if r.get::<_, String>(6)? == "chocolatey" { PackageSource::Chocolatey } else { PackageSource::WinGet },
                download_count: r.get::<_, i64>(7)?,
                icon_url: r.get::<_, String>(8)?,
                home_url: r.get::<_, String>(9)?,
                license_info: r.get::<_, String>(10)?,
                installed: false,
                installed_version: None,
            })
        }).map_err(|e| e.to_string())?;

        let mut packages: Vec<Package> = rows.filter_map(|r| r.ok()).collect();

        // 按相关性排序：精确匹配 > 前缀匹配 > 包含匹配 > 其他
        if !tokens.is_empty() {
            let query_lower = query.query.to_lowercase();
            packages.sort_by(|a, b| {
                let a_name = a.name.to_lowercase();
                let b_name = b.name.to_lowercase();
                let a_score = if a_name == query_lower { 0 }
                    else if a_name.starts_with(&query_lower) { 1 }
                    else if a_name.contains(&query_lower) { 2 }
                    else { 3 };
                let b_score = if b_name == query_lower { 0 }
                    else if b_name.starts_with(&query_lower) { 1 }
                    else if b_name.contains(&query_lower) { 2 }
                    else { 3 };
                a_score.cmp(&b_score).then(a_name.cmp(&b_name))
            });
        }

        // 标记已安装状态
        if !packages.is_empty() {
            for pkg in &mut packages {
                let installed = conn.query_row(
                    "SELECT installed_version FROM installed_packages WHERE package_name = ?1 AND source = ?2",
                    params![pkg.name, pkg.source.as_str()],
                    |r| r.get::<_, String>(0)
                );
                if let Ok(ver) = installed {
                    pkg.installed = true;
                    pkg.installed_version = Some(ver);
                }
            }
        }

        Ok(SearchResult {
            total: final_count,
            page: query.page,
            page_size: query.page_size,
            packages,
        })
    }

    /// 精确匹配：按 name + source 查询单个包
    pub fn get_package_by_name(&self, name: &str, source: &str) -> Result<Option<Package>, String> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT * FROM packages_cache WHERE name = ?1 AND source = ?2 LIMIT 1"
        ).map_err(|e| e.to_string())?;

        let mut rows = stmt.query_map(params![name, source], |r| {
            Ok(Package {
                id: r.get::<_, String>(0)?,
                name: r.get::<_, String>(1)?,
                version: r.get::<_, String>(2)?,
                description: r.get::<_, String>(3)?,
                tags: r.get::<_, String>(4)?,
                category: r.get::<_, String>(5)?,
                source: if r.get::<_, String>(6)? == "chocolatey" { PackageSource::Chocolatey } else { PackageSource::WinGet },
                download_count: r.get::<_, i64>(7)?,
                icon_url: r.get::<_, String>(8)?,
                home_url: r.get::<_, String>(9)?,
                license_info: r.get::<_, String>(10)?,
                installed: false,
                installed_version: None,
            })
        }).map_err(|e| e.to_string())?;

        match rows.next() {
            Some(Ok(mut pkg)) => {
                let installed = conn.query_row(
                    "SELECT installed_version FROM installed_packages WHERE package_name = ?1 AND source = ?2",
                    params![pkg.name, pkg.source.as_str()],
                    |r| r.get::<_, String>(0)
                );
                if let Ok(ver) = installed {
                    pkg.installed = true;
                    pkg.installed_version = Some(ver);
                }
                Ok(Some(pkg))
            }
            _ => Ok(None),
        }
    }

    // ── 已安装包管理 ──

    pub fn get_installed_packages(&self) -> Result<Vec<InstalledPackage>, String> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, package_name, source, installed_version, install_date, install_path, disk_usage_bytes
             FROM installed_packages ORDER BY package_name"
        ).map_err(|e| e.to_string())?;

        let packages = stmt.query_map([], |r| {
            Ok(InstalledPackage {
                id: r.get(0)?,
                package_name: r.get(1)?,
                source: if r.get::<_, String>(2)? == "chocolatey" { PackageSource::Chocolatey } else { PackageSource::WinGet },
                installed_version: r.get(3)?,
                install_date: r.get(4)?,
                install_path: r.get(5)?,
                disk_usage_bytes: r.get(6)?,
                has_update: false,
                latest_version: None,
            })
        }).map_err(|e| e.to_string())?;

        Ok(packages.filter_map(|p| p.ok()).collect())
    }

    pub fn add_installed_package(&self, name: &str, source: &str, version: &str) -> Result<(), String> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT OR REPLACE INTO installed_packages (package_name, source, installed_version, install_date, last_updated)
             VALUES (?1, ?2, ?3, datetime('now'), datetime('now'))",
            params![name, source, version]
        ).map_err(|e| format!("添加已安装包失败: {}", e))?;
        Ok(())
    }

    pub fn remove_installed_package(&self, name: &str, source: &str) -> Result<(), String> {
        let conn = self.conn()?;
        conn.execute(
            "DELETE FROM installed_packages WHERE package_name = ?1 AND source = ?2",
            params![name, source]
        ).map_err(|e| format!("删除已安装包失败: {}", e))?;
        Ok(())
    }

    pub fn sync_installed_packages(&self, packages: &[(String, String, String)]) -> Result<(), String> {
        let conn = self.conn()?;
        // 清空并重新插入
        conn.execute("DELETE FROM installed_packages", []).map_err(|e| e.to_string())?;
        for (name, source, version) in packages {
            conn.execute(
                "INSERT INTO installed_packages (package_name, source, installed_version, install_date, last_updated)
                 VALUES (?1, ?2, ?3, datetime('now'), datetime('now'))",
                params![name, source, version]
            ).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    // ── 安装历史 ──

    pub fn add_install_history(&self, name: &str, action: &str, version: &str, source: &str, success: bool, log: &str) -> Result<(), String> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT INTO install_history (package_name, action, version, source, success, log_output)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![name, action, version, source, success as i32, log]
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    // ── Settings ──

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, String> {
        let conn = self.conn()?;
        let result = conn.query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |r| r.get(0)
        );
        match result {
            Ok(v) => Ok(Some(v)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), String> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
            params![key, value]
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_all_settings(&self) -> Result<Vec<SettingEntry>, String> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare("SELECT key, value FROM settings")
            .map_err(|e| e.to_string())?;
        let entries = stmt.query_map([], |r| {
            Ok(SettingEntry {
                key: r.get(0)?,
                value: r.get(1)?,
            })
        }).map_err(|e| e.to_string())?;
        Ok(entries.filter_map(|e| e.ok()).collect())
    }

    // ── 环境变量备份 ──

    pub fn save_env_backup(&self, scope: &str, description: &str, data: &str) -> Result<i64, String> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT INTO env_backups (scope, description, data) VALUES (?1, ?2, ?3)",
            params![scope, description, data]
        ).map_err(|e| e.to_string())?;
        Ok(conn.last_insert_rowid())
    }

    pub fn get_env_backup(&self, id: i64) -> Result<String, String> {
        let conn = self.conn()?;
        conn.query_row(
            "SELECT data FROM env_backups WHERE id = ?1",
            params![id],
            |r| r.get(0)
        ).map_err(|e| e.to_string())
    }

    pub fn get_env_backups(&self, scope: &str) -> Result<Vec<EnvBackup>, String> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, created_at, scope, description FROM env_backups WHERE scope = ?1 ORDER BY id DESC"
        ).map_err(|e| e.to_string())?;
        let backups = stmt.query_map(params![scope], |r| {
            Ok(EnvBackup {
                id: r.get(0)?,
                created_at: r.get(1)?,
                scope: if r.get::<_, String>(2)? == "user" { EnvScope::User } else { EnvScope::System },
                description: r.get(3)?,
            })
        }).map_err(|e| e.to_string())?;
        Ok(backups.filter_map(|b| b.ok()).collect())
    }

    // ── 包缓存管理 ──

    pub fn clear_cache(&self) -> Result<(), String> {
        let conn = self.conn()?;
        conn.execute("DELETE FROM packages_cache", []).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn bulk_insert_cache(&self, packages: &[(String, String, String, String, String, String, String, i64, String, String, String)]) -> Result<(), String> {
        let conn = self.conn()?;
        for pkg in packages {
            conn.execute(
                "INSERT OR REPLACE INTO packages_cache (id, name, version, description, tags, category, source, download_count, icon_url, home_url, license_info, last_updated)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, datetime('now'))",
                params![pkg.0, pkg.1, pkg.2, pkg.3, pkg.4, pkg.5, pkg.6, pkg.7, pkg.8, pkg.9, pkg.10]
            ).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    // ── Disk Snapshot ──

    pub fn save_disk_snapshot(&self, path: &str, bytes: i64) -> Result<(), String> {
        let conn = self.conn()?;
        conn.execute(
            "INSERT OR REPLACE INTO disk_snapshot (path, total_bytes, scan_time) VALUES (?1, ?2, datetime('now'))",
            params![path, bytes]
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_disk_snapshots(&self) -> Result<Vec<(String, i64, String)>, String> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare("SELECT path, total_bytes, scan_time FROM disk_snapshot")
            .map_err(|e| e.to_string())?;
        let snapshots = stmt.query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?))
        }).map_err(|e| e.to_string())?;
        Ok(snapshots.filter_map(|s| s.ok()).collect())
    }

    /// 清空 packages_cache 并批量导入预置索引
    pub fn import_package_index(&self, entries: &[PackageIndexEntry]) -> Result<(), String> {
        let conn = self.conn()?;
        conn.execute("DELETE FROM packages_cache", [])
            .map_err(|e| e.to_string())?;
        for (index, entry) in entries.iter().enumerate() {
            conn.execute(
                "INSERT OR REPLACE INTO packages_cache (id, name, version, description, tags, category, source, download_count, icon_url, home_url, license_info, sort_order, last_updated)
                 VALUES (?1, ?2, '', ?3, ?4, ?5, ?6, 0, '', '', '', ?7, datetime('now'))",
                params![
                    format!("{}-{}", entry.source, entry.name),
                    entry.name,
                    entry.description,
                    entry.tags,
                    entry.category,
                    entry.source,
                    index as i64,
                ],
            ).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// 获取包的版本列表（按 semver 降序）
    pub fn get_package_versions(&self, name: &str, source: &str) -> Result<Vec<String>, String> {
        let conn = self.conn()?;
        let mut stmt = conn.prepare(
            "SELECT version FROM package_versions WHERE package_name = ?1 AND source = ?2 ORDER BY rowid DESC"
        ).map_err(|e| e.to_string())?;
        let rows = stmt.query_map(params![name, source], |r| {
            r.get::<_, String>(0)
        }).map_err(|e| e.to_string())?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    /// 缓存版本列表，并更新 packages_cache.version 为最新版
    pub fn set_package_versions(&self, name: &str, source: &str, versions: &[String]) -> Result<(), String> {
        let conn = self.conn()?;
        conn.execute(
            "DELETE FROM package_versions WHERE package_name = ?1 AND source = ?2",
            params![name, source],
        ).map_err(|e| e.to_string())?;
        for ver in versions {
            conn.execute(
                "INSERT OR REPLACE INTO package_versions (package_name, source, version) VALUES (?1, ?2, ?3)",
                params![name, source, ver],
            ).map_err(|e| e.to_string())?;
        }
        // 更新最新版到 packages_cache
        if let Some(latest) = versions.first() {
            conn.execute(
                "UPDATE packages_cache SET version = ?1 WHERE name = ?2 AND source = ?3",
                params![latest, name, source],
            ).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

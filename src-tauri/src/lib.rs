mod commands;
mod models;
mod services;

use std::path::PathBuf;
use services::{
    database::{init_db, DatabaseService},
    AppState,
};
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_dir = get_app_dir();

    let pool = init_db(&app_dir).expect("数据库初始化失败");
    let db_service = DatabaseService::new(pool);
    let app_state = AppState::new(db_service);

    tauri::Builder::default()
        .manage(app_state)
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            // 在 WebView 加载前导入预置包索引，避免前端搜索时序问题
            let state = app.state::<AppState>();
            let db = &state.db;
            if db.get_setting("index_imported").ok().flatten() != Some("true".into()) {
                let entries: Vec<crate::models::PackageIndexEntry> = serde_json::from_str(
                    include_str!("../../presets/packages_index.json")
                ).expect("预置包索引格式错误");
                let _ = db.import_package_index(&entries);
                let _ = db.set_setting("index_imported", "true");
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // 系统状态
            commands::get_manager_status,
            commands::check_chocolatey,
            commands::get_app_version,
            // 包管理
            commands::search_packages,
            commands::get_package_detail,
            commands::install_package,
            commands::uninstall_package,
            commands::upgrade_package,
            commands::get_installed_packages,
            commands::export_installed_list,
            commands::import_installed_list,
            // 缓存同步
            commands::sync_package_cache,
            // 预设方案
            commands::get_presets,
            commands::get_preset_detail,
            // 环境变量
            commands::read_env_vars,
            commands::apply_env_changes,
            commands::get_env_backups,
            // 设置
            commands::get_settings,
            commands::update_setting,
            // 预置包索引
            commands::import_package_index,
            commands::get_package_index,
            commands::fetch_package_versions,
            // 引导流程
            commands::install_chocolatey,
            commands::configure_mirror,
            commands::set_choco_source,
            commands::get_choco_source,
            // 调试
            commands::open_log_file,
            // 统计
            commands::get_disk_stats,
        ])
        .run(tauri::generate_context!())
        .expect("运行 CodePrep 时出错");
}

/// 获取应用数据目录（用户数据目录/codeprep）
fn get_app_dir() -> PathBuf {
    let base = dirs_next::data_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("codeprep")
}

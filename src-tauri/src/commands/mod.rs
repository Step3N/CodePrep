use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::mpsc;
use semver::Version;

use crate::models::*;
use crate::services::AppState;
use crate::services::choco_utils::{run_choco, run_choco_stream, init_gsudo, ensure_gsudo};
#[cfg(windows)]
use std::os::windows::process::CommandExt;

/// 用记事本打开 choco 调试日志
#[tauri::command]
pub fn open_log_file() -> Result<(), String> {
    let log_path = std::env::temp_dir().join("codeprep_choco.log");
    std::process::Command::new("notepad")
        .arg(&log_path)
        .spawn()
        .map_err(|e| format!("打开日志失败: {}", e))?;
    Ok(())
}

/// 编译期嵌入 Chocolatey 官方安装脚本
const CHOCO_INSTALL_PS1: &str = include_str!("../../resources/install.ps1");

/// 快速检查 choco.exe 文件是否存在（毫秒级）
fn choco_exe_exists() -> bool {
    let base = std::env::var("ChocolateyInstall")
        .unwrap_or_else(|_| r"C:\ProgramData\chocolatey".to_string());
    std::path::Path::new(&format!(r"{}\bin\choco.exe", base)).exists()
}

/// 从 DB 读取缓存的 choco 状态
fn read_choco_cache(db: &crate::services::database::DatabaseService) -> (Option<bool>, Option<String>) {
    let installed = db.get_setting("choco_installed").ok().flatten()
        .and_then(|v| if v == "true" { Some(true) } else { None });
    let version = db.get_setting("choco_version").ok().flatten();
    (installed, version)
}

/// 写入 choco 状态缓存到 DB
fn write_choco_cache(db: &crate::services::database::DatabaseService, installed: bool, version: Option<&str>) {
    if installed {
        let _ = db.set_setting("choco_installed", "true");
        if let Some(v) = version {
            let _ = db.set_setting("choco_version", v);
        }
    }
}

/// 清除 choco 状态缓存
fn clear_choco_cache(db: &crate::services::database::DatabaseService) {
    let _ = db.set_setting("choco_installed", "");
}

/// 辅助：获取 ManagerStatus
#[tauri::command]
pub async fn get_manager_status(state: State<'_, AppState>) -> Result<ManagerStatus, String> {
    // ① 先尝试快速路径：choco.exe 文件存在 + DB 缓存
    if choco_exe_exists() {
        let (cached_installed, cached_version) = read_choco_cache(&state.db);
        if cached_installed == Some(true) {
            let winget_available = state.winget.check_available().await.unwrap_or(false);
            let winget_version = if winget_available {
                state.winget.get_version().await.ok()
            } else {
                None
            };

            let gsudo_available = std::path::Path::new(r"C:\ProgramData\codeprep\bin\gsudo.exe").exists();
            let gsudo_version = if gsudo_available {
                Some("bundled".to_string())
            } else {
                None
            };

            let last_sync = state.db.get_setting("last_cache_sync").ok().flatten();

            return Ok(ManagerStatus {
                chocolatey: ChocoStatus {
                    installed: true,
                    version: cached_version,
                    sources: vec![],
                },
                winget: Some(VersionInfo { available: winget_available, version: winget_version }),
                gsudo: Some(VersionInfo { available: gsudo_available, version: gsudo_version }),
                last_cache_sync: last_sync,
            });
        }
    }

    // ② 缓存缺失：完整检测
    let choco_available = state.chocolatey.check_available().await.unwrap_or(false);
    let choco_version = if choco_available {
        state.chocolatey.get_version().await.ok()
    } else {
        None
    };

    // 写入缓存
    if choco_available {
        write_choco_cache(&state.db, true, choco_version.as_deref());
    }

    let winget_available = state.winget.check_available().await.unwrap_or(false);
    let winget_version = if winget_available {
        state.winget.get_version().await.ok()
    } else {
        None
    };

    let gsudo_available = std::path::Path::new(r"C:\ProgramData\codeprep\bin\gsudo.exe").exists();
    let gsudo_version = if gsudo_available {
        Some("bundled".to_string())
    } else {
        None
    };

    let last_sync = state.db.get_setting("last_cache_sync").ok().flatten();

    Ok(ManagerStatus {
        chocolatey: ChocoStatus {
            installed: choco_available,
            version: choco_version,
            sources: vec![],
        },
        winget: Some(VersionInfo { available: winget_available, version: winget_version }),
        gsudo: Some(VersionInfo { available: gsudo_available, version: gsudo_version }),
        last_cache_sync: last_sync,
    })
}

/// 搜索包（本地索引 + 远程补充合并）
#[tauri::command]
pub async fn search_packages(
    query: String,
    source: Option<String>,
    category: Option<String>,
    page: Option<u32>,
    page_size: Option<u32>,
    local_only: Option<bool>,
    state: State<'_, AppState>,
) -> Result<SearchResult, String> {
    let search_query = SearchQuery {
        query: query.clone(),
        source: source.clone().and_then(|s| PackageSource::from_str(&s)),
        category: category.clone(),
        page: page.unwrap_or(1),
        page_size: page_size.unwrap_or(60),
    };

    // 1) 本地索引搜索（始终返回）
    let mut local = state.db.search_packages(&search_query)?;

    // 搜索词为空 或 local_only → 只返回本地结果
    if local_only.unwrap_or(false) || query.is_empty() {
        return Ok(local);
    }

    // 2) 远程并行补充
    let choco_future = state.chocolatey.search(&query);
    let winget_future = state.winget.search(&query);
    let (choco_result, winget_result) = tokio::join!(choco_future, winget_future);

    let mut seen = std::collections::HashSet::new();
    for pkg in &local.packages {
        seen.insert(pkg.name.to_lowercase());
    }

    let mut remote_packages: Vec<Package> = Vec::new();
    let remote_limit = 15u32.saturating_sub(local.total as u32);

    if let Ok(packages) = choco_result {
        for pkg in packages {
            if seen.insert(pkg.name.to_lowercase()) {
                if remote_packages.len() >= remote_limit as usize { break; }
                remote_packages.push(Package {
                    id: pkg.id, name: pkg.name, version: pkg.version,
                    description: pkg.description, tags: String::new(), category: String::new(),
                    source: PackageSource::Chocolatey, download_count: 0,
                    icon_url: String::new(), home_url: String::new(), license_info: String::new(),
                    installed: false, installed_version: None,
                });
            }
        }
    }
    if remote_packages.len() < remote_limit as usize {
        if let Ok(packages) = winget_result {
            for pkg in packages {
                if seen.insert(pkg.name.to_lowercase()) {
                    if remote_packages.len() >= remote_limit as usize { break; }
                    remote_packages.push(Package {
                        id: pkg.id, name: pkg.name, version: pkg.version,
                        description: pkg.description, tags: String::new(), category: String::new(),
                        source: PackageSource::WinGet, download_count: 0,
                        icon_url: String::new(), home_url: String::new(), license_info: String::new(),
                        installed: false, installed_version: None,
                    });
                }
            }
        }
    }

    // 缓存远程结果
    if !remote_packages.is_empty() {
        let mut cache_entries = Vec::new();
        for pkg in &remote_packages {
            cache_entries.push((
                pkg.id.clone(), pkg.name.clone(), pkg.version.clone(),
                pkg.description.clone(), pkg.tags.clone(), String::new(),
                pkg.source.as_str().to_string(), pkg.download_count,
                pkg.icon_url.clone(), pkg.home_url.clone(), pkg.license_info.clone(),
            ));
        }
        let _ = state.db.bulk_insert_cache(&cache_entries);
    }

    let total = local.total + remote_packages.len() as u64;
    local.packages.extend(remote_packages);
    local.total = total;

    // 合并后按相关性重排
    if !query.is_empty() {
        let query_lower = query.to_lowercase();
        local.packages.sort_by(|a, b| {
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

    Ok(local)
}

/// 获取包详情
#[tauri::command]
pub async fn get_package_detail(
    package_name: String,
    source: String,
    state: State<'_, AppState>,
) -> Result<PackageDetail, String> {
    let src = source.clone();
    // 精确匹配查询（极快，不走 LIKE + find）
    if let Some(pkg) = state.db.get_package_by_name(&package_name, &source)? {
        let install_cmd = match pkg.source {
            PackageSource::Chocolatey => format!("choco install {} --yes", pkg.name),
            PackageSource::WinGet => format!("winget install --id {} --silent", pkg.name),
        };
        let versions = state.db.get_package_versions(&package_name, &src).unwrap_or_default();
        return Ok(PackageDetail {
            id: pkg.id,
            name: pkg.name,
            version: pkg.version,
            description: pkg.description,
            tags: pkg.tags.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(),
            category: pkg.category,
            source: pkg.source,
            download_count: pkg.download_count,
            icon_url: pkg.icon_url,
            home_url: pkg.home_url,
            license_info: pkg.license_info,
            install_command: install_cmd,
            versions,
        });
    }

    // 缓存没有则实时查询包管理器
    let manager = state.get_manager(&source)?;
    let info = manager.get_package_info(&package_name).await?;
    let install_cmd = match source.as_str() {
        "chocolatey" | "choco" => format!("choco install {} --yes", package_name),
        _ => format!("winget install --id {} --silent", package_name),
    };
    let versions = state.db.get_package_versions(&package_name, &source).unwrap_or_default();
    Ok(PackageDetail {
        id: format!("{}-{}", source, package_name),
        name: info.name,
        version: info.version,
        description: info.description,
        tags: vec![],
        category: String::new(),
        source: PackageSource::from_str(&source).unwrap_or(PackageSource::Chocolatey),
        download_count: 0,
        icon_url: String::new(),
        home_url: info.home_url,
        license_info: info.license_info,
        install_command: install_cmd,
        versions,
    })
}

/// 安装包（version 可选，不传则安装最新版）
#[tauri::command]
pub async fn install_package(
    package_name: String,
    source: String,
    version: Option<String>,
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let (tx, mut rx) = mpsc::channel::<String>(256);

    let app_handle_clone = app_handle.clone();

    tokio::spawn(async move {
        while let Some(line) = rx.recv().await {
            let _ = app_handle_clone.emit("install-log", &InstallLogEvent {
                line: line.trim_end().to_string(),
                level: LogLevel::Info,
                timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
            });
        }
    });

    // 如果指定了版本号，直接通过 choco/winget 命令传 --version
    let result = if let Some(ref ver) = version {
        match source.as_str() {
            "chocolatey" | "choco" => {
                run_choco_stream(
                    &["install", &package_name, "--version", ver, "--yes", "--limit-output"],
                    tx.clone(),
                ).await
                .map_err(|e| format!("安装 {} (version {}) 失败: {}", package_name, ver, e))
            }
            _ => {
                // winget 安装指定版本（实时流式输出）
                let mut child = tokio::process::Command::new("winget")
                    .args(["install", "--id", &package_name, "--version", ver, "--silent", "--accept-source-agreements", "--accept-package-agreements"])
                    .stdout(std::process::Stdio::piped())
                    .stderr(std::process::Stdio::piped())
                    .spawn()
                    .map_err(|e| format!("启动 winget install 失败: {}", e))?;

                let stdout = child.stdout.take();
                let stderr = child.stderr.take();

                let tx1 = tx.clone();
                let stdout_handle = tokio::spawn(async move {
                    if let Some(out) = stdout {
                        use tokio::io::AsyncBufReadExt;
                        let reader = tokio::io::BufReader::new(out);
                        let mut lines = reader.lines();
                        while let Ok(Some(line)) = lines.next_line().await {
                            let _ = tx1.send(format!("{}\n", line)).await;
                        }
                    }
                });

                let stderr_handle = tokio::spawn(async move {
                    if let Some(err) = stderr {
                        use tokio::io::AsyncBufReadExt;
                        let reader = tokio::io::BufReader::new(err);
                        let mut lines = reader.lines();
                        while let Ok(Some(line)) = lines.next_line().await {
                            let _ = tx.send(format!("{}\n", line)).await;
                        }
                    }
                });

                let status = child.wait().await
                    .map_err(|e| format!("等待 winget install 完成失败: {}", e))?;
                let _ = stdout_handle.await;
                let _ = stderr_handle.await;

                if status.success() {
                    Ok(())
                } else {
                    Err(format!("安装 {} (version {}) 失败", package_name, ver))
                }
            }
        }
    } else {
        let manager = state.get_manager(&source)?;
        manager.install(&package_name, tx.clone()).await
    };

    if let Err(e) = &result {
        let _ = app_handle.emit("install-log", &InstallLogEvent {
            line: format!("❌ {}", e),
            level: LogLevel::Error,
            timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
        });
        // 记录失败历史
        let _ = state.db.add_install_history(&package_name, "install", "", &source, false, e);
        return Err(e.clone());
    }

    // 更新数据库
    let _ = state.db.add_installed_package(&package_name, &source, &"latest");
    // 记录成功历史
    let _ = state.db.add_install_history(&package_name, "install", "latest", &source, true, "");

    // 通知前端安装完成
    let _ = app_handle.emit("install-complete", &InstallLogEvent {
        line: format!("✓ {} 安装完成", package_name),
        level: LogLevel::Success,
        timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
    });

    Ok(())
}

/// 卸载包
#[tauri::command]
pub async fn uninstall_package(
    package_name: String,
    source: String,
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let (tx, mut rx) = mpsc::channel::<String>(256);

    let app_handle_clone = app_handle.clone();
    tokio::spawn(async move {
        while let Some(line) = rx.recv().await {
            let _ = app_handle_clone.emit("install-log", &InstallLogEvent {
                line: line.trim_end().to_string(),
                level: LogLevel::Info,
                timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
            });
        }
    });

    let manager = state.get_manager(&source)?;
    let result = manager.uninstall(&package_name, tx.clone()).await;

    if let Err(e) = &result {
        let _ = app_handle.emit("install-log", &InstallLogEvent {
            line: format!("❌ {}", e),
            level: LogLevel::Error,
            timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
        });
        return Err(e.clone());
    }

    let _ = state.db.remove_installed_package(&package_name, &source);
    let _ = app_handle.emit("install-complete", &InstallLogEvent {
        line: format!("✓ {} 已卸载", package_name),
        level: LogLevel::Success,
        timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
    });

    Ok(())
}

/// 更新包
#[tauri::command]
pub async fn upgrade_package(
    package_name: String,
    source: String,
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let (tx, mut rx) = mpsc::channel::<String>(256);

    let app_handle_clone = app_handle.clone();
    tokio::spawn(async move {
        while let Some(line) = rx.recv().await {
            let _ = app_handle_clone.emit("install-log", &InstallLogEvent {
                line: line.trim_end().to_string(),
                level: LogLevel::Info,
                timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
            });
        }
    });

    let manager = state.get_manager(&source)?;
    let result = manager.upgrade(&package_name, tx.clone()).await;

    if let Err(e) = &result {
        let _ = app_handle.emit("install-log", &InstallLogEvent {
            line: format!("❌ {}", e),
            level: LogLevel::Error,
            timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
        });
        return Err(e.clone());
    }

    let _ = app_handle.emit("install-complete", &InstallLogEvent {
        line: format!("✓ {} 已更新", package_name),
        level: LogLevel::Success,
        timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
    });

    Ok(())
}

/// 获取已安装列表
#[tauri::command]
pub async fn get_installed_packages(state: State<'_, AppState>) -> Result<Vec<InstalledPackage>, String> {
    state.db.get_installed_packages()
}

/// 导出已安装列表
#[tauri::command]
pub async fn export_installed_list(state: State<'_, AppState>) -> Result<String, String> {
    let packages = state.db.get_installed_packages()?;
    serde_json::to_string_pretty(&packages).map_err(|e| format!("序列化失败: {}", e))
}

/// 导入已安装列表
#[tauri::command]
pub async fn import_installed_list(json: String) -> Result<Vec<ImportItem>, String> {
    let items: Vec<ImportItem> = serde_json::from_str(&json).map_err(|e| format!("解析失败: {}", e))?;
    Ok(items)
}

/// 同步包缓存
#[tauri::command]
pub async fn sync_package_cache(app_handle: AppHandle, state: State<'_, AppState>) -> Result<SyncResult, String> {
    let start = std::time::Instant::now();

    // 不先清空缓存！保留现有数据，远程失败时不影响用户使用
    // 并行同步两个源
    let choco_future = state.chocolatey.search_all();
    let winget_future = state.winget.search_all();

    let (choco_result, winget_result) = tokio::join!(choco_future, winget_future);

    let choco_packages = choco_result.map_err(|e| {
        format!("同步 Chocolatey 失败: {}（本地缓存保留不变）", e)
    })?;
    let winget_packages = winget_result.map_err(|e| {
        format!("同步 WinGet 失败: {}（本地缓存保留不变）", e)
    })?;

    let choco_count = choco_packages.len() as u64;
    let winget_count = winget_packages.len() as u64;

    // 批量写入缓存
    let mut cache_entries = Vec::new();
    for pkg in &choco_packages {
        cache_entries.push((
            pkg.id.clone(), pkg.name.clone(), pkg.version.clone(),
            String::new(), String::new(), String::new(),
            "chocolatey".to_string(), 0i64,
            String::new(), String::new(), String::new(),
        ));
    }
    for pkg in &winget_packages {
        cache_entries.push((
            pkg.id.clone(), pkg.name.clone(), pkg.version.clone(),
            String::new(), String::new(), String::new(),
            "winget".to_string(), 0i64,
            String::new(), String::new(), String::new(),
        ));
    }
    state.db.bulk_insert_cache(&cache_entries)?;

    // 同步已安装状态
    let choco_installed = state.chocolatey.list_installed().await.unwrap_or_default();
    let winget_installed = state.winget.list_installed().await.unwrap_or_default();

    let mut all_installed = Vec::new();
    for pkg in &choco_installed {
        all_installed.push((pkg.name.clone(), "chocolatey".to_string(), pkg.version.clone()));
    }
    for pkg in &winget_installed {
        all_installed.push((pkg.name.clone(), "winget".to_string(), pkg.version.clone()));
    }
    state.db.sync_installed_packages(&all_installed)?;

    // 记录同步时间
    state.db.set_setting("last_cache_sync", &chrono::Local::now().to_rfc3339())?;

    let duration = start.elapsed().as_millis() as u64;

    let _ = app_handle.emit("sync-complete", &SyncResult {
        chocolatey_count: choco_count,
        winget_count,
        total_count: choco_count + winget_count,
        installed_count: all_installed.len() as u64,
        duration_ms: duration,
    });

    Ok(SyncResult {
        chocolatey_count: choco_count,
        winget_count,
        total_count: choco_count + winget_count,
        installed_count: all_installed.len() as u64,
        duration_ms: duration,
    })
}

/// 读取环境变量
#[tauri::command]
pub async fn read_env_vars(scope: EnvScope) -> Result<Vec<EnvVar>, String> {
    let hklm = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE);
    let hkcu = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);

    let sub_key = match &scope {
        EnvScope::User => hkcu.open_subkey_with_flags(
            "Environment",
            winreg::enums::KEY_READ
        ),
        EnvScope::System => hklm.open_subkey_with_flags(
            r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
            winreg::enums::KEY_READ
        ),
    };

    let key = sub_key.map_err(|e| format!("打开注册表失败: {}", e))?;

    let mut vars = Vec::new();
    for entry in key.enum_values().filter_map(|e| e.ok()) {
        let name = entry.0;
        let value: String = entry.1.to_string();
        let is_path = name.to_uppercase() == "PATH";

        let path_entries = if is_path {
            let parts: Vec<&str> = value.split(';').collect();
            let mut seen = std::collections::HashSet::new();
            parts.iter().map(|p| {
                let p_trimmed = p.trim().to_string();
                let is_dup = !seen.insert(p_trimmed.clone());
                let exists = std::path::Path::new(&p_trimmed).exists();
                PathEntry {
                    path: p_trimmed,
                    exists,
                    is_duplicate: is_dup,
                }
            }).collect()
        } else {
            vec![]
        };

        vars.push(EnvVar {
            name,
            value,
            is_path,
            path_entries,
        });
    }

    // PATH 放到最前面
    vars.sort_by(|a, _| if a.name.to_uppercase() == "PATH" { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater });

    Ok(vars)
}

/// 修改环境变量
#[tauri::command]
pub async fn apply_env_changes(
    changes: Vec<EnvChange>,
    scope: EnvScope,
) -> Result<(), String> {
    match scope {
        EnvScope::User => apply_user_env_changes(&changes)?,
        EnvScope::System => apply_system_env_changes(&changes).await?,
    }

    // 广播环境变更通知
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{SendMessageTimeoutW, HWND_BROADCAST, WM_SETTINGCHANGE, SMTO_ABORTIFHUNG};
        let env: Vec<u16> = "Environment\0".encode_utf16().collect();
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            0,
            env.as_ptr() as isize,
            SMTO_ABORTIFHUNG,
            5000,
            std::ptr::null_mut(),
        );
    }

    Ok(())
}

/// 用户环境变量（HKCU）：直接 winreg 无需提权
fn apply_user_env_changes(changes: &[EnvChange]) -> Result<(), String> {
    let hkcu = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    let key = hkcu.open_subkey_with_flags(
        "Environment",
        winreg::enums::KEY_WRITE | winreg::enums::KEY_READ
    ).map_err(|e| format!("打开注册表失败: {}", e))?;

    for change in changes {
        match change.action {
            EnvAction::Add | EnvAction::Modify => {
                key.set_value(&change.name, &change.value)
                    .map_err(|e| format!("设置环境变量失败: {}", e))?;
            }
            EnvAction::Delete => {
                let _ = key.delete_value(&change.name);
            }
        }
    }
    Ok(())
}

/// 系统环境变量（HKLM）：通过 gsudo 提权执行 reg.exe
async fn apply_system_env_changes(changes: &[EnvChange]) -> Result<(), String> {
    init_gsudo();
    let gsudo = ensure_gsudo();
    const REG_KEY: &str = r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment";
    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let batch_dir = std::env::temp_dir().join("codeprep_env");
    let _ = std::fs::create_dir_all(&batch_dir);
    let batch_path = batch_dir.join("setenv.bat");

    let mut batch = String::from("@echo off\n");
    for change in changes {
        match change.action {
            EnvAction::Add | EnvAction::Modify => {
                let escaped = change.value.replace('"', "\"\"");
                batch.push_str(&format!(
                    "reg add \"{}\" /v \"{}\" /d \"{}\" /f\n",
                    REG_KEY, change.name, escaped
                ));
            }
            EnvAction::Delete => {
                batch.push_str(&format!(
                    "reg delete \"{}\" /v \"{}\" /f\n",
                    REG_KEY, change.name
                ));
            }
        }
    }

    std::fs::write(&batch_path, &batch)
        .map_err(|e| format!("写入临时批处理文件失败: {}", e))?;

    let result = tokio::task::spawn_blocking(move || {
        let mut cmd = std::process::Command::new(gsudo);
        cmd.arg("cmd")
            .arg("/c")
            .arg(&batch_path.to_string_lossy().to_string());
        cmd.stdin(std::process::Stdio::piped());
        cmd.stdout(std::process::Stdio::piped());
        cmd.stderr(std::process::Stdio::piped());
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        let output = cmd.output().map_err(|e| format!("执行 gsudo 失败: {}", e));
        let _ = std::fs::remove_dir_all(&batch_dir);
        output
    }).await.map_err(|e| format!("gsudo 执行协程失败: {}", e))?;

    match result {
        Ok(output) => {
            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                let stdout = String::from_utf8_lossy(&output.stdout);
                let msg = if stderr.is_empty() { stdout } else { stderr };
                return Err(format!("系统环境变量操作失败: {}", msg.trim()));
            }
            Ok(())
        }
        Err(e) => Err(e),
    }
}

/// 获取预设方案列表
#[tauri::command]
pub async fn get_presets() -> Result<Vec<Preset>, String> {
    let embedded = [
        ("lightweight", include_str!("../../../presets/lightweight.json")),
        ("frontend-dev", include_str!("../../../presets/frontend-dev.json")),
        ("deep-learning", include_str!("../../../presets/deep-learning.json")),
        ("python-beginner", include_str!("../../../presets/python-beginner.json")),
    ];
    let mut presets = Vec::new();
    for (_, content) in &embedded {
        let preset: Preset = serde_json::from_str(content)
            .map_err(|e| format!("解析嵌入预设失败: {}", e))?;
        presets.push(preset);
    }
    Ok(presets)
}

/// 获取预设方案详情
#[tauri::command]
pub async fn get_preset_detail(preset_id: String) -> Result<Preset, String> {
    let content = match preset_id.as_str() {
        "lightweight" => include_str!("../../../presets/lightweight.json"),
        "frontend-dev" => include_str!("../../../presets/frontend-dev.json"),
        "deep-learning" => include_str!("../../../presets/deep-learning.json"),
        "python-beginner" => include_str!("../../../presets/python-beginner.json"),
        _ => return Err(format!("预设方案 '{}' 不存在", preset_id)),
    };
    serde_json::from_str(content).map_err(|e| format!("解析预设文件失败: {}", e))
}

/// 获取设置
#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<Vec<SettingEntry>, String> {
    state.db.get_all_settings()
}

/// 更新设置
#[tauri::command]
pub async fn update_setting(key: String, value: String, state: State<'_, AppState>) -> Result<(), String> {
    state.db.set_setting(&key, &value)
}

/// 获取环境变量备份列表
#[tauri::command]
pub async fn get_env_backups(scope: EnvScope, state: State<'_, AppState>) -> Result<Vec<EnvBackup>, String> {
    let scope_str = match scope {
        EnvScope::User => "user",
        EnvScope::System => "system",
    };
    state.db.get_env_backups(scope_str)
}

/// 查看 Chocolatey 状态（简化版，用于首次引导检测）
#[tauri::command]
pub async fn check_chocolatey(state: State<'_, AppState>) -> Result<ChocoStatus, String> {
    // 快速路径：choco.exe 存在 + DB 缓存
    if choco_exe_exists() {
        let (cached_installed, cached_version) = read_choco_cache(&state.db);
        if cached_installed == Some(true) {
            return Ok(ChocoStatus { installed: true, version: cached_version, sources: vec![] });
        }
    }

    let installed = state.chocolatey.check_available().await.unwrap_or(false);
    let version = if installed {
        state.chocolatey.get_version().await.ok()
    } else {
        None
    };

    if installed {
        write_choco_cache(&state.db, true, version.as_deref());
    }

    Ok(ChocoStatus {
        installed,
        version,
        sources: vec![],
    })
}

/// 写入嵌入脚本到临时文件并执行，返回 (success, stdout, stderr)
async fn run_embedded_script(app_handle: &AppHandle, label: &str) -> (bool, String, String) {
    let tmp_dir = std::env::temp_dir().join("codeprep_choco_install");
    let _ = std::fs::remove_dir_all(&tmp_dir);
    let _ = std::fs::create_dir_all(&tmp_dir);
    let ps_path = tmp_dir.join("install.ps1");
    let _ = std::fs::write(&ps_path, CHOCO_INSTALL_PS1.as_bytes());

    let gsudo = crate::services::choco_utils::ensure_gsudo();
    emit_log(app_handle, &format!("  {} 正在通过 gsudo 提权执行 Chocolatey 安装脚本...", label), LogLevel::Info).await;

    let mut std_cmd = std::process::Command::new(gsudo);
    std_cmd.args(["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", &ps_path.to_string_lossy()])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .env("chocolateyAcceptLicense", "true");
    #[cfg(windows)]
    std_cmd.creation_flags(0x08000000);
    let mut ps_cmd = tokio::process::Command::from(std_cmd);

    let child = match ps_cmd.spawn()
    {
        Ok(c) => c,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&tmp_dir);
            emit_log(app_handle, &format!("  ❌ 启动 PowerShell 失败: {}", e), LogLevel::Error).await;
            return (false, String::new(), format!("启动 PowerShell 失败: {}", e));
        }
    };

    let output = match child.wait_with_output().await {
        Ok(o) => o,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&tmp_dir);
            emit_log(app_handle, &format!("  ❌ PowerShell 执行失败: {}", e), LogLevel::Error).await;
            return (false, String::new(), format!("PowerShell 执行失败: {}", e));
        }
    };

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    for line in stdout.lines() {
        let _ = app_handle.emit("install-log", &InstallLogEvent {
            line: format!("  {}", line),
            level: LogLevel::Info,
            timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
        });
    }

    let _ = std::fs::remove_dir_all(&tmp_dir);
    (output.status.success(), stdout, stderr)
}

/// 验证 choco --version 是否可用
async fn verify_choco() -> Option<String> {
    if let Ok(v) = run_choco(&["--version"]).await {
        if v.status.success() {
            let ver = String::from_utf8_lossy(&v.stdout).trim().to_string();
            if !ver.is_empty() {
                return Some(ver);
            }
        }
    }
    None
}

/// 判断 C:\ProgramData\chocolatey 是否存在
fn has_stale_choco_dir() -> bool {
    std::path::Path::new(r"C:\ProgramData\chocolatey").exists()
}

/// 备份并删除残留的 Chocolatey 目录
fn backup_and_remove_stale() -> Result<(), String> {
    let src = std::path::Path::new(r"C:\ProgramData\chocolatey");
    if !src.exists() {
        return Ok(());
    }
    let backup_dir = std::env::temp_dir().join("codeprep_choco_backup");
    let _ = std::fs::remove_dir_all(&backup_dir);
    let dst = backup_dir.join("chocolatey");
    // 用 PowerShell 的 Move-Item 以处理长路径/权限
    let script = format!(
        "Move-Item -Path '{}' -Destination '{}' -Force",
        src.display(),
        dst.display()
    );
    let output = std::process::Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .output()
        .map_err(|e| format!("备份残留目录失败: {}", e))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(format!("无法移除残留 Chocolatey 目录: {}", err));
    }
    Ok(())
}

/// 安装 Chocolatey（引导流程中调用，通过 gsudo 提权）
#[tauri::command]
pub async fn install_chocolatey(app_handle: AppHandle) -> Result<(), String> {
    emit_log(&app_handle, "正在检测 Chocolatey 状态...", LogLevel::Info).await;

    // ① choco --version 是否能正常执行
    if let Some(ver) = verify_choco().await {
        emit_log(&app_handle, &format!("  ✓ 检测到 Chocolatey {}，正在升级到最新版...", ver), LogLevel::Success).await;
        match run_choco(&["upgrade", "chocolatey", "--yes"]).await {
            Ok(o) if o.status.success() => {
                let new_ver = verify_choco().await.unwrap_or_default();
                emit_log(&app_handle, &format!("✓ Chocolatey 已升级到 {}", new_ver), LogLevel::Success).await;
                let state = app_handle.state::<AppState>();
                write_choco_cache(&state.db, true, Some(&new_ver));
                return Ok(());
            }
            Ok(o) => {
                let err = String::from_utf8_lossy(&o.stderr);
                emit_log(&app_handle, &format!("  ⚠ 升级失败: {}", err), LogLevel::Warning).await;
            }
            Err(e) => {
                emit_log(&app_handle, &format!("  ⚠ 升级过程出错: {}", e), LogLevel::Warning).await;
            }
        }
        emit_log(&app_handle, "  ✓ 已有可用 Chocolatey，跳过安装", LogLevel::Success).await;
        let state = app_handle.state::<AppState>();
        write_choco_cache(&state.db, true, Some(&ver));
        return Ok(());
    }

    // ③ 检查是否有残留目录
    if has_stale_choco_dir() {
        emit_log(&app_handle, "  ⚠ 发现残留的 Chocolatey 目录，正在备份并清理...", LogLevel::Warning).await;
        match backup_and_remove_stale() {
            Ok(()) => {
                emit_log(&app_handle, "  ✓ 残留目录已备份到 %TEMP%\\codeprep_choco_backup\\", LogLevel::Success).await;
            }
            Err(e) => {
                emit_log(&app_handle, &format!("  ❌ 清理残留目录失败: {}", e), LogLevel::Error).await;
                return Err(format!(
"检测到 Chocolatey 残留目录但无法自动清理。
请手动操作：
  1. 打开文件资源管理器，删除 C:\\ProgramData\\chocolatey 文件夹
  2. 返回 CodePrep 重新尝试安装
或手动安装：
  以管理员身份打开 PowerShell，执行：
    Set-ExecutionPolicy Bypass -Scope Process -Force
    [System.Net.ServicePointManager]::SecurityProtocol = 3072
    iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1')"));
            }
        }
    } else {
        emit_log(&app_handle, "  ✓ 未发现残留 Chocolatey 目录", LogLevel::Success).await;
    }

    // ④ 写入并执行嵌入的 install.ps1
    let (success, stdout, stderr) = run_embedded_script(&app_handle, "▶").await;

    // ⑤ 最终验证
    if success {
        if let Some(ver) = verify_choco().await {
            emit_log(&app_handle, &format!("✓ Chocolatey {} 安装成功", ver), LogLevel::Success).await;
            let state = app_handle.state::<AppState>();
            write_choco_cache(&state.db, true, Some(&ver));
            return Ok(());
        }
    }

    let detail = if stderr.is_empty() { &stdout } else { &stderr };
    let detail_trimmed = if detail.len() > 2000 { &detail[..2000] } else { detail };

    emit_log(&app_handle, "❌ Chocolatey 安装失败", LogLevel::Error).await;
    Err(format!(
"Chocolatey 安装失败。
PowerShell 输出：
{}

可能原因和解决方法：
  1. 残留目录未清理干净 → 手动删除 C:\\ProgramData\\chocolatey 后重试
  2. 网络问题 → 检查代理/VPN 设置
  3. 系统策略阻止 → 以管理员身份打开 PowerShell 手动执行：
     Set-ExecutionPolicy Bypass -Scope Process -Force
     [System.Net.ServicePointManager]::SecurityProtocol = 3072
     iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1')", detail_trimmed))
}

/// 发送日志事件
async fn emit_log(app_handle: &AppHandle, line: &str, level: LogLevel) {
    let _ = app_handle.emit("install-log", &InstallLogEvent {
        line: line.to_string(),
        level,
        timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
    });
}

/// 配置国内镜像源
#[tauri::command]
pub async fn configure_mirror(mirror_url: String, mirror_name: String) -> Result<(), String> {
    // 检查 Chocolatey 是否可用
    let choco_test = run_choco(&["--version"]).await;
    if !choco_test.map(|o| o.status.success()).unwrap_or(false) {
        return Err("Chocolatey 未安装，无法配置镜像源".to_string());
    }

    // 添加新源
    let add = run_choco(&["source", "add", "--name", mirror_name.as_str(), "--source", mirror_url.as_str()])
        .await
        .map_err(|e| format!("添加镜像源失败: {}", e))?;

    if !add.status.success() {
        return Err(String::from_utf8_lossy(&add.stderr).to_string());
    }

    // 禁用默认源
    let disable = run_choco(&["source", "disable", "--name", "chocolatey"])
        .await
        .map_err(|e| format!("禁用默认源失败: {}", e))?;

    if disable.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&disable.stderr).to_string())
    }
}

/// 编译期嵌入的预置包索引
const PACKAGE_INDEX_JSON: &str = include_str!("../../../presets/packages_index.json");

/// 导入预置包索引到数据库
#[tauri::command]
pub fn import_package_index(state: State<'_, AppState>) -> Result<(), String> {
    // 检查是否已导入
    if let Ok(Some(val)) = state.db.get_setting("index_imported") {
        if val == "true" {
            return Ok(());
        }
    }
    let entries: Vec<PackageIndexEntry> = serde_json::from_str(PACKAGE_INDEX_JSON)
        .map_err(|e| format!("解析预置包索引失败: {}", e))?;
    state.db.import_package_index(&entries)?;
    state.db.set_setting("index_imported", "true")?;
    Ok(())
}

/// 获取预置包索引（前 60 个热门包）
#[tauri::command]
pub fn get_package_index(state: State<'_, AppState>) -> Result<Vec<crate::models::Package>, String> {
    let query = SearchQuery {
        query: String::new(),
        source: None,
        category: None,
        page: 1,
        page_size: 60,
    };
    let result = state.db.search_packages(&query)?;
    Ok(result.packages)
}

/// 获取包的所有版本（从远程实时获取并缓存）
#[tauri::command]
pub async fn fetch_package_versions(
    package_name: String,
    source: String,
    state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
    let manager = state.get_manager(&source)?;
    let mut versions = manager.list_versions(&package_name).await?;

    // semver 降序排序
    versions.sort_by(|a, b| {
        let va = Version::parse(a).ok();
        let vb = Version::parse(b).ok();
        match (va, vb) {
            (Some(va), Some(vb)) => vb.cmp(&va),
            _ => b.cmp(a),
        }
    });

    state.db.set_package_versions(&package_name, &source, &versions)?;
    Ok(versions)
}

/// 设置 Chocolatey 镜像源
/// mode: "official" | "custom"
#[tauri::command]
pub async fn set_choco_source(state: State<'_, AppState>, mode: String, mirror_url: Option<String>) -> Result<(), String> {
    let target_url = match mode.as_str() {
        "official" => "https://community.chocolatey.org/api/v2/".to_string(),
        "custom" => mirror_url.clone().ok_or("自定义模式需要提供 mirror_url")?,
        _ => return Err(format!("未知模式: {}", mode)),
    };

    // 如果目标源与当前源一致，跳过
    let current_mode = state.db.get_setting("choco_source_mode").ok().flatten().unwrap_or_else(|| "official".to_string());
    let current_url = state.db.get_setting("choco_source_url").ok().flatten().unwrap_or_else(|| "https://community.chocolatey.org/api/v2/".to_string());
    if current_mode == mode && current_url == target_url {
        return Ok(());
    }

    let source_url = target_url;

    // 先移除旧自定义源（忽略不存在错误）
    let _ = run_choco(&["source", "remove", "--name", "codeprep-mirror"])
        .await;

    if mode == "official" {
        // 恢复默认源
        let enable = run_choco(&["source", "enable", "--name", "chocolatey"])
            .await
            .map_err(|e| format!("启用默认源失败: {}", e))?;
        if !enable.status.success() {
            return Err(String::from_utf8_lossy(&enable.stderr).to_string());
        }
    } else {
        // 禁用默认源，添加自定义镜像源
        let _ = run_choco(&["source", "disable", "--name", "chocolatey"])
            .await;

        let add = run_choco(&["source", "add", "--name", "codeprep-mirror", "--source", source_url.as_str()])
            .await
            .map_err(|e| format!("添加镜像源失败: {}", e))?;
        if !add.status.success() {
            return Err(String::from_utf8_lossy(&add.stderr).to_string());
        }
    }

    // 持久化当前源信息
    state.db.set_setting("choco_source_mode", &mode)?;
    state.db.set_setting("choco_source_url", &source_url)?;

    Ok(())
}

/// 获取当前 Chocolatey 镜像源
#[tauri::command]
pub fn get_choco_source(state: State<'_, AppState>) -> ChocoSourceInfo {
    let mode = state.db.get_setting("choco_source_mode").ok().flatten()
        .unwrap_or_else(|| "official".to_string());
    let url = state.db.get_setting("choco_source_url").ok().flatten()
        .unwrap_or_else(|| "https://community.chocolatey.org/api/v2/".to_string());
    ChocoSourceInfo { mode, url }
}

/// 获取应用版本
#[tauri::command]
pub fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// 获取磁盘统计信息（简化版，仅获取系统分区信息）
#[tauri::command]
pub async fn get_disk_stats(state: State<'_, AppState>) -> Result<DiskStats, String> {
    use sysinfo::Disks;

    let installed = state.db.get_installed_packages()?;
    let total = installed.len() as u64;

    // 获取磁盘分区信息
    let disks = Disks::new_with_refreshed_list();
    let partitions: Vec<DiskPartition> = disks.iter().map(|d| {
        DiskPartition {
            drive_letter: d.name().to_string_lossy().to_string(),
            total_bytes: d.total_space(),
            used_bytes: d.total_space() - d.available_space(),
            available_bytes: d.available_space(),
        }
    }).collect();

    Ok(DiskStats {
        total_installed: total,
        total_disk_usage: 0,
        recent_installs: 0,
        category_stats: vec![],
        disk_partitions: partitions,
        package_usage: vec![],
        trends: vec![],
        cleanup_suggestions: vec![],
    })
}

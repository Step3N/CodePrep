use async_trait::async_trait;
use tokio::sync::mpsc::Sender;
use tokio::process::Command;
use tokio::io::{AsyncBufReadExt, BufReader};

use super::package_manager::{PackageManager, RawPackage, RawInstalledPackage, PackageInfo};

/// WinGet 包管理器后端
pub struct WinGetBackend;

impl WinGetBackend {
    pub fn new() -> Self {
        Self
    }

    /// 执行 winget 命令并实时输出日志
    async fn run_winget_stream(
        args: &[&str],
        log_tx: Sender<String>,
        package_name: &str,
        action: &str,
    ) -> Result<(), String> {
        let mut child = Command::new("winget")
            .args(args)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| format!("启动 winget {} 失败: {}", action, e))?;

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        let tx1 = log_tx.clone();
        let tx2 = log_tx.clone();
        let stdout_handle = tokio::spawn(async move {
            if let Some(out) = stdout {
                let reader = BufReader::new(out);
                let mut lines = reader.lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    let _ = tx1.send(format!("{}\n", line)).await;
                }
            }
        });

        let stderr_handle = tokio::spawn(async move {
            if let Some(err) = stderr {
                let reader = BufReader::new(err);
                let mut lines = reader.lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    let _ = tx2.send(format!("{}\n", line)).await;
                }
            }
        });

        let status = child.wait().await
            .map_err(|e| format!("等待 winget {} 完成失败: {}", action, e))?;

        let _ = stdout_handle.await;
        let _ = stderr_handle.await;

        if status.success() {
            let _ = log_tx.send(format!("✓ {} {}成功\n", package_name, action)).await;
            Ok(())
        } else {
            Err(format!("{} {} 失败", action, package_name))
        }
    }
}

#[async_trait]
impl PackageManager for WinGetBackend {
    fn name(&self) -> &'static str {
        "winget"
    }

    async fn check_available(&self) -> Result<bool, String> {
        let output = Command::new("winget")
            .arg("--version")
            .output()
            .await;
        match output {
            Ok(o) => Ok(o.status.success()),
            Err(_) => Ok(false),
        }
    }

    async fn get_version(&self) -> Result<String, String> {
        let output = Command::new("winget")
            .arg("--version")
            .output()
            .await
            .map_err(|e| format!("winget 不可用: {}", e))?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            Err("winget 不可用".to_string())
        }
    }

    async fn search(&self, query: &str) -> Result<Vec<RawPackage>, String> {
        let output = Command::new("winget")
            .args(["search", "--accept-source-agreements", "--query", query, "--limit", "20"])
            .output()
            .await
            .map_err(|e| format!("winget search 失败: {}", e))?;
        if !output.status.success() {
            return Ok(Vec::new());
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut packages = Vec::new();
        for line in stdout.lines().skip(2) {
            let line = line.trim();
            if line.is_empty() || line.contains("---") || line.contains("Name") { continue; }
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 3 {
                packages.push(RawPackage {
                    id: parts[1].to_string(),
                    name: parts[0].to_string(),
                    version: parts[2].to_string(),
                    description: String::new(),
                    source: "winget".to_string(),
                });
            }
        }
        Ok(packages)
    }

    async fn search_all(&self) -> Result<Vec<RawPackage>, String> {
        // winget search 需要在首次使用时同意源协议
        // --accept-source-agreements 自动同意
        let output = Command::new("winget")
            .args(["search", "--accept-source-agreements", "--query", "", "--limit", "1000"])
            .output()
            .await
            .map_err(|e| format!("winget search 失败: {}", e))?;

        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut packages = Vec::new();

        // winget 输出是表格格式，跳过表头行
        for line in stdout.lines().skip(2) {
            let line = line.trim();
            if line.is_empty() || line.contains("---") || line.contains("Name") {
                continue;
            }
            // 简单按空格拆分，取前两列：Name Id Version
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 3 {
                let name = parts[0].to_string();
                let id = parts[1].to_string();
                let version = parts[2].to_string();
                packages.push(RawPackage {
                    id,
                    name,
                    version,
                    description: String::new(),
                    source: "winget".to_string(),
                });
            }
        }

        Ok(packages)
    }

    async fn list_installed(&self) -> Result<Vec<RawInstalledPackage>, String> {
        let output = Command::new("winget")
            .args(["list", "--accept-source-agreements"])
            .output()
            .await
            .map_err(|e| format!("winget list 失败: {}", e))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut packages = Vec::new();

        for line in stdout.lines().skip(2) {
            let line = line.trim();
            if line.is_empty() || line.contains("---") || line.contains("Name") {
                continue;
            }
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                let name = parts[0].to_string();
                let version = parts[1].to_string();
                packages.push(RawInstalledPackage { name, version });
            }
        }

        Ok(packages)
    }

    async fn install(&self, package_name: &str, log_tx: Sender<String>) -> Result<(), String> {
        let _ = log_tx.send(format!("正在安装 {} (通过 winget)...\n", package_name)).await;
        Self::run_winget_stream(
            &["install", "--id", package_name, "--silent", "--accept-source-agreements", "--accept-package-agreements"],
            log_tx,
            package_name, "安装",
        ).await
    }

    async fn uninstall(&self, package_name: &str, log_tx: Sender<String>) -> Result<(), String> {
        let _ = log_tx.send(format!("正在卸载 {}...\n", package_name)).await;
        Self::run_winget_stream(
            &["uninstall", "--id", package_name, "--silent"],
            log_tx,
            package_name, "卸载",
        ).await
    }

    async fn upgrade(&self, package_name: &str, log_tx: Sender<String>) -> Result<(), String> {
        let _ = log_tx.send(format!("正在更新 {}...\n", package_name)).await;
        Self::run_winget_stream(
            &["upgrade", "--id", package_name, "--silent", "--accept-source-agreements", "--accept-package-agreements"],
            log_tx,
            package_name, "更新",
        ).await
    }

    async fn list_versions(&self, package_name: &str) -> Result<Vec<String>, String> {
        let output = Command::new("winget")
            .args(["show", "--id", package_name, "--accept-source-agreements", "--versions"])
            .output()
            .await
            .map_err(|e| format!("winget show versions 失败: {}", e))?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        let versions: Vec<String> = stdout.lines()
            .skip_while(|l| !l.contains("Versions"))
            .skip(1)
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        // winget 返回的版本默认最新在前
        if versions.is_empty() {
            return Err(format!("未找到 {} 的版本信息", package_name));
        }
        Ok(versions)
    }

    async fn get_package_info(&self, package_name: &str) -> Result<PackageInfo, String> {
        let output = Command::new("winget")
            .args(["show", "--id", package_name, "--accept-source-agreements"])
            .output()
            .await
            .map_err(|e| format!("winget show 失败: {}", e))?;

        let stdout = String::from_utf8_lossy(&output.stdout);

        // 从 winget show 的表格输出中提取信息
        let name = stdout.lines()
            .find(|l| l.contains("Name:"))
            .and_then(|l| l.split(':').nth(1))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();

        let version = stdout.lines()
            .find(|l| l.contains("Version:"))
            .and_then(|l| l.split(':').nth(1))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();

        let description = stdout.lines()
            .find(|l| l.contains("Description:"))
            .and_then(|l| l.split(':').nth(1))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();

        let home_url = stdout.lines()
            .find(|l| l.contains("Homepage:"))
            .and_then(|l| {
                let idx = l.find(':').unwrap_or(0);
                Some(l[idx+1..].trim().to_string())
            })
            .unwrap_or_default();

        Ok(PackageInfo {
            name,
            version,
            description,
            home_url,
            license_info: String::new(),
        })
    }
}

use async_trait::async_trait;
use regex::Regex;
use tokio::sync::mpsc::Sender;

use super::package_manager::{PackageManager, RawPackage, RawInstalledPackage, PackageInfo};
use super::choco_utils::{run_choco, run_choco_stream};

/// Chocolatey 包管理器后端
pub struct ChocolateyBackend;

impl ChocolateyBackend {
    pub fn new() -> Self {
        Self
    }

    /// 解析 Chocolatey 的管道输出格式 "name|version"
    fn parse_pipe_output(output: &str) -> Vec<(String, String)> {
        let mut results = Vec::new();
        for line in output.lines() {
            let line = line.trim();
            if line.is_empty() { continue; }
            if let Some((name, version)) = line.split_once('|') {
                results.push((name.trim().to_string(), version.trim().to_string()));
            }
        }
        results
    }
}

#[async_trait]
impl PackageManager for ChocolateyBackend {
    fn name(&self) -> &'static str {
        "chocolatey"
    }

    async fn check_available(&self) -> Result<bool, String> {
        let output = run_choco(&["--version"]).await?;
        Ok(output.status.success())
    }

    async fn get_version(&self) -> Result<String, String> {
        let output = run_choco(&["--version"]).await?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
        }
    }

    async fn search(&self, query: &str) -> Result<Vec<RawPackage>, String> {
        let output = run_choco(&["search", query, "--limit-output", "--page-size", "50"]).await?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        let parsed = Self::parse_pipe_output(&stdout);
        let packages = parsed.into_iter().map(|(name, version)| {
            RawPackage {
                id: format!("choco-{}", &name),
                name,
                version,
                description: String::new(),
                source: "chocolatey".to_string(),
            }
        }).collect();
        Ok(packages)
    }

    async fn search_all(&self) -> Result<Vec<RawPackage>, String> {
        let output = run_choco(&["search", "", "--limit-output"]).await?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            if !stderr.contains("ERROR") && !stderr.contains("Error") {
                // continue
            } else {
                return Err(format!("choco search 出错: {}", stderr));
            }
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let parsed = Self::parse_pipe_output(&stdout);

        let packages = parsed.into_iter().map(|(name, version)| {
            RawPackage {
                id: format!("choco-{}", &name),
                name,
                version,
                description: String::new(),
                source: "chocolatey".to_string(),
            }
        }).collect();

        Ok(packages)
    }

    async fn list_installed(&self) -> Result<Vec<RawInstalledPackage>, String> {
        let output = run_choco(&["list", "--local-only", "--limit-output"]).await?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let parsed = Self::parse_pipe_output(&stdout);

        let packages = parsed.into_iter().map(|(name, version)| {
            RawInstalledPackage { name, version }
        }).collect();

        Ok(packages)
    }

    async fn install(&self, package_name: &str, log_tx: Sender<String>) -> Result<(), String> {
        let _ = log_tx.send(format!("正在安装 {} (通过 Chocolatey)...\n", package_name)).await;

        let result = run_choco_stream(
            &["install", package_name, "--yes", "--limit-output"],
            log_tx.clone(),
        ).await;

        match result {
            Ok(()) => {
                let _ = log_tx.send(format!("✓ {} 安装成功\n", package_name)).await;
                Ok(())
            }
            Err(e) => Err(e),
        }
    }

    async fn uninstall(&self, package_name: &str, log_tx: Sender<String>) -> Result<(), String> {
        let _ = log_tx.send(format!("正在卸载 {}...\n", package_name)).await;

        let result = run_choco_stream(
            &["uninstall", package_name, "--yes", "--limit-output"],
            log_tx.clone(),
        ).await;

        match result {
            Ok(()) => {
                let _ = log_tx.send(format!("✓ {} 卸载成功\n", package_name)).await;
                Ok(())
            }
            Err(e) => Err(e),
        }
    }

    async fn upgrade(&self, package_name: &str, log_tx: Sender<String>) -> Result<(), String> {
        let _ = log_tx.send(format!("正在更新 {}...\n", package_name)).await;

        let result = run_choco_stream(
            &["upgrade", package_name, "--yes", "--limit-output"],
            log_tx.clone(),
        ).await;

        match result {
            Ok(()) => {
                let _ = log_tx.send(format!("✓ {} 更新成功\n", package_name)).await;
                Ok(())
            }
            Err(e) => Err(e),
        }
    }

    async fn list_versions(&self, package_name: &str) -> Result<Vec<String>, String> {
        let output = run_choco(&["search", package_name, "--limit-output", "--exact"]).await?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        let versions: Vec<String> = Self::parse_pipe_output(&stdout).into_iter()
            .map(|(_, v)| v)
            .collect();
        if versions.is_empty() {
            return Err(format!("未找到 {} 的版本信息", package_name));
        }
        Ok(versions)
    }

    async fn get_package_info(&self, package_name: &str) -> Result<PackageInfo, String> {
        let output = run_choco(&["info", package_name, "--limit-output"]).await?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        // Chocolatey info output parsing — simplified
        let re = Regex::new(r"([^|]*)\|([^|]*)\|([^|]*)").unwrap();

        if let Some(caps) = re.captures(&stdout) {
            Ok(PackageInfo {
                name: caps.get(1).map_or("", |m| m.as_str()).trim().to_string(),
                version: caps.get(2).map_or("", |m| m.as_str()).trim().to_string(),
                description: caps.get(3).map_or("", |m| m.as_str()).trim().to_string(),
                home_url: String::new(),
                license_info: String::new(),
            })
        } else {
            Ok(PackageInfo {
                name: package_name.to_string(),
                version: String::new(),
                description: stdout.trim().to_string(),
                home_url: String::new(),
                license_info: String::new(),
            })
        }
    }
}

pub mod choco_utils;
pub mod database;
pub mod package_manager;
pub mod chocolatey;
pub mod winget;

use database::DatabaseService;
use package_manager::PackageManager;

/// 应用状态 - 所有共享状态集中管理
pub struct AppState {
    pub db: DatabaseService,
    pub chocolatey: Box<dyn PackageManager>,
    pub winget: Box<dyn PackageManager>,
}

impl AppState {
    pub fn new(db: DatabaseService) -> Self {
        Self {
            db,
            chocolatey: Box::new(chocolatey::ChocolateyBackend::new()),
            winget: Box::new(winget::WinGetBackend::new()),
        }
    }

    /// 根据来源名称获取包管理器
    pub fn get_manager(&self, source: &str) -> Result<&dyn PackageManager, String> {
        match source {
            "chocolatey" | "choco" => Ok(self.chocolatey.as_ref()),
            "winget" => Ok(self.winget.as_ref()),
            _ => Err(format!("不支持的包管理器: {}", source)),
        }
    }
}

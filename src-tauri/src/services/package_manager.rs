use async_trait::async_trait;
use tokio::sync::mpsc::Sender;

/// 包管理器统一接口
#[async_trait]
pub trait PackageManager: Send + Sync {
    /// 名称标识
    fn name(&self) -> &'static str;

    /// 检测是否可用
    async fn check_available(&self) -> Result<bool, String>;

    /// 获取版本号
    async fn get_version(&self) -> Result<String, String>;

    /// 搜索所有包（用于缓存同步）
    async fn search_all(&self) -> Result<Vec<RawPackage>, String>;

    /// 精确搜索指定关键词（用于远程降级）
    async fn search(&self, query: &str) -> Result<Vec<RawPackage>, String>;

    /// 获取本地已安装列表
    async fn list_installed(&self) -> Result<Vec<RawInstalledPackage>, String>;

    /// 安装包
    async fn install(&self, package_name: &str, log_tx: Sender<String>) -> Result<(), String>;

    /// 卸载包
    async fn uninstall(&self, package_name: &str, log_tx: Sender<String>) -> Result<(), String>;

    /// 更新包
    async fn upgrade(&self, package_name: &str, log_tx: Sender<String>) -> Result<(), String>;

    /// 获取包信息
    async fn get_package_info(&self, package_name: &str) -> Result<PackageInfo, String>;

    /// 获取包的所有版本列表
    async fn list_versions(&self, package_name: &str) -> Result<Vec<String>, String>;
}

/// 原始包数据（从包管理器解析）
#[derive(Debug, Clone)]
pub struct RawPackage {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub source: String,
}

/// 已安装原始数据
#[derive(Debug, Clone)]
pub struct RawInstalledPackage {
    pub name: String,
    pub version: String,
}

/// 包信息
#[derive(Debug, Clone)]
pub struct PackageInfo {
    pub name: String,
    pub version: String,
    pub description: String,
    pub home_url: String,
    pub license_info: String,
}

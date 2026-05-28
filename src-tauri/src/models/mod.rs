use serde::{Deserialize, Serialize};

/// 搜索来源
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum PackageSource {
    Chocolatey,
    WinGet,
}

impl PackageSource {
    pub fn as_str(&self) -> &'static str {
        match self {
            PackageSource::Chocolatey => "chocolatey",
            PackageSource::WinGet => "winget",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "chocolatey" | "choco" => Some(PackageSource::Chocolatey),
            "winget" | "win-get" => Some(PackageSource::WinGet),
            _ => None,
        }
    }
}

/// 搜索结果中的包
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub tags: String,
    pub category: String,
    pub source: PackageSource,
    pub download_count: i64,
    pub icon_url: String,
    pub home_url: String,
    pub license_info: String,
    pub installed: bool,
    pub installed_version: Option<String>,
}

/// 包详情
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageDetail {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub tags: Vec<String>,
    pub category: String,
    pub source: PackageSource,
    pub download_count: i64,
    pub icon_url: String,
    pub home_url: String,
    pub license_info: String,
    pub install_command: String,
    pub versions: Vec<String>,
}

/// 预置包索引条目（无版本，仅用于初始导入）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageIndexEntry {
    pub name: String,
    pub source: String,
    pub description: String,
    pub category: String,
    pub tags: String,
}

/// 已安装的包
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledPackage {
    pub id: i64,
    pub package_name: String,
    pub source: PackageSource,
    pub installed_version: String,
    pub install_date: String,
    pub install_path: String,
    pub disk_usage_bytes: i64,
    pub has_update: bool,
    pub latest_version: Option<String>,
}

/// 搜索请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchQuery {
    pub query: String,
    pub source: Option<PackageSource>,
    pub category: Option<String>,
    pub page: u32,
    pub page_size: u32,
}

/// 搜索结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub total: u64,
    pub page: u32,
    pub page_size: u32,
    pub packages: Vec<Package>,
}

/// 环境变量
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvVar {
    pub name: String,
    pub value: String,
    pub is_path: bool,
    pub path_entries: Vec<PathEntry>,
}

/// PATH 路径条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathEntry {
    pub path: String,
    pub exists: bool,
    pub is_duplicate: bool,
}

/// 环境变量变更
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvChange {
    pub action: EnvAction,
    pub name: String,
    pub value: String,
}

/// 环境变量操作类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EnvAction {
    Add,
    Modify,
    Delete,
}

/// 环境变量作用域
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EnvScope {
    User,
    System,
}

/// 环境变量备份
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvBackup {
    pub id: i64,
    pub created_at: String,
    pub scope: EnvScope,
    pub description: String,
}

/// 预设方案
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub description: String,
    pub icon: String,
    pub target_users: String,
    pub estimated_time_minutes: u32,
    pub estimated_disk_gb: u32,
    pub packages: Vec<PresetPackage>,
    pub post_install_hints: Vec<String>,
}

/// 预设方案中的包定义
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresetPackage {
    pub name: String,
    pub source: String,
    pub version: String,
    pub required: bool,
}

/// 磁盘统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskStats {
    pub total_installed: u64,
    pub total_disk_usage: u64,
    pub recent_installs: u64,
    pub category_stats: Vec<CategoryStat>,
    pub disk_partitions: Vec<DiskPartition>,
    pub package_usage: Vec<PackageDiskUsage>,
    pub trends: Vec<MonthlyTrend>,
    pub cleanup_suggestions: Vec<CleanupSuggestion>,
}

/// 分类统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryStat {
    pub category: String,
    pub count: u64,
    pub total_bytes: u64,
}

/// 磁盘分区
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskPartition {
    pub drive_letter: String,
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
}

/// 包磁盘占用
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageDiskUsage {
    pub package_name: String,
    pub version: String,
    pub path: String,
    pub size_bytes: u64,
    pub is_large: bool,
}

/// 月度趋势
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonthlyTrend {
    pub month: String,
    pub install_count: u64,
    pub size_growth_bytes: u64,
}

/// 清理建议
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanupSuggestion {
    pub package_name: String,
    pub reason: CleanupReason,
    pub size_bytes: u64,
}

/// 清理原因
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CleanupReason {
    DuplicateVersion,
    Outdated,
    TemporaryCache,
}

/// Chocolatey 状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChocoStatus {
    pub installed: bool,
    pub version: Option<String>,
    pub sources: Vec<ChocoSource>,
}

/// Chocolatey 源
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChocoSource {
    pub name: String,
    pub url: String,
    pub disabled: bool,
}

/// Chocolatey 源信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChocoSourceInfo {
    pub mode: String,
    pub url: String,
}

/// 同步结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncResult {
    pub chocolatey_count: u64,
    pub winget_count: u64,
    pub total_count: u64,
    pub installed_count: u64,
    pub duration_ms: u64,
}

/// 导入项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportItem {
    pub package_name: String,
    pub source: String,
    pub version: String,
    pub install: bool,
}

/// 安装日志事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallLogEvent {
    pub line: String,
    pub level: LogLevel,
    pub timestamp: String,
}

/// 日志级别
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Info,
    Success,
    Warning,
    Error,
}

/// 设置键值对
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingEntry {
    pub key: String,
    pub value: String,
}

/// 包管理器状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManagerStatus {
    pub chocolatey: ChocoStatus,
    pub winget: Option<VersionInfo>,
    pub gsudo: Option<VersionInfo>,
    pub last_cache_sync: Option<String>,
}

/// 版本信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionInfo {
    pub available: bool,
    pub version: Option<String>,
}

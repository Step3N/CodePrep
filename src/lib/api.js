import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

// ── 系统状态 ──
export const getManagerStatus = () => invoke('get_manager_status');
export const getAppVersion = () => invoke('get_app_version');
export const checkChocolatey = () => invoke('check_chocolatey');

// ── 包搜索/详情 ──
export const searchPackages = (query, source, category, page, pageSize) =>
  invoke('search_packages', { query, source, category, page, pageSize: pageSize ?? 20 });

export const searchPackagesLocal = (query, source, category, page, pageSize) =>
  invoke('search_packages', { query, source, category, page, pageSize: pageSize ?? 60, localOnly: true });

export const getPackageDetail = (packageName, source) =>
  invoke('get_package_detail', { packageName, source });

export const getPackageIndex = () => invoke('get_package_index');

export const fetchPackageVersions = (packageName, source) =>
  invoke('fetch_package_versions', { packageName, source });

// ── 包安装/卸载/更新 ──
export const installPackage = (packageName, source, version) =>
  invoke('install_package', { packageName, source, version });

export const uninstallPackage = (packageName, source) =>
  invoke('uninstall_package', { packageName, source });

export const upgradePackage = (packageName, source) =>
  invoke('upgrade_package', { packageName, source });

export const getInstalledPackages = () => invoke('get_installed_packages');

export const exportInstalledList = () => invoke('export_installed_list');

export const importInstalledList = (json) => invoke('import_installed_list', { json });

// ── 缓存同步 ──
export const syncPackageCache = () => invoke('sync_package_cache');

// ── 预设方案 ──
export const getPresets = () => invoke('get_presets');
export const getPresetDetail = (presetId) => invoke('get_preset_detail', { presetId });

// ── 环境变量 ──
export const readEnvVars = (scope) => invoke('read_env_vars', { scope });
export const applyEnvChanges = (changes, scope) => invoke('apply_env_changes', { changes, scope });
export const getEnvBackups = (scope) => invoke('get_env_backups', { scope });

// ── 设置 ──
export const getSettings = () => invoke('get_settings');
export const updateSetting = (key, value) => invoke('update_setting', { key, value });

// ── 预置索引 ──
export const importPackageIndex = () => invoke('import_package_index');

// ── 引导流程 ──
export const installChocolatey = () => invoke('install_chocolatey');
export const configureMirror = (mirrorUrl, mirrorName) =>
  invoke('configure_mirror', { mirrorUrl, mirrorName });
export const setChocoSource = (mode, mirrorUrl) =>
  invoke('set_choco_source', { mode, mirrorUrl });
export const getChocoSource = () => invoke('get_choco_source');

// ── 统计 ──
export const getDiskStats = () => invoke('get_disk_stats');

// ── 事件监听 ──
export const onInstallLog = (callback) => listen('install-log', callback);
export const onInstallComplete = (callback) => listen('install-complete', callback);
export const onSyncComplete = (callback) => listen('sync-complete', callback);

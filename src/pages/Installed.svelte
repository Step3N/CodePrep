<script>
  import { onMount } from 'svelte';
  import { getInstalledPackages, uninstallPackage, upgradePackage, onInstallLog } from '../lib/api.js';
  import { installedPackages } from '../lib/stores/packages.js';
  import { addLog } from '../lib/stores/installQueue.js';
  import { addToast } from '../lib/stores/toast.js';

  let loading = $state(true);
  let uninstalling = $state(null);
  let upgrading = $state(null);

  onMount(async () => {
    await loadPackages();
    loading = false;
    const unlisten = await onInstallLog((event) => {
      addLog(event.payload.line);
    });
    return () => unlisten();
  });

  async function loadPackages() {
    try {
      const pkgs = await getInstalledPackages();
      installedPackages.set(pkgs);
    } catch (e) {
      addToast('加载已安装列表失败', 'error');
    }
  }

  async function handleUninstall(pkg) {
    uninstalling = pkg.package_name;
    try {
      await uninstallPackage(pkg.package_name, pkg.source);
      addToast(`${pkg.package_name} 已卸载`, 'success');
      await loadPackages();
    } catch (e) {
      addToast(`卸载失败: ${e}`, 'error');
    } finally {
      uninstalling = null;
    }
  }

  async function handleUpgrade(pkg) {
    upgrading = pkg.package_name;
    try {
      await upgradePackage(pkg.package_name, pkg.source);
      addToast(`${pkg.package_name} 已更新`, 'success');
      await loadPackages();
    } catch (e) {
      addToast(`更新失败: ${e}`, 'error');
    } finally {
      upgrading = null;
    }
  }
</script>

<div class="installed">
  <h2 class="page-title">✅ 已安装软件</h2>
  <p class="page-subtitle">共 {$installedPackages.length} 个软件</p>

  {#if loading}
    <div class="empty-state">
      <div class="spinner"></div>
      <p>加载中...</p>
    </div>
  {:else if $installedPackages.length === 0}
    <div class="empty-state">
      <div class="icon">📦</div>
      <h3>尚未安装任何软件</h3>
      <p>去"发现"页面搜索并安装你需要的开发工具</p>
    </div>
  {:else}
    <div class="package-table">
      <div class="table-header">
        <span class="col-name">名称</span>
        <span class="col-version">版本</span>
        <span class="col-source">来源</span>
        <span class="col-date">安装日期</span>
        <span class="col-actions">操作</span>
      </div>
      {#each $installedPackages as pkg (pkg.id)}
        <div class="table-row">
          <span class="col-name">
            <span>📦</span>
            <span class="pkg-name">{pkg.package_name}</span>
          </span>
          <span class="col-version">{pkg.installed_version}</span>
          <span class="col-source">
            <span class="badge" class:badge-choco={pkg.source === 'chocolatey'} class:badge-winget={pkg.source === 'winget'}>
              {pkg.source}
            </span>
          </span>
          <span class="col-date">{pkg.install_date?.split(' ')[0] || '-'}</span>
          <span class="col-actions">
            <button class="btn btn-sm btn-primary" onclick={() => handleUpgrade(pkg)} disabled={upgrading === pkg.package_name}>
              {upgrading === pkg.package_name ? '...' : '更新'}
            </button>
            <button class="btn btn-sm btn-danger" onclick={() => handleUninstall(pkg)} disabled={uninstalling === pkg.package_name}>
              {uninstalling === pkg.package_name ? '...' : '卸载'}
            </button>
          </span>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .installed { max-width: 960px; margin: 0 auto; }
  .page-title { font-size: 24px; margin-bottom: 8px; }
  .page-subtitle { color: var(--text-secondary); margin-bottom: 20px; }
  .package-table { display: flex; flex-direction: column; gap: 4px; }
  .table-header, .table-row {
    display: grid;
    grid-template-columns: 3fr 1.5fr 1fr 1.5fr 1.5fr;
    gap: 8px;
    align-items: center;
    padding: 10px 12px;
    font-size: 13px;
  }
  .table-header {
    background: var(--bg-secondary);
    border-radius: 6px;
    font-weight: 600;
    color: var(--text-secondary);
  }
  .table-row {
    background: var(--bg-card);
    border: 1px solid var(--border);
    border-radius: 6px;
  }
  .col-name { display: flex; align-items: center; gap: 6px; }
  .col-actions { display: flex; gap: 4px; }
</style>

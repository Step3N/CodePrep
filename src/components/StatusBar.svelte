<script>
  import { invoke } from '@tauri-apps/api/core';
  import { addToast } from '../lib/stores/toast.js';
  import { theme, toggleTheme } from '../lib/stores/theme.js';
  import { getManagerStatus, getInstalledPackages, syncPackageCache, onSyncComplete } from '../lib/api.js';
  import { installedPackages } from '../lib/stores/packages.js';
  import { onMount, onDestroy } from 'svelte';

  let status = $state({ chocolatey: { installed: false }, lastCacheSync: null });
  let syncLoading = $state(false);

  onMount(async () => {
    try {
      status = await getManagerStatus();
    } catch (e) { /* ignore */ }
    try {
      const pkgs = await getInstalledPackages();
      installedPackages.set(pkgs);
    } catch (e) { /* ignore */ }
  });

  const unlistenSync = onSyncComplete((event) => {
    syncLoading = false;
    status.lastCacheSync = new Date().toLocaleString();
  });

  onDestroy(() => {
    if (unlistenSync) unlistenSync.then(fn => fn());
  });

  async function openLog() {
    try {
      await invoke('open_log_file');
    } catch (e) {
      addToast(`打开日志失败: ${e}`, 'error');
    }
  }

  async function handleSync() {
    syncLoading = true;
    try {
      await syncPackageCache();
    } catch (e) {
      syncLoading = false;
    }
  }
</script>

<header class="status-bar">
  <div class="status-left">
    <span class="status-item">
      <span class="dot" class:dot-green={status.chocolatey?.installed} class:dot-red={!status.chocolatey?.installed}></span>
      {status.chocolatey?.installed ? 'Chocolatey ' + (status.chocolatey.version || '') : 'Choco 未安装'}
    </span>
    {#if status.winget?.available}
      <span class="status-item">
        <span class="dot dot-green"></span> winget
      </span>
    {/if}
    {#if status.gsudo?.available}
      <span class="status-item">
        <span class="dot dot-green"></span> gsudo
      </span>
    {/if}
  </div>
  <div class="status-right">
    {#if status.lastCacheSync}
      <span class="status-item text-muted">同步: {status.lastCacheSync}</span>
    {/if}
    <button class="btn-ghost btn-sm" onclick={openLog}>📋 日志</button>
    <button class="btn-ghost btn-sm" onclick={handleSync} disabled={syncLoading}>
      {syncLoading ? '同步中...' : '🔄 同步'}
    </button>
    <button class="btn-ghost btn-sm" onclick={toggleTheme}>
      {$theme === 'light' ? '🌙' : '☀️'}
    </button>
  </div>
</header>

<style>
  .status-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 32px;
    padding: 0 12px;
    background: var(--bg-secondary);
    border-top: 1px solid var(--border);
    font-size: 12px;
    color: var(--text-secondary);
  }
  .status-left, .status-right {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .status-item {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--text-muted);
  }
  .dot-green { background: var(--success); }
  .dot-red { background: var(--error); }
  .btn-ghost {
    background: transparent;
    border: none;
    cursor: pointer;
    font-size: 12px;
    color: var(--text-secondary);
    padding: 2px 6px;
    border-radius: 4px;
  }
  .btn-ghost:hover { background: var(--bg-primary); }
  .text-muted { color: var(--text-muted); }
</style>

<script>
  import { getSettings, updateSetting, syncPackageCache, getManagerStatus } from '../lib/api.js';
  import { toggleTheme, theme } from '../lib/stores/theme.js';
  import { onMount } from 'svelte';
  import { addToast } from '../lib/stores/toast.js';

  let settings = $state([]);
  let status = $state(null);
  let syncing = $state(false);

  onMount(async () => {
    try { status = await getManagerStatus(); } catch (e) { /* ignore */ }
    try { settings = await getSettings(); } catch (e) { /* ignore */ }
  });

  async function handleSync() {
    syncing = true;
    try {
      const result = await syncPackageCache();
      addToast(`同步完成: ${result.total_count} 个软件`, 'success');
    } catch (e) {
      addToast(`同步失败: ${e}`, 'error');
    } finally {
      syncing = false;
    }
  }

  async function handleUpdate(key, value) {
    try {
      await updateSetting(key, value);
      addToast('设置已保存', 'success');
    } catch (e) {
      addToast('保存失败', 'error');
    }
  }
</script>

<div class="settings">
  <h2 class="page-title">⚙️ 设置</h2>

  <section class="section">
    <h3 class="section-title">🖥️ 包管理器状态</h3>
    <div class="setting-card">
      <div class="setting-row">
        <span>Chocolatey</span>
        <span class="status-badge" class:status-ok={status?.chocolatey?.installed} class:status-err={!status?.chocolatey?.installed}>
          {status?.chocolatey?.installed ? `✅ ${status.chocolatey.version || ''}` : '❌ 未安装'}
        </span>
      </div>
      <div class="setting-row">
        <span>winget</span>
        <span class="status-badge" class:status-ok={status?.winget?.available} class:status-err={!status?.winget?.available}>
          {status?.winget?.available ? `✅ ${status.winget.version || ''}` : '❌ 不可用'}
        </span>
      </div>
      <div class="setting-row">
        <span>gsudo</span>
        <span class="status-badge" class:status-ok={status?.gsudo?.available} class:status-err={!status?.gsudo?.available}>
          {status?.gsudo?.available ? `✅ ${status.gsudo.version || ''}` : '❌ 未安装'}
        </span>
      </div>
    </div>
  </section>

  <section class="section">
    <h3 class="section-title">🔄 包索引管理</h3>
    <div class="setting-card">
      <div class="setting-row">
        <span>上次同步: {status?.lastCacheSync ? new Date(status.lastCacheSync).toLocaleString() : '从未同步'}</span>
        <button class="btn btn-sm btn-primary" onclick={handleSync} disabled={syncing}>
          {syncing ? '同步中...' : '手动同步'}
        </button>
      </div>
    </div>
  </section>

  <section class="section">
    <h3 class="section-title">🎨 外观</h3>
    <div class="setting-card">
      <div class="setting-row">
        <span>主题</span>
        <button class="btn btn-sm btn-ghost" onclick={toggleTheme}>
          {$theme === 'light' ? '🌙 切换深色主题' : '☀️ 切换浅色主题'}
        </button>
      </div>
    </div>
  </section>

  <section class="section">
    <h3 class="section-title">ℹ️ 关于</h3>
    <div class="setting-card">
      <div class="setting-row"><span>版本</span><span>0.1.0</span></div>
      <div class="setting-row"><span>技术栈</span><span>Rust + Tauri + Svelte 5</span></div>
      <div class="setting-row"><span>包管理器</span><span>Chocolatey + winget</span></div>
    </div>
  </section>
</div>

<style>
  .settings { max-width: 640px; margin: 0 auto; }
  .page-title { font-size: 24px; margin-bottom: 24px; }
  .section { margin-bottom: 24px; }
  .section-title { font-size: 16px; margin-bottom: 8px; }
  .setting-card { background: var(--bg-card); border: 1px solid var(--border); border-radius: 8px; overflow: hidden; }
  .setting-row { display: flex; align-items: center; justify-content: space-between; padding: 12px 16px; border-bottom: 1px solid var(--border); font-size: 14px; }
  .setting-row:last-child { border-bottom: none; }
  .status-badge { font-size: 13px; }
  .status-ok { color: var(--success); }
  .status-err { color: var(--error); }
</style>

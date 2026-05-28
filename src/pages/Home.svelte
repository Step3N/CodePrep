<script>
  import { getManagerStatus, getInstalledPackages, syncPackageCache, setChocoSource } from '../lib/api.js';
  import { onMount } from 'svelte';
  import { installedPackages } from '../lib/stores/packages.js';
  import { addToast } from '../lib/stores/toast.js';
  import ChocoSettings from '../components/ChocoSettings.svelte';
  import ComponentInfo from '../components/ComponentInfo.svelte';

  let status = $state(null);
  let recentInstalls = $state([]);
  let showChocoSettings = $state(false);
  let showComponentInfo = $state(null);
  let optionalExpanded = $state(false);

  let { navigate, openSetup } = $props();

  const quickPresets = [
    { id: 'python-beginner', icon: '🐍', name: 'Python 入门' },
    { id: 'frontend-dev', icon: '🌐', name: '前端开发' },
    { id: 'deep-learning', icon: '🤖', name: '深度学习' },
    { id: 'lightweight', icon: '🛠️', name: '轻量套装' },
  ];

  onMount(async () => {
    try {
      status = await getManagerStatus();
    } catch (e) { /* ignore */ }
    try {
      const pkgs = await getInstalledPackages();
      installedPackages.set(pkgs);
      recentInstalls = pkgs.slice(-5).reverse();
    } catch (e) { /* ignore */ }
  });

  async function handleSyncCache() {
    try {
      await syncPackageCache();
      addToast('包索引已更新', 'success');
    } catch (e) {
      addToast(`同步失败: ${e}`, 'error');
    }
  }

  async function handleSetMirror(mode, url) {
    try {
      await setChocoSource(mode, url);
      addToast('镜像源已切换', 'success');
      showChocoSettings = false;
      return true;
    } catch (e) {
      addToast(`切换失败: ${e}`, 'error');
      return false;
    }
  }
</script>

<div class="home">
  <div class="home-header">
    <h1 class="page-title">欢迎使用 CodePrep</h1>
    <button class="btn btn-outline" onclick={() => openSetup('reentry')}>环境配置</button>
  </div>

  <div class="choco-card" onclick={() => showChocoSettings = true}>
    <div class="choco-icon">🍫</div>
    <div class="choco-info">
      <div class="choco-name">Chocolatey</div>
      <div class="choco-version">{status?.chocolatey?.installed ? (status.chocolatey.version || '已安装') : '未安装'}</div>
    </div>
    <div class="choco-stats">
      <span class="choco-count">{status?.chocolatey?.installed ? '42 个包' : '—'}</span>
      <span class="choco-settings-btn" onclick={(e) => { e.stopPropagation(); showChocoSettings = true; }}></span>
    </div>
  </div>

  <div class="optional-section">
    <button class="optional-toggle" onclick={() => optionalExpanded = !optionalExpanded}>
      可选组件
      <span class="optional-count">{['gsudo', 'winget'].filter(k => status?.[k]?.available).length}/2</span>
      <span class="optional-arrow" class:expanded={optionalExpanded}>{optionalExpanded ? '▲' : '▼'}</span>
    </button>
    {#if optionalExpanded}
      <div class="optional-list">
        <div class="optional-item">
          <div class="optional-info">
            <span class="optional-icon">🔐</span>
            <span class="optional-name">gsudo</span>
            <span class="optional-badge badge-ok">已内置</span>
          </div>
          <button class="btn btn-ghost btn-sm" onclick={() => showComponentInfo = 'gsudo'}>详情</button>
        </div>
        <div class="optional-item">
          <div class="optional-info">
            <span class="optional-icon">📦</span>
            <span class="optional-name">winget</span>
            <span class="optional-badge" class:badge-ok={status?.winget?.available} class:badge-miss={!status?.winget?.available}>
              {status?.winget?.available ? '可用' : '不可用'}
            </span>
          </div>
        </div>
      </div>
    {/if}
  </div>

  <section class="section">
    <h2 class="section-title">快速开始</h2>
    <div class="preset-grid">
      {#each quickPresets as preset}
        <button class="card preset-card" onclick={() => navigate('preset-detail', { id: preset.id })}>
          <span class="preset-icon">{preset.icon}</span>
          <span class="preset-name">{preset.name}</span>
        </button>
      {/each}
    </div>
  </section>

  {#if recentInstalls.length > 0}
    <section class="section">
      <h2 class="section-title">最近安装</h2>
      <div class="recent-list">
        {#each recentInstalls as pkg}
          <div class="recent-item">
            <span>📦</span>
            <span class="recent-name">{pkg.package_name}</span>
            <span class="badge" class:badge-choco={pkg.source === 'chocolatey'} class:badge-winget={pkg.source === 'winget'}>
              {pkg.source}
            </span>
            <span class="recent-version">{pkg.installed_version}</span>
          </div>
        {/each}
      </div>
    </section>
  {/if}
</div>

{#if showChocoSettings}
  <ChocoSettings
    version={status?.chocolatey?.version || ''}
    onClose={() => showChocoSettings = false}
    onSync={handleSyncCache}
    onSetMirror={handleSetMirror}
  />
{/if}

{#if showComponentInfo}
  <ComponentInfo
    component={showComponentInfo}
    available={status?.[showComponentInfo]?.available}
    onClose={() => showComponentInfo = null}
  />
{/if}

<style>
  .home { max-width: 960px; margin: 0 auto; }
  .home-header { display: flex; align-items: center; justify-content: space-between; margin-bottom: 24px; }
  .page-title { font-size: 28px; margin: 0; }
  .choco-card {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 16px 20px;
    background: var(--bg-card);
    border: 1px solid var(--border);
    border-radius: 10px;
    cursor: pointer;
    transition: border-color 0.15s;
    margin-bottom: 16px;
  }
  .choco-card:hover { border-color: var(--accent); }
  .choco-icon { font-size: 32px; }
  .choco-info { flex: 1; }
  .choco-name { font-size: 15px; font-weight: 600; color: var(--text-primary); }
  .choco-version { font-size: 12px; color: var(--text-muted); }
  .choco-stats { display: flex; align-items: center; gap: 8px; }
  .choco-count { font-size: 13px; color: var(--text-secondary); }
  .choco-settings-btn {
    width: 28px; height: 28px;
    display: flex; align-items: center; justify-content: center;
    font-size: 18px; cursor: pointer; border-radius: 4px;
    background: var(--bg-secondary); color: var(--text-muted);
  }
  .choco-settings-btn::after { content: '⚙'; }
  .choco-settings-btn:hover { color: var(--accent); }
  .optional-section { margin-bottom: 24px; }
  .optional-toggle {
    display: flex; align-items: center; gap: 8px;
    width: 100%; padding: 10px 16px;
    background: var(--bg-secondary); border: 1px solid var(--border);
    border-radius: 8px; cursor: pointer; font-size: 14px; color: var(--text-primary);
  }
  .optional-count { font-size: 12px; color: var(--text-muted); margin-left: auto; }
  .optional-arrow { font-size: 10px; color: var(--text-muted); transition: transform 0.15s; }
  .optional-arrow.expanded { transform: rotate(180deg); }
  .optional-list { display: flex; flex-direction: column; gap: 2px; margin-top: 4px; }
  .optional-item {
    display: flex; align-items: center; justify-content: space-between;
    padding: 10px 16px; background: var(--bg-card);
    border: 1px solid var(--border); border-radius: 6px;
  }
  .optional-info { display: flex; align-items: center; gap: 8px; }
  .optional-icon { font-size: 16px; }
  .optional-name { font-size: 14px; color: var(--text-primary); }
  .optional-badge { font-size: 11px; padding: 2px 8px; border-radius: 4px; }
  .badge-ok { background: var(--success-bg, #e6f7e6); color: var(--success); }
  .badge-miss { background: var(--danger-bg); color: var(--danger); }
  .btn-sm { padding: 4px 10px; font-size: 12px; }
  .section { margin-bottom: 32px; }
  .section-title { font-size: 18px; margin-bottom: 12px; color: var(--text-primary); }
  .preset-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 12px; }
  .preset-card { display: flex; flex-direction: column; align-items: center; gap: 8px; padding: 20px; text-align: center; cursor: pointer; }
  .preset-icon { font-size: 32px; }
  .preset-name { font-size: 13px; font-weight: 500; color: var(--text-primary); }
  .recent-list { display: flex; flex-direction: column; gap: 8px; }
  .recent-item { display: flex; align-items: center; gap: 8px; padding: 8px 12px; background: var(--bg-card); border-radius: 6px; border: 1px solid var(--border); font-size: 13px; }
  .recent-name { flex: 1; font-weight: 500; }
  .recent-version { color: var(--text-muted); font-size: 12px; }
</style>

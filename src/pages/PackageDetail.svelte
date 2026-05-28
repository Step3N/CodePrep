<script>
  import { onMount } from 'svelte';
  import { getPackageDetail, fetchPackageVersions, installPackage, uninstallPackage } from '../lib/api.js';
  import { addToast } from '../lib/stores/toast.js';
  import { isInstalling } from '../lib/stores/installQueue.js';

  let { name: pkgName, source: pkgSource, onInstall, onUninstall, navigate } = $props();

  let detail = $state(null);
  let loading = $state(true);
  let loadingVersions = $state(false);
  let versions = $state([]);
  let selectedVersion = $state('');
  let sourceFilter = $state('all');

  onMount(async () => {
    try {
      detail = await getPackageDetail(pkgName, pkgSource);
      selectedVersion = detail.version || 'latest';

      // 后台异步获取版本列表
      loadVersions();
    } catch (e) {
      addToast(`获取详情失败: ${e}`, 'error');
    } finally {
      loading = false;
    }
  });

  async function loadVersions() {
    loadingVersions = true;
    try {
      const list = await fetchPackageVersions(pkgName, pkgSource);
      versions = list;
      if (list.length > 0) {
        selectedVersion = list[0];
      }
    } catch (e) {
      // 静默失败，版本列表不是必需的
    } finally {
      loadingVersions = false;
    }
  }

  let installing = $state(false);

  async function handleInstall() {
    const ver = selectedVersion === 'latest' ? undefined : selectedVersion;
    installing = true;
    try {
      await onInstall({ name: pkgName, source: pkgSource, version: ver });
      detail.installed = true;
    } finally {
      installing = false;
    }
  }

  async function handleUninstall() {
    await onUninstall({ name: pkgName, source: pkgSource });
  }

  function getDisplayVersion() {
    return detail?.version || 'latest';
  }

  function getInstallCmd() {
    if (!detail) return '';
    if (selectedVersion && selectedVersion !== 'latest' && selectedVersion !== detail.version) {
      if (detail.source === 'chocolatey') {
        return `choco install ${detail.name} --version ${selectedVersion} --yes`;
      }
      return `winget install --id ${detail.name} --version ${selectedVersion} --silent`;
    }
    return detail.install_command || '';
  }
</script>

<div class="detail-page">
  <button class="back-btn" onclick={() => navigate('discover')}>← 返回发现</button>

  {#if loading}
    <div class="loading">加载中...</div>
  {:else if detail}
    <div class="header">
      <div class="header-info">
        <h2 class="pkg-name">{detail.name}</h2>
        <span class="pkg-source-badge" class:choco={detail.source === 'chocolatey'} class:winget={detail.source === 'winget'}>
          {detail.source === 'chocolatey' ? 'Chocolatey' : 'Winget'}
        </span>
      </div>
      <div class="header-actions">
        <button class="btn btn-primary" onclick={handleInstall} disabled={$isInstalling}>
          {installing ? '安装中...' : (selectedVersion && selectedVersion !== 'latest' ? `安装 ${selectedVersion}` : '安装最新版')}
        </button>
        {#if detail.installed}
          <button class="btn btn-danger" onclick={handleUninstall}>卸载</button>
        {/if}
      </div>
    </div>
    {#if installing}
      <div class="progress-bar"><div class="progress-inner"></div></div>
    {/if}

    <div class="meta">
      {#if detail.category}
        <div class="meta-item"><span class="label">分类</span><span>{detail.category}</span></div>
      {/if}
      <div class="meta-item">
        <span class="label">当前版本</span>
        <span>{getDisplayVersion()}</span>
      </div>
      {#if detail.tags && detail.tags.length > 0}
        <div class="meta-item">
          <span class="label">标签</span>
          <div class="tags">
            {#each detail.tags as tag}
              <span class="tag">{tag}</span>
            {/each}
          </div>
        </div>
      {/if}
    </div>

    {#if detail.description}
      <div class="section">
        <h3>简介</h3>
        <p class="desc">{detail.description}</p>
      </div>
    {/if}

    <div class="section">
      <h3>版本选择</h3>
      {#if loadingVersions}
        <p class="hint">正在获取版本列表...</p>
      {:else if versions.length > 0}
        <select class="version-select" bind:value={selectedVersion}>
          {#each versions as ver}
            <option value={ver}>
              {ver}{ver === versions[0] ? ' (最新)' : ''}
            </option>
          {/each}
        </select>
        <button class="btn btn-sm" onclick={loadVersions}>刷新版本列表</button>
      {:else}
        <p class="hint">暂无版本信息</p>
        <button class="btn btn-sm" onclick={loadVersions}>获取版本列表</button>
      {/if}
    </div>

    <div class="section">
      <h3>安装命令</h3>
      <pre class="cmd">{getInstallCmd()}</pre>
    </div>
  {:else}
    <div class="not-found">未找到包信息</div>
  {/if}
</div>

<style>
  .detail-page { max-width: 720px; margin: 0 auto; }
  .back-btn { background: none; border: none; color: var(--accent); cursor: pointer; font-size: 14px; padding: 0; margin-bottom: 16px; }
  .back-btn:hover { text-decoration: underline; }
  .loading, .not-found { text-align: center; padding: 60px 0; color: var(--text-secondary); }
  .header { display: flex; justify-content: space-between; align-items: flex-start; margin-bottom: 24px; }
  .header-info { display: flex; align-items: center; gap: 10px; }
  .pkg-name { font-size: 26px; margin: 0; }
  .header-actions { display: flex; gap: 8px; }
  .pkg-source-badge { font-size: 12px; font-weight: 600; padding: 3px 8px; border-radius: 4px; text-transform: uppercase; background: var(--bg-secondary); color: var(--text-secondary); }
  .pkg-source-badge.choco { background: #80b918; color: #fff; }
  .pkg-source-badge.winget { background: #0078d4; color: #fff; }
  .meta { background: var(--bg-secondary); border-radius: 8px; padding: 16px; margin-bottom: 20px; }
  .meta-item { display: flex; align-items: center; gap: 8px; margin-bottom: 6px; font-size: 14px; }
  .meta-item:last-child { margin-bottom: 0; }
  .label { color: var(--text-secondary); min-width: 64px; }
  .tags { display: flex; flex-wrap: wrap; gap: 4px; }
  .tag { font-size: 12px; background: var(--bg-primary); padding: 2px 8px; border-radius: 4px; color: var(--accent); }
  .section { margin-bottom: 24px; }
  .section h3 { font-size: 16px; margin: 0 0 8px; }
  .desc { color: var(--text-secondary); line-height: 1.6; margin: 0; }
  .hint { color: var(--text-muted); font-size: 13px; }
  .version-select { padding: 6px 12px; font-size: 14px; border-radius: 6px; border: 1px solid var(--border); background: var(--bg-primary); color: var(--text-primary); margin-right: 8px; min-width: 180px; }
  .cmd { background: var(--bg-secondary); padding: 12px 16px; border-radius: 6px; font-family: 'Cascadia Code', 'Fira Code', monospace; font-size: 13px; overflow-x: auto; margin: 0; }
  .progress-bar { height: 4px; background: var(--bg-secondary); border-radius: 2px; overflow: hidden; margin-bottom: 16px; }
  .progress-inner { height: 100%; width: 30%; background: var(--accent); border-radius: 2px; animation: progress-pulse 1.4s ease-in-out infinite; }
  @keyframes progress-pulse { 0% { transform: translateX(-100%); } 100% { transform: translateX(400%); } }
</style>

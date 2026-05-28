<script>
  import { onMount } from 'svelte';
  import { getPresetDetail, getInstalledPackages } from '../lib/api.js';
  import { addToast } from '../lib/stores/toast.js';
  import { isInstalling } from '../lib/stores/installQueue.js';

  let { presetId, onInstall, onUninstall, navigate } = $props();

  let preset = $state(null);
  let loading = $state(true);
  let installedSet = $state(new Set());
  let checked = $state(new Set());
  let installing = $state(false);
  let installProgress = $state({ current: 0, total: 0, name: '' });
  let installResults = $state({ success: 0, failed: 0, errors: [] });

  onMount(async () => {
    try {
      const [p, installed] = await Promise.all([
        getPresetDetail(presetId),
        getInstalledPackages().catch(() => []),
      ]);
      preset = p;
      for (const pkg of installed) {
        installedSet.add(`${pkg.source || 'chocolatey'}::${pkg.name}`);
      }
      for (const pkg of p.packages) {
        checked.add(`${pkg.source}::${pkg.name}`);
      }
      checked = new Set(checked);
    } catch (e) {
      addToast(`获取预设详情失败: ${e}`, 'error');
    } finally {
      loading = false;
    }
  });

  function isInstalledPkg(pkg) {
    return installedSet.has(`${pkg.source}::${pkg.name}`);
  }

  function toggleCheck(pkg) {
    const key = `${pkg.source}::${pkg.name}`;
    const next = new Set(checked);
    if (next.has(key)) next.delete(key); else next.add(key);
    checked = next;
  }

  function selectAll() {
    const next = new Set();
    for (const pkg of preset.packages) {
      next.add(`${pkg.source}::${pkg.name}`);
    }
    checked = next;
  }

  function deselectAll() {
    checked = new Set();
  }

  async function startInstall(all) {
    const target = all
      ? preset.packages.filter(p => !isInstalledPkg(p))
      : preset.packages.filter(p => checked.has(`${p.source}::${p.name}`) && !isInstalledPkg(p));

    if (target.length === 0) {
      addToast('没有需要安装的包', 'info');
      return;
    }

    installing = true;
    installProgress = { current: 0, total: target.length, name: '' };
    installResults = { success: 0, failed: 0, errors: [] };

    for (const pkg of target) {
      installProgress = { current: installProgress.current + 1, total: target.length, name: pkg.name };
      try {
        await onInstall({
          name: pkg.name,
          source: pkg.source,
          version: pkg.version !== 'latest' ? pkg.version : undefined,
        });
        installedSet.add(`${pkg.source}::${pkg.name}`);
        installedSet = new Set(installedSet);
        installResults.success++;
      } catch (e) {
        installResults.failed++;
        installResults.errors.push(`${pkg.name}: ${e}`);
      }
    }

    installing = false;
    const msg = `安装完成: ${installResults.success}成功`;
    const failMsg = installResults.failed > 0 ? `, ${installResults.failed}失败` : '';
    addToast(msg + failMsg, installResults.failed > 0 ? 'warning' : 'success');
  }

  function checkedCount() {
    if (!preset) return 0;
    return preset.packages.filter(p => checked.has(`${p.source}::${p.name}`) && !isInstalledPkg(p)).length;
  }

  function colorHash(name) {
    let h = 0;
    for (let i = 0; i < name.length; i++) {
      h = ((h << 5) - h) + name.charCodeAt(i);
      h = h & h;
    }
    return `hsl(${Math.abs(h) % 360}, 55%, 48%)`;
  }
</script>

<div class="preset-detail">
  <button class="back-btn" onclick={() => navigate('presets')}>← 返回方案列表</button>

  {#if loading}
    <div class="loading">加载中...</div>
  {:else if preset}
    <div class="header">
      <div class="header-info">
        <span class="preset-icon-large">{preset.icon || '📦'}</span>
        <div>
          <h2 class="preset-name">{preset.name}</h2>
          <p class="preset-desc">{preset.description}</p>
          <span class="preset-users">👤 {preset.target_users}</span>
        </div>
      </div>
    </div>

    <div class="stats-row">
      <div class="stat-item">
        <span class="stat-value">{preset.packages.length}</span>
        <span class="stat-label">软件总数</span>
      </div>
      <div class="stat-item">
        <span class="stat-value">{preset.packages.filter(p => isInstalledPkg(p)).length}</span>
        <span class="stat-label">已安装</span>
      </div>
      <div class="stat-item">
        <span class="stat-value">⏱ {preset.estimated_time_minutes}min</span>
        <span class="stat-label">预计时间</span>
      </div>
      <div class="stat-item">
        <span class="stat-value">💾 {preset.estimated_disk_gb}GB</span>
        <span class="stat-label">预计空间</span>
      </div>
    </div>

    <div class="actions-bar">
      <button class="btn btn-primary" onclick={() => startInstall(true)}
        disabled={$isInstalling || installing}>
        {$isInstalling || installing ? '安装中...' : '一键安装全部'}
      </button>
      <button class="btn btn-success" onclick={() => startInstall(false)}
        disabled={$isInstalling || installing || checkedCount() === 0}>
        安装选中{checkedCount() > 0 ? ` (${checkedCount()})` : ''}
      </button>
      <button class="btn btn-sm btn-ghost" onclick={selectAll}>全选</button>
      <button class="btn btn-sm btn-ghost" onclick={deselectAll}>取消全选</button>
    </div>

    {#if installing}
      <div class="progress-section">
        <div class="progress-bar"><div class="progress-inner"></div></div>
        <p class="progress-text">
          正在安装 {installProgress.current}/{installProgress.total}: {installProgress.name}
        </p>
      </div>
    {/if}

    <div class="package-list">
      <h3>软件列表</h3>
      {#each preset.packages as pkg}
        <div class="card pkg-item" class:installed-pkg={isInstalledPkg(pkg)}>
          <label class="checkbox-wrap">
            <input type="checkbox"
              checked={checked.has(`${pkg.source}::${pkg.name}`)}
              onchange={() => toggleCheck(pkg)}
            />
          </label>
          <div class="pkg-avatar" style="background: {colorHash(pkg.name)}">
            {pkg.name[0].toUpperCase()}
          </div>
          <div class="pkg-info">
            <span class="pkg-name">{pkg.name}</span>
            <span class="pkg-version">{pkg.version}</span>
          </div>
          <div class="pkg-badges">
            <span class="badge" class:badge-choco={pkg.source === 'chocolatey'} class:badge-winget={pkg.source === 'winget'}>
              {pkg.source === 'chocolatey' ? 'Choco' : 'Winget'}
            </span>
            {#if isInstalledPkg(pkg)}
              <span class="badge installed-badge">✓ 已安装</span>
            {/if}
          </div>
        </div>
      {/each}
    </div>

    {#if preset.post_install_hints && preset.post_install_hints.length > 0}
      <div class="hints-section">
        <h3>💡 安装后提示</h3>
        <ul class="hints-list">
          {#each preset.post_install_hints as hint}
            <li class="hint-item">{hint}</li>
          {/each}
        </ul>
      </div>
    {/if}
  {:else}
    <div class="not-found">未找到预设方案 "{presetId}"</div>
  {/if}
</div>

<style>
  .preset-detail { max-width: 800px; margin: 0 auto; }
  .back-btn { background: none; border: none; color: var(--accent); padding: 0; margin-bottom: 20px; cursor: pointer; font-size: 14px; }
  .back-btn:hover { text-decoration: underline; }
  .loading, .not-found { text-align: center; padding: 60px 20px; color: var(--text-secondary); }
  .header { margin-bottom: 20px; }
  .header-info { display: flex; align-items: flex-start; gap: 16px; }
  .preset-icon-large { font-size: 48px; line-height: 1; }
  .preset-name { font-size: 22px; margin-bottom: 6px; }
  .preset-desc { font-size: 14px; color: var(--text-secondary); margin-bottom: 6px; }
  .preset-users { font-size: 12px; color: var(--text-muted); }
  .stats-row { display: flex; gap: 12px; margin-bottom: 20px; }
  .stat-item { flex: 1; background: var(--bg-card); border: 1px solid var(--border); border-radius: 8px; padding: 12px; text-align: center; }
  .stat-value { font-size: 16px; font-weight: 600; display: block; }
  .stat-label { font-size: 11px; color: var(--text-muted); }
  .actions-bar { display: flex; gap: 8px; align-items: center; margin-bottom: 20px; flex-wrap: wrap; }
  .progress-section { margin-bottom: 20px; }
  .progress-bar { height: 4px; background: var(--border); border-radius: 2px; overflow: hidden; margin-bottom: 8px; }
  .progress-inner { height: 100%; width: 30%; background: var(--accent); border-radius: 2px; animation: progress-indeterminate 1.5s ease infinite; }
  @keyframes progress-indeterminate { 0% { transform: translateX(-100%); } 100% { transform: translateX(400%); } }
  .progress-text { font-size: 13px; color: var(--text-secondary); }
  .package-list { margin-bottom: 24px; }
  .package-list h3 { font-size: 16px; margin-bottom: 12px; }
  .pkg-item { display: flex; align-items: center; gap: 12px; margin-bottom: 8px; padding: 12px 16px; }
  .pkg-item.installed-pkg { opacity: 0.75; background: var(--bg-secondary); }
  .checkbox-wrap { display: flex; align-items: center; }
  .checkbox-wrap input { width: 16px; height: 16px; cursor: pointer; }
  .pkg-avatar { width: 32px; height: 32px; border-radius: 50%; display: flex; align-items: center; justify-content: center; color: white; font-weight: 600; font-size: 14px; flex-shrink: 0; }
  .pkg-info { flex: 1; display: flex; flex-direction: column; }
  .pkg-name { font-weight: 500; font-size: 14px; }
  .pkg-version { font-size: 12px; color: var(--text-muted); }
  .pkg-badges { display: flex; gap: 4px; flex-wrap: wrap; }
  .installed-badge { background: #E8F5E9; color: #2E7D32; }
  [data-theme="dark"] .installed-badge { background: #1B3D1B; color: #81C784; }
  .hints-section { margin-top: 16px; }
  .hints-section h3 { font-size: 16px; margin-bottom: 12px; }
  .hints-list { list-style: none; padding: 0; }
  .hint-item { background: var(--bg-card); border: 1px solid var(--border); border-radius: 8px; padding: 12px 16px; margin-bottom: 8px; font-size: 13px; color: var(--text-primary); border-left: 3px solid var(--accent); }
</style>

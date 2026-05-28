<script>
  let { pkg, onInstall, onUninstall, onDetail } = $props();

  function colorHash(name) {
    let h = 0;
    for (let i = 0; i < name.length; i++) {
      h = ((h << 5) - h) + name.charCodeAt(i);
      h = h & h;
    }
    const hue = Math.abs(h) % 360;
    return `hsl(${hue}, 55%, 48%)`;
  }

  function handleAction(e) {
    e.stopPropagation();
    if (pkg.installed) {
      onUninstall?.(pkg);
    } else {
      onInstall?.(pkg);
    }
  }
</script>

<div class="card package-card" role="button" tabindex="0" onclick={() => onDetail?.(pkg)} onkeydown={(e) => e.key === 'Enter' && onDetail?.(pkg)}>
  <div class="card-header">
    <div class="pkg-avatar" style="background: {colorHash(pkg.name)}">
      {pkg.name[0].toUpperCase()}
    </div>
    <div class="pkg-info">
      <span class="pkg-name">{pkg.name}</span>
      <span class="pkg-version">{pkg.version}</span>
    </div>
    <span class="badge" class:badge-choco={pkg.source === 'chocolatey'} class:badge-winget={pkg.source === 'winget'}>
      {pkg.source === 'chocolatey' ? 'Choco' : 'Winget'}
    </span>
  </div>
  <p class="pkg-desc">{pkg.description || '暂无描述'}</p>
  <div class="card-footer">
    {#if pkg.installed}
      <span class="installed-badge">✓ {pkg.installed_version || '已安装'}</span>
    {/if}
    {#if pkg.tags}
      <div class="tags">
        {#each pkg.tags.split(',').filter(t => t.trim()) as tag}
          <span class="tag">{tag.trim()}</span>
        {/each}
      </div>
    {/if}
  </div>
  {#if onInstall || onUninstall}
    <div class="card-actions">
      <button class="btn btn-sm" class:btn-primary={!pkg.installed} class:btn-danger={pkg.installed} onclick={handleAction}>
        {pkg.installed ? '卸载' : '安装'}
      </button>
    </div>
  {/if}
</div>

<style>
  .package-card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    text-align: left;
    cursor: pointer;
    width: 100%;
  }
  .card-header {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .pkg-avatar {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 32px;
    height: 32px;
    border-radius: 6px;
    color: #fff;
    font-size: 14px;
    font-weight: 600;
    user-select: none;
    flex-shrink: 0;
  }
  .pkg-info { flex: 1; min-width: 0; }
  .pkg-name { display: block; font-weight: 600; font-size: 14px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .pkg-version { display: block; font-size: 11px; color: var(--text-muted); }
  .pkg-desc { font-size: 12px; color: var(--text-secondary); line-height: 1.4; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .card-footer { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
  .installed-badge { font-size: 11px; color: var(--success); }
  .tags { display: flex; flex-wrap: wrap; gap: 2px; }
  .card-actions { display: flex; justify-content: flex-end; }
</style>

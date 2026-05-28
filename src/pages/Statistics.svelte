<script>
  import { getDiskStats, getInstalledPackages } from '../lib/api.js';
  import { onMount } from 'svelte';
  import { addToast } from '../lib/stores/toast.js';

  let stats = $state(null);
  let loading = $state(true);

  onMount(async () => {
    try {
      const [s, pkgs] = await Promise.all([getDiskStats(), getInstalledPackages()]);
      stats = { ...s, totalInstalled: pkgs.length };
    } catch (e) {
      addToast('加载统计失败', 'error');
    } finally {
      loading = false;
    }
  });
</script>

<div class="statistics">
  <h2 class="page-title">📊 安装统计与磁盘分析</h2>

  {#if loading}
    <div class="empty-state"><div class="spinner"></div><p>加载中...</p></div>
  {:else if !stats}
    <div class="empty-state"><div class="icon">📊</div><h3>加载失败</h3></div>
  {:else}
    <div class="stats-row">
      <div class="stat-card">
        <div class="stat-value">{stats.totalInstalled || stats.total_installed}</div>
        <div class="stat-label">已安装软件</div>
      </div>
      <div class="stat-card">
        <div class="stat-value">{((stats.total_disk_usage || 0) / 1073741824).toFixed(1)} GB</div>
        <div class="stat-label">总占用空间</div>
      </div>
      <div class="stat-card">
        <div class="stat-value">{stats.recent_installs || 0}</div>
        <div class="stat-label">最近 7 天安装</div>
      </div>
    </div>

    {#if stats.disk_partitions?.length}
      <section class="section">
        <h3 class="section-title">💾 磁盘分区</h3>
        <div class="disk-grid">
          {#each stats.disk_partitions as part}
            <div class="disk-card">
              <div class="disk-letter">{part.drive_letter}</div>
              <div class="disk-stats">
                <div class="disk-bar">
                  <div class="disk-fill" style="width: {part.total_bytes > 0 ? (part.used_bytes / part.total_bytes * 100) : 0}%"></div>
                </div>
                <div class="disk-labels">
                  <span>已用 {(part.used_bytes / 1073741824).toFixed(1)} GB</span>
                  <span>共 {(part.total_bytes / 1073741824).toFixed(1)} GB</span>
                </div>
              </div>
            </div>
          {/each}
        </div>
      </section>
    {/if}
  {/if}
</div>

<style>
  .statistics { max-width: 960px; margin: 0 auto; }
  .page-title { font-size: 24px; margin-bottom: 24px; }
  .stats-row { display: grid; grid-template-columns: repeat(3, 1fr); gap: 16px; margin-bottom: 32px; }
  .stat-card { background: var(--bg-card); border: 1px solid var(--border); border-radius: 8px; padding: 20px; text-align: center; }
  .stat-value { font-size: 28px; font-weight: 700; margin-bottom: 4px; color: var(--accent); }
  .stat-label { font-size: 13px; color: var(--text-secondary); }
  .section { margin-bottom: 24px; }
  .section-title { font-size: 16px; margin-bottom: 12px; }
  .disk-grid { display: flex; flex-direction: column; gap: 8px; }
  .disk-card { display: flex; align-items: center; gap: 12px; padding: 12px; background: var(--bg-card); border: 1px solid var(--border); border-radius: 6px; }
  .disk-letter { font-size: 18px; font-weight: 700; width: 32px; text-align: center; }
  .disk-stats { flex: 1; }
  .disk-bar { height: 8px; background: var(--bg-secondary); border-radius: 4px; overflow: hidden; margin-bottom: 4px; }
  .disk-fill { height: 100%; background: var(--accent); border-radius: 4px; transition: width 0.5s; }
  .disk-labels { display: flex; justify-content: space-between; font-size: 11px; color: var(--text-muted); }
</style>

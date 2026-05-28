<script>
  import { getPresets } from '../lib/api.js';
  import { presets } from '../lib/stores/packages.js';
  import { onMount } from 'svelte';

  onMount(async () => {
    try {
      const p = await getPresets();
      presets.set(p);
    } catch (e) { /* ignore */ }
  });

  let { navigate, onInstall } = $props();
</script>

<div class="presets">
  <h2 class="page-title">📦 一键安装</h2>
  <p class="page-subtitle">选择预设方案，一键部署完整开发环境</p>

  <div class="preset-grid">
    {#each $presets as preset (preset.id)}
      <div class="card preset-card">
        <div class="preset-header">
          <span class="preset-icon">{preset.icon || '📦'}</span>
          <div class="preset-info">
            <h3 class="preset-name">{preset.name}</h3>
            <span class="preset-users">{preset.target_users}</span>
          </div>
        </div>
        <p class="preset-desc">{preset.description}</p>
        <div class="preset-meta">
          <span>⏱ {preset.estimated_time_minutes} 分钟</span>
          <span>💾 {preset.estimated_disk_gb} GB</span>
          <span>📦 {preset.packages.length} 个软件</span>
        </div>
        <div class="preset-actions">
          <button class="btn btn-primary" onclick={() => navigate('preset-detail', { id: preset.id })}>
            查看详情
          </button>
        </div>
      </div>
    {:else}
      <div class="empty-state">
        <div class="icon">📦</div>
        <h3>暂无预设方案</h3>
        <p>请在 presets/ 目录中添加 JSON 方案文件</p>
      </div>
    {/each}
  </div>
</div>

<style>
  .presets { max-width: 960px; margin: 0 auto; }
  .page-title { font-size: 24px; margin-bottom: 8px; }
  .page-subtitle { color: var(--text-secondary); margin-bottom: 24px; }
  .preset-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(360px, 1fr)); gap: 16px; }
  .preset-card { padding: 20px; }
  .preset-header { display: flex; align-items: center; gap: 12px; margin-bottom: 12px; }
  .preset-icon { font-size: 36px; }
  .preset-info { flex: 1; }
  .preset-name { font-size: 16px; margin-bottom: 2px; }
  .preset-users { font-size: 12px; color: var(--text-secondary); }
  .preset-desc { font-size: 13px; color: var(--text-secondary); margin-bottom: 12px; }
  .preset-meta { display: flex; gap: 16px; font-size: 12px; color: var(--text-muted); margin-bottom: 16px; }
  .preset-actions { display: flex; gap: 8px; }
</style>

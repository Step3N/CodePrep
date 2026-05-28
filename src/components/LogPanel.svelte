<script>
  import { installLog, clearLog } from '../lib/stores/installQueue.js';

  let { onClose } = $props();

  let logContainer;
  let autoScroll = true;

  function handleScroll() {
    if (!logContainer) return;
    const { scrollTop, scrollHeight, clientHeight } = logContainer;
    autoScroll = scrollHeight - scrollTop - clientHeight < 50;
  }

  $effect(() => {
    if ($installLog.length && autoScroll && logContainer) {
      logContainer.scrollTop = logContainer.scrollHeight;
    }
  });
</script>

<div class="log-panel">
  <div class="log-header">
    <span class="log-title">📋 安装日志</span>
    <div class="log-actions">
      <button class="btn-ghost btn-sm" onclick={clearLog}>清空</button>
      <button class="btn-ghost btn-sm" onclick={() => onClose?.()}>✕</button>
    </div>
  </div>
  <div class="log-body" bind:this={logContainer} onscroll={handleScroll}>
    {#if $installLog.length === 0}
      <div class="log-empty">暂无日志</div>
    {:else}
      {#each $installLog as log}
        <div class="log-line">
          <span class="log-time">[{log.timestamp}]</span>
          <span class="log-text">{log.line}</span>
        </div>
      {/each}
    {/if}
  </div>
</div>

<style>
  .log-panel {
    border-top: 1px solid var(--border);
    background: var(--bg-secondary);
    height: 160px;
    display: flex;
    flex-direction: column;
  }
  .log-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 6px 12px;
    font-size: 12px;
    border-bottom: 1px solid var(--border);
  }
  .log-title { font-weight: 600; }
  .log-actions { display: flex; gap: 4px; }
  .log-body {
    flex: 1;
    overflow-y: auto;
    padding: 8px 12px;
    font-family: var(--font-mono);
    font-size: 12px;
    line-height: 1.6;
  }
  .log-empty { color: var(--text-muted); font-style: italic; }
  .log-line { display: flex; gap: 8px; }
  .log-time { color: var(--text-muted); flex-shrink: 0; }
  .log-text { color: var(--text-secondary); word-break: break-all; }
</style>

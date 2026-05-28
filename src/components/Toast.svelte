<script>
  import { toasts, removeToast } from '../lib/stores/toast.js';
</script>

{#if $toasts.length > 0}
  <div class="toast-container">
    {#each $toasts as toast (toast.id)}
      <div class="toast" class:toast-info={toast.type === 'info'} class:toast-success={toast.type === 'success'} class:toast-error={toast.type === 'error'} class:toast-warning={toast.type === 'warning'}>
        <span class="toast-icon">
          {#if toast.type === 'success'}✓
          {:else if toast.type === 'error'}✕
          {:else if toast.type === 'warning'}⚠
          {:else}ℹ
          {/if}
        </span>
        <span class="toast-message">{toast.message}</span>
        <button class="toast-close" onclick={() => removeToast(toast.id)}>×</button>
      </div>
    {/each}
  </div>
{/if}

<style>
  .toast-container {
    position: fixed;
    top: 12px;
    right: 12px;
    z-index: 9999;
    display: flex;
    flex-direction: column;
    gap: 8px;
    max-width: 360px;
  }
  .toast {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 14px;
    border-radius: 6px;
    background: var(--bg-card);
    border: 1px solid var(--border);
    box-shadow: 0 4px 12px var(--shadow);
    animation: slideIn 0.3s ease;
    font-size: 13px;
  }
  @keyframes slideIn {
    from { transform: translateX(100%); opacity: 0; }
    to { transform: translateX(0); opacity: 1; }
  }
  .toast-icon { font-size: 16px; font-weight: bold; }
  .toast-message { flex: 1; }
  .toast-close {
    background: none;
    border: none;
    font-size: 16px;
    cursor: pointer;
    color: var(--text-muted);
    padding: 0 2px;
  }
  .toast-success { border-left: 3px solid var(--success); }
  .toast-info { border-left: 3px solid var(--accent); }
  .toast-error { border-left: 3px solid var(--error); }
  .toast-warning { border-left: 3px solid var(--warning); }
  .toast-success .toast-icon { color: var(--success); }
  .toast-info .toast-icon { color: var(--accent); }
  .toast-error .toast-icon { color: var(--error); }
  .toast-warning .toast-icon { color: var(--warning); }
</style>

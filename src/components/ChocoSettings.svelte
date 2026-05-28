<script>
  import { onMount } from 'svelte';
  import { getChocoSource } from '../lib/api.js';

  let { version, onClose, onSync, onSetMirror } = $props();

  let currentMode = $state('official');
  let currentCustomUrl = $state('');
  let prevMode = $state('official');
  let showCustomInput = $state(false);
  let switching = $state(false);

  onMount(async () => {
    try {
      const src = await getChocoSource();
      currentMode = src.mode;
      if (src.mode === 'custom') {
        currentCustomUrl = src.url;
      }
      prevMode = currentMode;
    } catch (_) {}
  });

  async function selectMode(mode) {
    if (switching) return;
    if (mode === 'custom') {
      prevMode = currentMode;
      showCustomInput = true;
      return;
    }
    showCustomInput = false;
    const prev = currentMode;
    currentMode = mode;
    const url = 'https://community.chocolatey.org/api/v2/';
    switching = true;
    const ok = await onSetMirror(mode, url);
    switching = false;
    if (!ok) {
      currentMode = prev;
    }
  }

  async function applyCustom() {
    if (!currentCustomUrl.trim()) return;
    const prev = currentMode;
    currentMode = 'custom';
    switching = true;
    const ok = await onSetMirror('custom', currentCustomUrl.trim());
    switching = false;
    if (ok) {
      showCustomInput = false;
    } else {
      currentMode = prev;
    }
  }

  function cancelCustom() {
    showCustomInput = false;
    currentMode = prevMode;
    currentCustomUrl = '';
  }
</script>

<div class="overlay" onclick={onClose}>
  <div class="dialog" onclick={(e) => e.stopPropagation()}>
    <div class="dialog-header">
      <h3>Chocolatey 设置</h3>
      <button class="close-btn" onclick={onClose}>&times;</button>
    </div>

    <div class="dialog-body">
      <div class="info-row">
        <span class="info-label">版本</span>
        <span class="info-value">{version || '未知'}</span>
      </div>

      <div class="section-label">镜像源</div>
      <label class="mirror-option" class:active={currentMode === 'official'}>
        <input type="radio" name="mirror" value="official" checked={currentMode === 'official'} onchange={() => selectMode('official')} />
        <div class="mirror-info">
          <span class="mirror-name">官方源 (Official)</span>
          <span class="mirror-url">community.chocolatey.org</span>
        </div>
      </label>
      <label class="mirror-option" class:active={currentMode === 'custom'}>
        <input type="radio" name="mirror" value="custom" checked={currentMode === 'custom'} onchange={() => selectMode('custom')} />
        <div class="mirror-info">
          <span class="mirror-name">自定义 URL</span>
        </div>
      </label>
      {#if showCustomInput}
        <div class="custom-group">
          <input class="custom-input" type="text" placeholder="https://..." bind:value={currentCustomUrl} disabled={switching} />
          <div class="custom-actions">
            <button class="btn btn-ghost btn-sm" onclick={cancelCustom} disabled={switching}>取消</button>
            <button class="btn btn-primary btn-sm" onclick={applyCustom} disabled={switching || !currentCustomUrl.trim()}>
              {switching ? '切换中...' : '应用'}
            </button>
          </div>
        </div>
      {/if}
    </div>

    <div class="dialog-footer">
      <button class="btn btn-ghost" onclick={onSync}>刷新缓存</button>
      <div class="footer-right">
        <button class="btn btn-ghost" onclick={onClose}>关闭</button>
      </div>
    </div>
  </div>
</div>

<style>
  .overlay {
    position: fixed; inset: 0; z-index: 100;
    background: rgba(0,0,0,0.4);
    display: flex; align-items: center; justify-content: center;
  }
  .dialog {
    background: var(--bg-primary);
    border-radius: 12px; padding: 0;
    width: 420px; max-width: 90vw;
    box-shadow: 0 8px 32px rgba(0,0,0,0.2);
  }
  .dialog-header {
    display: flex; align-items: center; justify-content: space-between;
    padding: 16px 20px; border-bottom: 1px solid var(--border);
  }
  .dialog-header h3 { margin: 0; font-size: 16px; }
  .close-btn { background: none; border: none; font-size: 22px; cursor: pointer; color: var(--text-muted); }
  .close-btn:hover { color: var(--text-primary); }
  .dialog-body { padding: 16px 20px; }
  .info-row { display: flex; justify-content: space-between; padding: 8px 0; font-size: 14px; border-bottom: 1px solid var(--border); margin-bottom: 12px; }
  .info-label { color: var(--text-secondary); }
  .info-value { color: var(--text-primary); font-weight: 500; }
  .section-label { font-size: 13px; font-weight: 600; color: var(--text-secondary); margin-bottom: 8px; }
  .mirror-option {
    display: flex; align-items: flex-start; gap: 10px;
    padding: 10px 12px; border-radius: 6px;
    cursor: pointer; transition: background 0.1s;
  }
  .mirror-option:hover { background: var(--bg-secondary); }
  .mirror-option.active { background: var(--bg-secondary); }
  .mirror-option input[type="radio"] { margin-top: 3px; }
  .mirror-name { display: block; font-size: 14px; color: var(--text-primary); }
  .mirror-url { display: block; font-size: 11px; color: var(--text-muted); margin-top: 2px; }
  .custom-group { margin-top: 8px; }
  .custom-input {
    width: 100%; padding: 8px 12px;
    border: 1px solid var(--border); border-radius: 6px;
    background: var(--bg-secondary); color: var(--text-primary);
    font-size: 13px; box-sizing: border-box;
  }
  .custom-actions { display: flex; gap: 8px; justify-content: flex-end; margin-top: 8px; }
  .dialog-footer {
    display: flex; align-items: center; justify-content: space-between;
    padding: 12px 20px; border-top: 1px solid var(--border);
  }
  .footer-right { display: flex; gap: 8px; }
  .btn-sm { padding: 6px 12px; font-size: 12px; }
</style>

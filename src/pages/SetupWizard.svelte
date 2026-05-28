<script>
  import { onMount } from 'svelte';
  import { checkChocolatey, installChocolatey, setChocoSource, getChocoSource, updateSetting, onInstallLog } from '../lib/api.js';
  import { addLog } from '../lib/stores/installQueue.js';

  let { onComplete, mode = 'first-run' } = $props();

  const steps = [
    { id: 'choco', label: '检测/安装 Chocolatey', critical: true },
    { id: 'mirror', label: '配置镜像源', critical: false },
  ];

  let stepStates = $state({});
  let stepErrors = $state({});
  let installing = $state(false);
  let chocoInstalled = $state(false);
  let initChecked = $state(false);
  let version = $state('');

  // mirror state (same pattern as ChocoSettings)
  let currentMirrorMode = $state('official');
  let currentMirrorUrl = $state('');
  let prevMirrorMode = $state('official');
  let showCustomMirrorInput = $state(false);
  let mirrorSwitching = $state(false);

  for (const s of steps) {
    stepStates[s.id] = 'pending';
  }

  onMount(async () => {
    try {
      const src = await getChocoSource();
      currentMirrorMode = src.mode;
      if (src.mode === 'custom') currentMirrorUrl = src.url;
      prevMirrorMode = currentMirrorMode;
    } catch (_) {}
  });

  async function initCheck() {
    const status = await checkChocolatey();
    chocoInstalled = status.installed;
    version = status.version || '';
    initChecked = true;
    if (status.installed) {
      stepStates = { ...stepStates, choco: 'success' };
    }
  }

  async function runStep(stepId, fn) {
    stepStates = { ...stepStates, [stepId]: 'running' };
    stepErrors = { ...stepErrors, [stepId]: undefined };
    try {
      await fn();
      stepStates = { ...stepStates, [stepId]: 'success' };
      return true;
    } catch (e) {
      const msg = typeof e === 'string' ? e : (e.message || String(e));
      stepErrors = { ...stepErrors, [stepId]: msg };
      stepStates = { ...stepStates, [stepId]: 'error' };
      return false;
    }
  }

  function stepIcon(id) {
    const s = stepStates[id];
    if (s === 'error') return '!';
    if (s === 'success') return '✓';
    if (s === 'running') return '●';
    return '○';
  }

  function allDone() {
    return steps.every(s => stepStates[s.id] === 'success' || stepStates[s.id] === 'skipped');
  }

  async function handleStartUsing() {
    await updateSetting('setup_done', 'true');
    if (onComplete) onComplete();
  }

  // ─── mirror selection (immediate switch, same as ChocoSettings) ───

  async function selectMirrorMode(mode) {
    if (mirrorSwitching) return;
    if (mode === 'custom') {
      prevMirrorMode = currentMirrorMode;
      showCustomMirrorInput = true;
      return;
    }
    showCustomMirrorInput = false;
    const prev = currentMirrorMode;
    currentMirrorMode = mode;
    const url = 'https://community.chocolatey.org/api/v2/';
    mirrorSwitching = true;
    try {
      await setChocoSource(mode, url);
    } catch (e) {
      currentMirrorMode = prev;
    }
    mirrorSwitching = false;
  }

  async function applyCustomMirror() {
    if (!currentMirrorUrl.trim()) return;
    const prev = currentMirrorMode;
    currentMirrorMode = 'custom';
    mirrorSwitching = true;
    try {
      await setChocoSource('custom', currentMirrorUrl.trim());
      showCustomMirrorInput = false;
    } catch (_) {
      currentMirrorMode = prev;
    }
    mirrorSwitching = false;
  }

  function cancelCustomMirror() {
    showCustomMirrorInput = false;
    currentMirrorMode = prevMirrorMode;
    currentMirrorUrl = '';
  }

  // ─── first-run auto flow ───

  async function autoRun() {
    installing = true;
    const unlisten = await onInstallLog((e) => addLog(e.payload.line));

    await initCheck();

    if (!chocoInstalled) {
      const ok = await runStep('choco', async () => {
        await installChocolatey();
        const s = await checkChocolatey();
        chocoInstalled = s.installed;
        version = s.version || '';
        if (!chocoInstalled) throw new Error('Chocolatey 安装后验证失败，请以管理员身份运行');
      });
      if (!ok) { installing = false; unlisten.then(fn => fn()); return; }
    }

    try {
      const fc = await checkChocolatey();
      if (!fc.installed) {
        chocoInstalled = false;
        stepStates = { ...stepStates, choco: 'error' };
        stepErrors = { ...stepErrors, choco: 'Chocolatey 最终验证未通过' };
      } else {
        version = fc.version || version;
      }
    } catch (_) { chocoInstalled = false; }

    unlisten.then(fn => fn());
    installing = false;
  }

  // ─── re-entry action ───

  async function stepAction(stepId) {
    if (stepId === 'choco') {
      installing = true;
      const unlisten = await onInstallLog((e) => addLog(e.payload.line));
      await initCheck();
      if (!chocoInstalled) {
        await runStep('choco', async () => {
          await installChocolatey();
          const s = await checkChocolatey();
          chocoInstalled = s.installed;
          version = s.version || '';
          if (!chocoInstalled) throw new Error('Chocolatey 安装后验证失败');
        });
      }
      unlisten.then(fn => fn());
      installing = false;
    }
  }

  function hasCriticalError() {
    return stepStates['choco'] === 'error';
  }

  $effect(() => {
    if (mode === 'first-run' && !installing && !initChecked) {
      autoRun();
    }
    if (mode === 'reentry' && !initChecked) {
      initCheck();
    }
  });
</script>

<div class="wizard">
  <div class="wizard-content">
    <div class="wizard-header">
      <h1>{mode === 'first-run' ? '欢迎使用 CodePrep' : '环境配置'}</h1>
      <p>{mode === 'first-run' ? '让我们先完成环境配置' : '检查并配置系统环境'}</p>
    </div>

    {#if mode === 'first-run'}
      <div class="step-indicator">
        {#each steps as s, i}
          <div class="step-dot" class:success={stepStates[s.id] === 'success'} class:active={stepStates[s.id] === 'running'} class:error={stepStates[s.id] === 'error'} class:skipped={stepStates[s.id] === 'skipped'}>
            {stepIcon(s.id)}
          </div>
          {#if i < steps.length - 1}
            <div class="step-line" class:success={stepStates[s.id] === 'success'}></div>
          {/if}
        {/each}
      </div>
      <div class="step-labels">
        {#each steps as s}
          <span class="step-label" class:active={stepStates[s.id] === 'running'} class:success={stepStates[s.id] === 'success'} class:error={stepStates[s.id] === 'error'} class:skipped={stepStates[s.id] === 'skipped'}>
            {s.label}
          </span>
        {/each}
      </div>

      <div class="current-step">
        {#if !initChecked}
          <p class="step-desc">正在检测系统环境...</p>

        {:else if stepStates['choco'] === 'error'}
          <p class="step-desc error-text">{stepErrors['choco']}</p>
          <div class="action-row">
            <button class="btn btn-primary" onclick={() => stepAction('choco')} disabled={installing}>
              {installing ? '重试中...' : '重试安装 Chocolatey'}
            </button>
          </div>

        {:else if !chocoInstalled && stepStates['choco'] !== 'success'}
          <div class="step-desc">未检测到 Chocolatey，点击下方按钮安装</div>
          <div class="action-row">
            <button class="btn btn-primary" onclick={() => stepAction('choco')} disabled={installing}>
              {installing ? '安装中...' : '安装 Chocolatey'}
            </button>
          </div>

        {:else if chocoInstalled}
          <div class="mirror-section">
            <div class="section-label">镜像源</div>
            <label class="mirror-option" class:active={currentMirrorMode === 'official'}>
              <input type="radio" name="mirror-wiz" value="official" checked={currentMirrorMode === 'official'} onchange={() => selectMirrorMode('official')} />
              <div class="mirror-info">
                <span class="mirror-name">官方源 (Official)</span>
                <span class="mirror-url">community.chocolatey.org</span>
              </div>
            </label>
            <label class="mirror-option" class:active={currentMirrorMode === 'custom'}>
              <input type="radio" name="mirror-wiz" value="custom" checked={currentMirrorMode === 'custom'} onchange={() => selectMirrorMode('custom')} />
              <div class="mirror-info">
                <span class="mirror-name">自定义 URL</span>
              </div>
            </label>
            {#if showCustomMirrorInput}
              <div class="custom-group">
                <input class="custom-input" type="text" placeholder="https://..." bind:value={currentMirrorUrl} disabled={mirrorSwitching} />
                <div class="custom-actions">
                  <button class="btn btn-ghost btn-sm" onclick={cancelCustomMirror} disabled={mirrorSwitching}>取消</button>
                  <button class="btn btn-primary btn-sm" onclick={applyCustomMirror} disabled={mirrorSwitching || !currentMirrorUrl.trim()}>
                    {mirrorSwitching ? '切换中...' : '应用'}
                  </button>
                </div>
              </div>
            {/if}
            <div style="margin-top: 20px;">
              <button class="btn btn-primary start-btn" onclick={handleStartUsing}>开始使用</button>
            </div>
          </div>
        {:else if installing}
          <div class="loading-indicator">
            <div class="spinner"></div>
            <span>处理中...</span>
          </div>
        {/if}
      </div>
    {/if}

    {#if mode === 'reentry'}
      <div class="reentry-list">
        {#each steps as s}
          <div class="reentry-item" class:error={stepStates[s.id] === 'error'} class:success={stepStates[s.id] === 'success'} class:skipped={stepStates[s.id] === 'skipped'}>
            <div class="reentry-info">
              <span class="reentry-icon">{stepIcon(s.id)}</span>
              <span class="reentry-label">{s.label}</span>
              {#if s.id === 'choco' && version}
                <span class="reentry-meta">{version}</span>
              {/if}
              {#if stepErrors[s.id]}
                <span class="reentry-error">{stepErrors[s.id]}</span>
              {/if}
            </div>
          </div>
        {/each}

        <div class="reentry-mirror-picker">
          <div class="section-label">镜像源</div>
          <label class="mirror-option" class:active={currentMirrorMode === 'official'}>
            <input type="radio" name="mirror-re" value="official" checked={currentMirrorMode === 'official'} onchange={() => selectMirrorMode('official')} />
            <div class="mirror-info">
              <span class="mirror-name">官方源 (Official)</span>
              <span class="mirror-url">community.chocolatey.org</span>
            </div>
          </label>
          <label class="mirror-option" class:active={currentMirrorMode === 'custom'}>
            <input type="radio" name="mirror-re" value="custom" checked={currentMirrorMode === 'custom'} onchange={() => selectMirrorMode('custom')} />
            <div class="mirror-info">
              <span class="mirror-name">自定义 URL</span>
            </div>
          </label>
          {#if showCustomMirrorInput}
            <div class="custom-group">
              <input class="custom-input" type="text" placeholder="https://..." bind:value={currentMirrorUrl} disabled={mirrorSwitching} />
              <div class="custom-actions">
                <button class="btn btn-ghost btn-sm" onclick={cancelCustomMirror} disabled={mirrorSwitching}>取消</button>
                <button class="btn btn-primary btn-sm" onclick={applyCustomMirror} disabled={mirrorSwitching || !currentMirrorUrl.trim()}>
                  {mirrorSwitching ? '切换中...' : '应用'}
                </button>
              </div>
            </div>
          {/if}
        </div>
      </div>

      <div class="reentry-footer">
        <button class="btn btn-primary" onclick={handleStartUsing}>完成</button>
      </div>
    {/if}
  </div>
</div>

<style>
  .wizard {
    display: flex;
    align-items: center;
    justify-content: center;
    min-height: 100%;
    padding: 40px;
    background: var(--bg-primary);
  }
  .wizard-content {
    max-width: 500px;
    width: 100%;
  }
  .wizard-header { text-align: center; margin-bottom: 32px; }
  .wizard-header h1 { font-size: 28px; margin-bottom: 8px; color: var(--text-primary); }
  .wizard-header p { color: var(--text-secondary); }
  .step-indicator { display: flex; align-items: center; justify-content: center; margin-bottom: 8px; }
  .step-dot { width: 28px; height: 28px; border-radius: 50%; display: flex; align-items: center; justify-content: center; font-size: 12px; border: 2px solid var(--border); color: var(--text-muted); flex-shrink: 0; }
  .step-dot.active { border-color: var(--accent); color: var(--accent); animation: pulse 1s ease infinite; }
  .step-dot.success { background: var(--success); border-color: var(--success); color: white; }
  .step-dot.error { border-color: var(--danger); color: var(--danger); background: var(--danger-bg); }
  .step-dot.skipped { border-color: var(--warning); color: var(--warning); }
  .step-line { height: 2px; flex: 1; max-width: 60px; background: var(--border); }
  .step-line.success { background: var(--success); }
  .step-labels { display: flex; justify-content: space-between; margin-bottom: 32px; padding: 0 10px; }
  .step-label { font-size: 11px; color: var(--text-muted); text-align: center; }
  .step-label.active { color: var(--accent); font-weight: 600; }
  .step-label.success { color: var(--success); }
  .step-label.error { color: var(--danger); font-weight: 600; }
  .step-label.skipped { color: var(--warning); }
  .current-step { text-align: center; }
  .step-desc { color: var(--text-secondary); font-size: 14px; margin: 16px 0; }
  .error-text { color: var(--danger); }
  .action-row { display: flex; gap: 12px; justify-content: center; margin-top: 16px; }
  .start-btn { padding: 12px 32px; font-size: 16px; }
  .loading-indicator { display: flex; align-items: center; justify-content: center; gap: 8px; color: var(--text-secondary); padding: 40px 0; }
  .spinner { width: 20px; height: 20px; border: 2px solid var(--border); border-top-color: var(--accent); border-radius: 50%; animation: spin 0.8s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
  @keyframes pulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.5; } }
  .complete-section { padding: 20px 0; }
  .complete-icon { font-size: 64px; margin-bottom: 16px; }
  .complete-section h3 { font-size: 24px; margin-bottom: 12px; color: var(--text-primary); }
  .note-text { color: var(--text-secondary); font-size: 13px; margin: 4px 0; }

  .mirror-section, .reentry-mirror-picker {
    text-align: left;
    padding: 16px;
    background: var(--bg-secondary);
    border-radius: 8px;
    margin-top: 8px;
  }
  .section-label { font-size: 13px; font-weight: 600; color: var(--text-secondary); margin-bottom: 8px; }
  .mirror-option {
    display: flex; align-items: flex-start; gap: 10px;
    padding: 10px 12px; border-radius: 6px;
    cursor: pointer; transition: background 0.1s;
  }
  .mirror-option:hover { background: var(--bg-hover); }
  .mirror-option.active { background: var(--bg-hover); }
  .mirror-option input[type="radio"] { margin-top: 3px; }
  .mirror-name { display: block; font-size: 14px; color: var(--text-primary); }
  .mirror-url { display: block; font-size: 11px; color: var(--text-muted); margin-top: 2px; }
  .custom-group { margin-top: 8px; }
  .custom-input {
    width: 100%; padding: 8px 12px;
    border: 1px solid var(--border); border-radius: 6px;
    background: var(--bg-primary); color: var(--text-primary);
    font-size: 13px; box-sizing: border-box;
  }
  .custom-actions { display: flex; gap: 8px; justify-content: flex-end; margin-top: 8px; }
  .btn-sm { padding: 6px 12px; font-size: 12px; }

  .reentry-list { display: flex; flex-direction: column; gap: 12px; }
  .reentry-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 14px 16px;
    background: var(--bg-secondary);
    border-radius: 8px;
    border: 1px solid var(--border);
  }
  .reentry-item.error { border-color: var(--danger); }
  .reentry-item.success { border-color: var(--success); }
  .reentry-item.skipped { border-color: var(--warning); }
  .reentry-info { display: flex; align-items: center; gap: 8px; flex: 1; min-width: 0; }
  .reentry-icon { font-size: 14px; width: 20px; text-align: center; color: var(--text-muted); }
  .reentry-item.success .reentry-icon { color: var(--success); }
  .reentry-item.error .reentry-icon { color: var(--danger); }
  .reentry-label { font-size: 14px; color: var(--text-primary); font-weight: 500; }
  .reentry-meta { font-size: 12px; color: var(--text-muted); }
  .reentry-error { font-size: 12px; color: var(--danger); margin-left: auto; }
  .reentry-actions { display: flex; gap: 8px; flex-shrink: 0; }
  .reentry-footer { display: flex; justify-content: flex-end; gap: 12px; margin-top: 24px; padding-top: 16px; border-top: 1px solid var(--border); }
</style>

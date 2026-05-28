<script>
  import { onMount } from 'svelte';
  import { readEnvVars, applyEnvChanges } from '../lib/api.js';
  import { addToast } from '../lib/stores/toast.js';

  let scope = $state('system');
  let envVars = $state([]);
  let loading = $state(true);

  // 编辑器弹窗状态
  let showEditor = $state(false);
  let editingVar = $state(null);
  let editorLines = $state([]);
  let editingOrigValue = $state('');
  let newLineText = $state('');
  let showAddDialog = $state(false);
  let newVarName = $state('');
  let newVarValue = $state('');

  onMount(() => loadVars());

  async function loadVars() {
    loading = true;
    try {
      envVars = await readEnvVars(scope);
    } catch (e) {
      addToast(`读取环境变量失败: ${e}`, 'error');
    } finally {
      loading = false;
    }
  }

  function handleScopeChange(newScope) {
    scope = newScope;
    showEditor = false;
    loadVars();
  }

  // ─── 编辑器 ───

  function openEditor(v) {
    editingVar = v;
    editingOrigValue = v.value;
    const parts = v.value.split(';');
    editorLines = parts.map(p => p.trim());
    showEditor = true;
  }

  function closeEditor() {
    showEditor = false;
    editingVar = null;
    editorLines = [];
    editingOrigValue = '';
    newLineText = '';
  }

  function cancelEditor() {
    closeEditor();
  }

  function updateLine(index, val) {
    editorLines[index] = val;
    editorLines = editorLines; // trigger reactivity
  }

  function removeLine(index) {
    editorLines = editorLines.filter((_, i) => i !== index);
  }

  function addLine(val) {
    editorLines = [...editorLines, val || ''];
  }

  async function confirmEditor() {
    const newValue = editorLines
      .map(l => l.trim())
      .filter(l => l.length > 0)
      .join(';');

    // 未变化
    if (newValue === editingOrigValue) {
      closeEditor();
      return;
    }

    // 全部删除 → 删除变量
    if (newValue.length === 0) {
      try {
        await applyEnvChanges([{ action: 'delete', name: editingVar.name, value: '' }], scope);
        addToast(`已删除 ${editingVar.name}`, 'success');
        closeEditor();
        await loadVars();
      } catch (e) {
        addToast(`删除失败: ${e}`, 'error');
      }
      return;
    }

    try {
      await applyEnvChanges([{ action: 'modify', name: editingVar.name, value: newValue }], scope);
      addToast(`已更新 ${editingVar.name}`, 'success');
      closeEditor();
      await loadVars();
    } catch (e) {
      addToast(`更新失败: ${e}`, 'error');
    }
  }

  // ─── 新增 ───

  async function confirmAdd() {
    const name = newVarName.trim();
    const value = newVarValue.trim();
    if (!name) {
      addToast('请输入变量名', 'error');
      return;
    }
    try {
      await applyEnvChanges([{ action: 'add', name, value }], scope);
      addToast(`已新增 ${name}`, 'success');
      showAddDialog = false;
      newVarName = '';
      newVarValue = '';
      await loadVars();
    } catch (e) {
      addToast(`新增失败: ${e}`, 'error');
    }
  }

  // ─── 删除 ───

  async function deleteVar(v) {
    if (!confirm(`确定删除环境变量 ${v.name}？`)) return;
    try {
      await applyEnvChanges([{ action: 'delete', name: v.name, value: '' }], scope);
      addToast(`已删除 ${v.name}`, 'success');
      await loadVars();
    } catch (e) {
      addToast(`删除失败: ${e}`, 'error');
    }
  }
</script>

<div class="env-editor">
  <div class="header">
    <h2 class="page-title">🔧 环境变量编辑器</h2>
    <div class="scope-tabs">
        <button class="tab" class:active={scope === 'system'} onclick={() => handleScopeChange('system')}>
          系统变量
        </button>
        <button class="tab" class:active={scope === 'user'} onclick={() => handleScopeChange('user')}>
          用户变量
        </button>
      </div>
      <button class="btn btn-primary" onclick={() => showAddDialog = true}>＋ 新增变量</button>
  </div>

  {#if loading}
    <div class="empty-state"><div class="spinner"></div><p>加载中...</p></div>
  {:else if envVars.length === 0}
    <div class="empty-state">
      <div class="icon">🔧</div>
      <h3>暂无可编辑的环境变量</h3>
      <button class="btn btn-primary" style="margin-top: 12px" onclick={() => showAddDialog = true}>＋ 新增变量</button>
    </div>
  {:else}
    <div class="var-table">
      <div class="table-header">
        <span class="col-name">变量名</span>
        <span class="col-value">值</span>
        <span class="col-actions">操作</span>
      </div>
      {#each envVars as v (v.name)}
        <div class="var-row">
          <span class="col-name">{v.name}</span>
          <span class="col-value">{v.value?.substring(0, 80)}{(v.value?.length || 0) > 80 ? '...' : ''}</span>
          <span class="col-actions">
            <button class="btn btn-sm btn-ghost" onclick={() => openEditor(v)}>编辑</button>
            <button class="btn btn-sm btn-danger" onclick={() => deleteVar(v)}>删除</button>
          </span>
        </div>
      {/each}
    </div>
  {/if}
</div>

{#if showEditor}
  <div class="overlay" onclick={cancelEditor}>
    <div class="editor-dialog" onclick={(e) => e.stopPropagation()}>
      <div class="editor-header">
        <h3>编辑 {editingVar?.name}</h3>
        <button class="close-btn" onclick={cancelEditor}>&times;</button>
      </div>
      <div class="editor-body">
        {#each editorLines as line, i}
          <div class="editor-row">
            <input
              class="editor-input"
              type="text"
              value={line}
              oninput={(e) => updateLine(i, e.target.value)}
              placeholder="输入值..."
            />
            <button class="btn btn-icon btn-danger" onclick={() => removeLine(i)} title="删除此行">&times;</button>
          </div>
        {/each}
        <div class="add-row">
          <input
            class="editor-input"
            type="text"
            placeholder="新增..."
            bind:value={newLineText}
            onkeydown={(e) => { if (e.key === 'Enter' && newLineText.trim()) { addLine(newLineText.trim()); newLineText = ''; } }}
          />
          <button class="btn btn-sm btn-ghost" onclick={() => { if (newLineText.trim()) { addLine(newLineText.trim()); newLineText = ''; } }}>+ 添加</button>
        </div>
      </div>
      <div class="editor-footer">
        <button class="btn btn-ghost" onclick={cancelEditor}>取消</button>
        <button class="btn btn-primary" onclick={confirmEditor}>确定</button>
      </div>
    </div>
  </div>
{/if}

{#if showAddDialog}
  <div class="overlay" onclick={() => showAddDialog = false}>
    <div class="editor-dialog" onclick={(e) => e.stopPropagation()}>
      <div class="editor-header">
        <h3>新增环境变量</h3>
        <button class="close-btn" onclick={() => showAddDialog = false}>&times;</button>
      </div>
      <div class="editor-body">
        <div class="form-group">
          <label class="form-label">变量名</label>
          <input class="editor-input" type="text" bind:value={newVarName} placeholder="例如 MY_VAR" />
        </div>
        <div class="form-group">
          <label class="form-label">变量值</label>
          <input class="editor-input" type="text" bind:value={newVarValue} placeholder="变量值" />
        </div>
      </div>
      <div class="editor-footer">
        <button class="btn btn-ghost" onclick={() => { showAddDialog = false; newVarName = ''; newVarValue = ''; }}>取消</button>
        <button class="btn btn-primary" onclick={confirmAdd}>确定</button>
      </div>
    </div>
  </div>
{/if}

<style>
  .env-editor { max-width: 960px; margin: 0 auto; }
  .header { display: flex; align-items: center; justify-content: space-between; margin-bottom: 20px; }
  .page-title { font-size: 24px; }
  .scope-tabs { display: flex; gap: 4px; background: var(--bg-secondary); padding: 4px; border-radius: 6px; }
  .tab { padding: 6px 16px; border-radius: 4px; font-size: 13px; background: transparent; color: var(--text-secondary); cursor: pointer; }
  .tab.active { background: var(--bg-card); color: var(--text-primary); font-weight: 500; box-shadow: 0 1px 3px var(--shadow); }
  .empty-state { text-align: center; padding: 60px 0; color: var(--text-secondary); }
  .spinner { width: 20px; height: 20px; border: 2px solid var(--border); border-top-color: var(--accent); border-radius: 50%; animation: spin 0.8s linear infinite; margin: 0 auto 12px; }
  @keyframes spin { to { transform: rotate(360deg); } }
  .var-table { display: flex; flex-direction: column; gap: 2px; }
  .table-header, .var-row { display: grid; grid-template-columns: 2fr 4fr 1fr; gap: 8px; align-items: center; padding: 8px 12px; font-size: 13px; }
  .table-header { background: var(--bg-secondary); border-radius: 6px 6px 0 0; font-weight: 600; color: var(--text-secondary); }
  .var-row { background: var(--bg-card); border-bottom: 1px solid var(--border); }
  .col-actions { display: flex; gap: 4px; justify-content: flex-end; }

  /* ─── 编辑器遮罩 ─── */
  .overlay {
    position: fixed; inset: 0; z-index: 100;
    background: rgba(0,0,0,0.4);
    display: flex; align-items: center; justify-content: center;
  }
  .editor-dialog {
    background: var(--bg-primary);
    border-radius: 12px;
    width: 520px; max-width: 90vw;
    max-height: 80vh;
    display: flex; flex-direction: column;
    box-shadow: 0 8px 32px rgba(0,0,0,0.2);
  }
  .editor-header {
    display: flex; align-items: center; justify-content: space-between;
    padding: 16px 20px; border-bottom: 1px solid var(--border);
  }
  .editor-header h3 { margin: 0; font-size: 16px; }
  .close-btn { background: none; border: none; font-size: 22px; cursor: pointer; color: var(--text-muted); }
  .close-btn:hover { color: var(--text-primary); }
  .editor-body {
    padding: 12px 20px;
    overflow-y: auto;
    flex: 1;
  }
  .editor-row {
    display: flex; gap: 8px; align-items: center;
    margin-bottom: 6px;
  }
  .editor-input {
    flex: 1; padding: 8px 12px;
    border: 1px solid var(--border); border-radius: 6px;
    background: var(--bg-secondary); color: var(--text-primary);
    font-size: 13px; font-family: var(--font-mono);
    box-sizing: border-box;
  }
  .btn-icon {
    width: 32px; height: 32px;
    display: flex; align-items: center; justify-content: center;
    border-radius: 6px; border: none; cursor: pointer;
    font-size: 16px; flex-shrink: 0;
  }
  .btn-danger { background: var(--danger-bg); color: var(--danger); }
  .btn-danger:hover { background: var(--danger); color: white; }
  .add-row {
    display: flex; gap: 8px; align-items: center;
    padding-top: 8px; margin-top: 4px;
    border-top: 1px dashed var(--border);
  }
  .editor-footer {
    display: flex; justify-content: flex-end; gap: 8px;
    padding: 12px 20px; border-top: 1px solid var(--border);
  }
  .form-group { margin-bottom: 16px; }
  .form-group:last-child { margin-bottom: 0; }
  .form-label { display: block; font-size: 13px; font-weight: 500; margin-bottom: 6px; color: var(--text-secondary); }
</style>

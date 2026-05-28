<script>
  let { component, onClose } = $props();

  const info = {
    gsudo: {
      name: 'gsudo',
      icon: '🔐',
      desc: 'gsudo 是 sudo 的 Windows 替代品。它允许普通应用以管理员权限执行单个命令，而无需以管理员身份重新启动整个程序。',
      usage: 'CodePrep 使用 gsudo 来修改系统环境变量（如 PATH）。此版本已内置 gsudo，无需单独安装。',
      status: '已内置'
    }
  };

  let current = $derived(info[component] || { name: component, icon: '📦', desc: '', usage: '', status: '' });
</script>

<div class="overlay" onclick={onClose}>
  <div class="dialog" onclick={(e) => e.stopPropagation()}>
    <div class="dialog-header">
      <h3>{current.icon} {current.name}</h3>
      <button class="close-btn" onclick={onClose}>&times;</button>
    </div>

    <div class="dialog-body">
      <div class="status-row">
        <span class="status-badge installed">{current.status}</span>
      </div>

      <div class="desc-section">
        <h4>说明</h4>
        <p>{current.desc}</p>
      </div>

      <div class="usage-section">
        <h4>在 CodePrep 中的用途</h4>
        <p>{current.usage}</p>
      </div>
    </div>

    <div class="dialog-footer">
      <button class="btn btn-ghost" onclick={onClose}>关闭</button>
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
    width: 460px; max-width: 90vw;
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
  .status-row { margin-bottom: 16px; }
  .status-badge { display: inline-block; padding: 3px 10px; border-radius: 4px; font-size: 12px; font-weight: 600; }
  .status-badge.installed { background: var(--success-bg, #e6f7e6); color: var(--success); }
  .desc-section, .usage-section { margin-bottom: 16px; }
  .desc-section h4, .usage-section h4 { font-size: 13px; color: var(--text-secondary); margin: 0 0 4px 0; }
  .desc-section p, .usage-section p { font-size: 14px; color: var(--text-primary); line-height: 1.5; margin: 0; }
  .dialog-footer {
    display: flex; align-items: center; justify-content: flex-end;
    gap: 8px; padding: 12px 20px; border-top: 1px solid var(--border);
  }
</style>
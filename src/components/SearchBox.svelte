<script>
  let { value = $bindable(''), placeholder = '搜索开发工具...' } = $props();

  let inputEl;
  let timer;

  function handleInput(e) {
    clearTimeout(timer);
    timer = setTimeout(() => {
      value = e.target.value;
    }, 300);
  }

  function handleClear() {
    value = '';
    if (inputEl) inputEl.value = '';
  }
</script>

<div class="search-box">
  <span class="search-icon">🔍</span>
  <input
    bind:this={inputEl}
    type="text"
    class="search-input"
    placeholder={placeholder}
    oninput={handleInput}
  />
  <button class="search-clear" onclick={handleClear}>×</button>
</div>

<style>
  .search-box {
    display: flex;
    align-items: center;
    background: var(--bg-secondary);
    border: 1px solid var(--border);
    border-radius: 8px;
    padding: 0 12px;
    transition: border-color 0.2s;
  }
  .search-box:focus-within {
    border-color: var(--accent);
    background: var(--bg-primary);
  }
  .search-icon { font-size: 16px; margin-right: 8px; }
  .search-input {
    flex: 1;
    border: none;
    background: transparent;
    padding: 10px 0;
    font-size: 14px;
    outline: none;
    color: var(--text-primary);
  }
  .search-clear {
    background: none;
    border: none;
    font-size: 18px;
    color: var(--text-muted);
    cursor: pointer;
    padding: 4px;
  }
  .search-clear:hover { color: var(--text-primary); }
</style>

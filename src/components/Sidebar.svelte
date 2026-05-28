<script>
  import { theme } from '../lib/stores/theme.js';
  import { searchQuery, searchResults, searchTotal, isSearching } from '../lib/stores/packages.js';
  import { searchPackages, searchPackagesLocal } from '../lib/api.js';

  let { currentRoute = $bindable('home') } = $props();

  const navItems = [
    { id: 'home', icon: '🏠', label: '首页' },
    { id: 'discover', icon: '🔍', label: '发现' },
    { id: 'presets', icon: '📦', label: '一键装' },
    { id: 'installed', icon: '✅', label: '已安装' },
    { id: 'env-editor', icon: '🔧', label: '环境变量' },
    { id: 'settings', icon: '⚙️', label: '设置' },
  ];

  let searchValue = $state('');

  async function doSearch() {
    const q = searchValue.trim();
    if (!q) return;
    isSearching.set(true);
    searchQuery.set(q);
    currentRoute = 'discover';

    try {
      const local = await searchPackagesLocal(q, null, null, 1, 60);
      searchResults.set(local.packages);
      searchTotal.set(local.total);

      const full = await searchPackages(q, null, null, 1, 60);
      searchResults.set(full.packages);
      searchTotal.set(full.total);
    } catch (_) {
      searchResults.set([]);
    } finally {
      isSearching.set(false);
    }
  }

  function onKeydown(e) {
    if (e.key === 'Enter') doSearch();
  }
</script>

<nav class="sidebar">
  <div class="logo">
    <span class="logo-icon">⚡</span>
    <span class="logo-text">CodePrep</span>
  </div>
  <div class="sidebar-search">
    <div class="search-wrap">
      <input
        type="text"
        class="search-input"
        placeholder="搜索软件..."
        bind:value={searchValue}
        onkeydown={onKeydown}
      />
      <button class="search-btn" onclick={doSearch}>🔍</button>
    </div>
  </div>
  <div class="nav-list">
    {#each navItems as item}
      <button
        class="nav-item"
        class:active={currentRoute === item.id}
        onclick={() => currentRoute = item.id}
      >
        <span class="nav-icon">{item.icon}</span>
        <span class="nav-label">{item.label}</span>
      </button>
    {/each}
  </div>
  <div class="sidebar-footer">
    <span class="version">v0.1.0</span>
  </div>
</nav>

<style>
  .sidebar {
    width: var(--sidebar-width);
    min-width: var(--sidebar-width);
    background: var(--bg-sidebar);
    border-right: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    height: 100vh;
  }
  .logo {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 16px 20px;
    font-size: 18px;
    font-weight: 700;
    border-bottom: 1px solid var(--border);
  }
  .logo-icon { font-size: 24px; }
  .logo-text { color: var(--text-primary); }
  .sidebar-search { padding: 8px 16px; }
  .search-wrap { position: relative; display: flex; align-items: center; }
  .search-input {
    width: 100%;
    padding: 7px 36px 7px 10px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: var(--bg-primary);
    color: var(--text-primary);
    font-size: 13px;
    outline: none;
    box-sizing: border-box;
  }
  .search-input:focus { border-color: var(--accent); }
  .search-input::placeholder { color: var(--text-muted); }
  .search-btn {
    position: absolute;
    right: 4px;
    top: 50%;
    transform: translateY(-50%);
    background: none;
    border: none;
    cursor: pointer;
    padding: 4px;
    font-size: 14px;
    line-height: 1;
    color: var(--text-muted);
  }
  .search-btn:hover { color: var(--text-primary); }
  .nav-list {
    flex: 1;
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .nav-item {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px;
    border-radius: 6px;
    background: transparent;
    color: var(--text-secondary);
    font-size: 14px;
    text-align: left;
    width: 100%;
  }
  .nav-item:hover {
    background: var(--bg-primary);
    color: var(--text-primary);
  }
  .nav-item.active {
    background: var(--accent);
    color: white;
  }
  .nav-icon { font-size: 18px; }
  .sidebar-footer {
    padding: 12px 20px;
    border-top: 1px solid var(--border);
  }
  .version {
    font-size: 12px;
    color: var(--text-muted);
  }
</style>

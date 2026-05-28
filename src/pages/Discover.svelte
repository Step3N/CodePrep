<script>
  import { onMount, onDestroy } from 'svelte';
  import { searchPackages, onInstallComplete } from '../lib/api.js';
  import { searchQuery, searchResults, searchTotal, isSearching } from '../lib/stores/packages.js';
  import PackageCard from '../components/PackageCard.svelte';

  let { onInstall, onUninstall, navigate } = $props();
  let activeCategory = $state('');
  let presetPackages = $state([]);
  let presetTotal = $state(0);
  let loadingPresets = $state(false);
  let currentPage = $state(1);
  let unlistenComplete = $state(null);

  const pageSize = 60;

  const categories = [
    { id: '', label: '全部' },
    { id: '编程语言/工具', label: '编程语言/工具' },
    { id: '编辑器/IDE', label: '编辑器/IDE' },
    { id: '版本控制', label: '版本控制' },
    { id: '数据库', label: '数据库' },
    { id: 'DevOps/容器', label: 'DevOps/容器' },
    { id: 'AI/数据科学', label: 'AI/数据科学' },
    { id: '终端工具', label: '终端工具' },
    { id: '实用工具', label: '实用工具' },
  ];

  onMount(async () => {
    loadPresets(activeCategory, 1);
    unlistenComplete = await onInstallComplete(() => {
      if ($searchResults.length > 0 && $searchQuery) {
        navigateSearch($searchQuery, currentPage);
      } else {
        loadPresets(activeCategory, currentPage);
      }
    });
  });

  onDestroy(() => {
    unlistenComplete?.();
    searchResults.set([]);
    searchTotal.set(0);
    searchQuery.set('');
  });

  async function loadPresets(cat, page) {
    loadingPresets = true;
    currentPage = page;
    try {
      const result = await searchPackages('', null, cat || null, page, pageSize);
      presetPackages = result.packages;
      presetTotal = result.total;
    } catch (_) {
      presetPackages = [];
    } finally {
      loadingPresets = false;
    }
  }

  function selectCategory(cat) {
    activeCategory = cat;
    searchResults.set([]);
    searchQuery.set('');
    loadPresets(cat, 1);
  }

  function prevPage() {
    if (currentPage > 1) {
      if ($searchResults.length > 0) {
        navigateSearch($searchQuery, currentPage - 1);
      } else {
        loadPresets(activeCategory, currentPage - 1);
      }
    }
  }

  function nextPage() {
    const maxPage = $searchResults.length > 0
      ? Math.ceil($searchTotal / pageSize)
      : Math.ceil(presetTotal / pageSize);
    if (currentPage < maxPage) {
      if ($searchResults.length > 0) {
        navigateSearch($searchQuery, currentPage + 1);
      } else {
        loadPresets(activeCategory, currentPage + 1);
      }
    }
  }

  async function navigateSearch(q, page) {
    isSearching.set(true);
    currentPage = page;
    try {
      const result = await searchPackages(q, null, null, page, pageSize);
      searchResults.set(result.packages);
      searchTotal.set(result.total);
    } catch (_) {
      searchResults.set([]);
    } finally {
      isSearching.set(false);
    }
  }

  function handleDetail(pkg) {
    navigate('package-detail', { name: pkg.name, source: pkg.source });
  }
</script>

<div class="discover">
  <h2 class="page-title">发现软件</h2>

  <div class="category-pills">
    {#each categories as cat}
      <button
        class="pill"
        class:active={activeCategory === cat.id}
        onclick={() => selectCategory(cat.id)}
      >
        {cat.label}
      </button>
    {/each}
  </div>

  {#if $isSearching && $searchResults.length === 0}
    <div class="loading">搜索中...</div>
  {:else if $searchResults.length > 0}
    <div class="search-header">
      <p class="result-count">
        搜索结果 · 共 {$searchTotal} 个结果
        {#if $isSearching}
          <span class="remote-hint">
            <span class="pulse-dot"></span>
            正在从官方源搜索...
          </span>
        {/if}
      </p>
    </div>
    <div class="results-grid">
      {#each $searchResults as pkg (pkg.id)}
        <PackageCard {pkg} {onInstall} {onUninstall} onDetail={handleDetail} />
      {/each}
    </div>
    {#if $searchTotal > pageSize}
      <div class="pagination">
        <button class="page-btn" onclick={prevPage} disabled={currentPage <= 1}>‹ 上一页</button>
        <span class="page-info">第 {currentPage} / {Math.ceil($searchTotal / pageSize)} 页</span>
        <button class="page-btn" onclick={nextPage} disabled={currentPage >= Math.ceil($searchTotal / pageSize)}>下一页 ›</button>
      </div>
    {/if}
  {:else if $searchQuery}
    <div class="empty-state">
      <div class="icon">🔍</div>
      <h3>未找到相关软件</h3>
      <p>试试其他关键词</p>
    </div>
  {:else if loadingPresets}
    <div class="loading">加载中...</div>
  {:else if presetPackages.length > 0}
    <p class="result-count">
      {activeCategory || '全部'} · 共 {presetTotal} 个预置软件
    </p>
    <div class="results-grid">
      {#each presetPackages as pkg (pkg.id)}
        <PackageCard {pkg} {onInstall} {onUninstall} onDetail={handleDetail} />
      {/each}
    </div>
    {#if presetTotal > pageSize}
      <div class="pagination">
        <button class="page-btn" onclick={prevPage} disabled={currentPage <= 1}>‹ 上一页</button>
        <span class="page-info">第 {currentPage} / {Math.ceil(presetTotal / pageSize)} 页</span>
        <button class="page-btn" onclick={nextPage} disabled={currentPage >= Math.ceil(presetTotal / pageSize)}>下一页 ›</button>
      </div>
    {/if}
  {:else}
    <div class="empty-state">
      <div class="icon">📦</div>
      <h3>该分类暂无预置软件</h3>
      <p>试试其他分类</p>
    </div>
  {/if}
</div>

<style>
  .discover { max-width: 960px; margin: 0 auto; }
  .page-title { font-size: 24px; margin-bottom: 16px; }
  .category-pills { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 16px; }
  .pill { padding: 5px 14px; border-radius: 20px; font-size: 13px; background: var(--bg-secondary); color: var(--text-secondary); border: 1px solid var(--border); cursor: pointer; transition: all 0.15s; }
  .pill:hover { background: var(--bg-primary); color: var(--text-primary); }
  .pill.active { background: var(--accent); color: #fff; border-color: var(--accent); }
  .loading { text-align: center; padding: 60px 0; color: var(--text-secondary); font-size: 14px; }
  .result-count { font-size: 13px; color: var(--text-secondary); margin-bottom: 12px; }
  .search-header { margin-bottom: 12px; }
  .remote-hint { font-size: 12px; color: var(--text-muted); margin-left: 8px; display: inline-flex; align-items: center; gap: 4px; }
  .pulse-dot { display: inline-block; width: 6px; height: 6px; border-radius: 50%; background: var(--accent); animation: pulse 1s ease-in-out infinite; }
  @keyframes pulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.3; } }
  .results-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: 12px; }
  .empty-state { text-align: center; padding: 80px 20px; color: var(--text-secondary); }
  .empty-state .icon { font-size: 48px; margin-bottom: 12px; }
  .empty-state h3 { font-size: 18px; margin: 0 0 6px; }
  .empty-state p { font-size: 14px; margin: 0; }
  .pagination { display: flex; align-items: center; justify-content: center; gap: 12px; margin-top: 24px; padding: 12px 0; }
  .page-btn { padding: 6px 14px; border-radius: 6px; border: 1px solid var(--border); background: var(--bg-primary); color: var(--text-primary); font-size: 13px; cursor: pointer; }
  .page-btn:hover:not(:disabled) { background: var(--bg-secondary); }
  .page-btn:disabled { opacity: 0.4; cursor: default; }
  .page-info { font-size: 13px; color: var(--text-secondary); }
</style>

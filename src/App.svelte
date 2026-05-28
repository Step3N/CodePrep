<script>
  import { onMount } from 'svelte';
  import { theme } from './lib/stores/theme.js';
  import { addToast } from './lib/stores/toast.js';
  import { searchResults, searchQuery } from './lib/stores/packages.js';
  import { installLog, addLog, isInstalling, installQueue, updateItemStatus, refreshCounter } from './lib/stores/installQueue.js';
  import { searchPackages, installPackage, uninstallPackage, onInstallLog, onInstallComplete, getManagerStatus, getSettings } from './lib/api.js';

  import Sidebar from './components/Sidebar.svelte';
  import StatusBar from './components/StatusBar.svelte';
  import Toast from './components/Toast.svelte';
  import LogPanel from './components/LogPanel.svelte';

  import Home from './pages/Home.svelte';
  import Discover from './pages/Discover.svelte';
  import Presets from './pages/Presets.svelte';
  import Installed from './pages/Installed.svelte';
  import EnvEditor from './pages/EnvEditor.svelte';
  import Settings from './pages/Settings.svelte';
  import SetupWizard from './pages/SetupWizard.svelte';
  import PackageDetail from './pages/PackageDetail.svelte';
  import PresetDetail from './pages/PresetDetail.svelte';

  let currentRoute = $state('home');
  let showSetup = $state(false);
  let setupMode = $state('first-run');
  let routeParams = $state({});
  let showLog = $state(false);

  onMount(async () => {
    const unlistenLog = await onInstallLog((event) => {
      addLog(event.payload.line);
    });

    const unlistenComplete = await onInstallComplete((event) => {
      isInstalling.set(false);
      addToast(event.payload.line, 'success');
    });

    // 检查是否需要首次引导
    try {
      const status = await getManagerStatus();
      if (!status.chocolatey?.installed) {
        showSetup = true;
        setupMode = 'first-run';
      } else {
        const settings = await getSettings();
        const settingsObj = {};
        if (Array.isArray(settings)) {
          for (const s of settings) settingsObj[s.key] = s.value;
        }
        if (settingsObj.setup_done !== 'true') {
          showSetup = true;
          setupMode = 'first-run';
        }
      }
    } catch (e) { /* ignore */ }

    return () => {
      unlistenLog();
      unlistenComplete();
    };
  });

  // 切换主题时更新 data-theme
  $effect(() => {
    document.documentElement.setAttribute('data-theme', $theme);
  });

  function navigate(route, params = {}) {
    if (params.query) {
      searchQuery.set(params.query);
    }
    currentRoute = route;
    routeParams = params;
  }

  function openSetup(mode = 'reentry') {
    setupMode = mode;
    showSetup = true;
  }

  async function handleInstall(pkg) {
    try {
      isInstalling.set(true);
      showLog = true;
      addLog(`开始安装 ${pkg.name}...`);
      updateItemStatus(pkg.id || pkg.name, 'installing');
      await installPackage(pkg.name, pkg.source, pkg.version);
      updateItemStatus(pkg.id || pkg.name, 'completed');
      searchResults.update(list => list.map(p =>
        p.name === pkg.name && p.source === pkg.source
          ? { ...p, installed: true, installed_version: p.version || p.installed_version }
          : p
      ));
      refreshCounter.update(n => n + 1);
      addToast(`${pkg.name} 安装成功`, 'success');
    } catch (e) {
      updateItemStatus(pkg.id || pkg.name, 'failed');
      addToast(`安装失败: ${e}`, 'error');
    } finally {
      isInstalling.set(false);
    }
  }

  async function handleUninstall(pkg) {
    try {
      showLog = true;
      addLog(`开始卸载 ${pkg.name}...`);
      await uninstallPackage(pkg.name, pkg.source);
      searchResults.update(list => list.map(p =>
        p.name === pkg.name && p.source === pkg.source
          ? { ...p, installed: false, installed_version: null }
          : p
      ));
      refreshCounter.update(n => n + 1);
      addToast(`${pkg.name} 已卸载`, 'success');
    } catch (e) {
      addToast(`卸载失败: ${e}`, 'error');
    }
  }

  function handleSetupComplete() {
    showSetup = false;
    currentRoute = 'home';
  }
</script>

{#if showSetup}
  <SetupWizard onComplete={handleSetupComplete} mode={setupMode} />
{:else}
  <div class="layout">
    <Sidebar bind:currentRoute />
    <div class="main">
      <div class="content">
        {#if currentRoute === 'home'}
          <Home {navigate} {openSetup} />
        {:else if currentRoute === 'discover'}
          <Discover onInstall={handleInstall} onUninstall={handleUninstall} {navigate} />
        {:else if currentRoute === 'presets'}
          <Presets {navigate} onInstall={handleInstall} />
        {:else if currentRoute === 'installed'}
          <Installed />
        {:else if currentRoute === 'env-editor'}
          <EnvEditor />
        {:else if currentRoute === 'settings'}
          <Settings />
        {:else if currentRoute === 'package-detail'}
          <PackageDetail name={routeParams.name} source={routeParams.source} onInstall={handleInstall} onUninstall={handleUninstall} {navigate} />
        {:else if currentRoute === 'preset-detail'}
          <PresetDetail presetId={routeParams.id} onInstall={handleInstall} onUninstall={handleUninstall} {navigate} />
        {:else}
          <Home {navigate} {openSetup} />
        {/if}
      </div>
      {#if showLog}
        <LogPanel onClose={() => showLog = false} />
      {/if}
      <StatusBar />
    </div>
  </div>
{/if}

<Toast />

<style>
  :global(body) { margin: 0; overflow: hidden; }
  .layout { display: flex; height: 100vh; overflow: hidden; }
  .main { flex: 1; display: flex; flex-direction: column; overflow: hidden; }
  .content { flex: 1; overflow-y: auto; padding: 24px; }
</style>

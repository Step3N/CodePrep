import { writable, derived } from 'svelte/store';

// 安装队列
export const installQueue = writable([]);
export const installLog = writable([]);
export const isInstalling = writable(false);
export const currentProgress = writable(0);

// 安装状态变更信号 — 每次安装/卸载成功后 +1，用于触发 UI 刷新
export const refreshCounter = writable(0);

// 已完成的安装
export const completedCount = derived(installQueue, $q =>
  $q.filter(i => i.status === 'completed').length
);

export function addToQueue(items) {
  installQueue.update(q => {
    const newItems = items.map(item => ({
      ...item,
      status: 'pending', // pending | installing | completed | failed
      id: Date.now() + Math.random().toString(36),
    }));
    return [...q, ...newItems];
  });
}

export function updateItemStatus(id, status) {
  installQueue.update(q =>
    q.map(item => item.id === id ? { ...item, status } : item)
  );
}

export function clearQueue() {
  installQueue.set([]);
}

export function addLog(line) {
  installLog.update(logs => [...logs, {
    line,
    timestamp: new Date().toLocaleTimeString(),
  }]);
}

export function clearLog() {
  installLog.set([]);
}

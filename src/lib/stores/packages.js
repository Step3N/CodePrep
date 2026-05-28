import { writable } from 'svelte/store';

// 搜索状态
export const searchQuery = writable('');
export const searchResults = writable([]);
export const searchTotal = writable(0);
export const searchPage = writable(1);
export const isSearching = writable(false);

// 已安装包列表
export const installedPackages = writable([]);

// 包详情
export const currentPackage = writable(null);

// 预设方案
export const presets = writable([]);

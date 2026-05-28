import { writable } from 'svelte/store';

const stored = typeof localStorage !== 'undefined' ? localStorage.getItem('codeprep-theme') : null;
export const theme = writable(stored || 'light');

theme.subscribe((val) => {
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem('codeprep-theme', val);
  }
});

export function toggleTheme() {
  theme.update(t => t === 'light' ? 'dark' : 'light');
}

import './assets/styles/global.css';
import './assets/styles/layout.css';
import './assets/styles/components.css';
import App from './App.svelte';
import { mount } from 'svelte';

const app = mount(App, {
  target: document.getElementById('app'),
});

export default app;

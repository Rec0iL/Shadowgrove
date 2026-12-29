import '@fontsource-variable/red-hat-display';
import '@fontsource-variable/red-hat-text';
import { mount } from 'svelte';
import App from './App.svelte';
import './app.css';

export default mount(App, { target: document.getElementById('app')! });

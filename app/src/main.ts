import '@fontsource-variable/red-hat-display';
import '@fontsource-variable/red-hat-text';
// For names and texts on the wall.
import '@fontsource-variable/fredoka';
import '@fontsource/abril-fatface';
import '@fontsource/pacifico';
import '@fontsource/saira-stencil-one';
import { mount } from 'svelte';
import App from './App.svelte';
import './app.css';

export default mount(App, { target: document.getElementById('app')! });

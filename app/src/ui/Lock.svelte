<script lang="ts">
  import Icon from './Icon.svelte';

  /** Ties together the two controls it sits between. */
  let { label, on, title, onclick }: { label: string; on: boolean; title: string; onclick: () => void } = $props();
</script>

<button class={{ on }} aria-pressed={on} aria-label={label} {title} {onclick}><Icon name={on ? 'lock' : 'unlock'} size={18} /></button>

<style>
  button {
    position: relative;
    justify-self: end;
    display: grid;
    place-items: center;
    width: 42px;
    height: 32px;
    color: var(--soft);
    transition: color var(--quick);
  }
  button::before,
  button::after {
    content: '';
    position: absolute;
    width: 1.6px;
    height: 7px;
    background: currentColor;
    opacity: 0;
    transition: opacity var(--quick);
  }
  button::before {
    top: -1px;
  }
  button::after {
    bottom: -1px;
  }
  button.on {
    color: var(--key);
  }
  button.on::before,
  button.on::after {
    opacity: 1;
  }
  button:hover {
    color: var(--text);
  }
</style>

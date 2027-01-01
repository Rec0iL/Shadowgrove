<script lang="ts">
  import { onMount, type Snippet } from 'svelte';
  import { t } from '../lib/i18n.svelte';
  import Icon from './Icon.svelte';

  let { title, lang, wide = false, label = t('Close'), onclose, children }: { title: string; lang?: string; wide?: boolean; label?: string; onclose: () => void; children: Snippet } = $props();
  const id = $props.id();
  let dialog: HTMLDialogElement;
  onMount(() => dialog.showModal());
  /** The way to shut it from outside: the focus goes back to where it was. */
  export const close = () => dialog.close();
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog bind:this={dialog} {lang} class={{ wide }} aria-labelledby={id} {onclose} onclick={(e) => e.target === dialog && dialog.close()}>
  <div class="page">
    <header>
      <h2 {id}>{title}</h2>
      <button class="icon" aria-label={label} title={label} onclick={close}><Icon name="close" /></button>
    </header>
    {@render children()}
  </div>
</dialog>

<style>
  dialog {
    width: min(560px, calc(100vw - 32px));
    max-height: calc(100dvh - 32px);
    margin: auto;
    padding: 0;
    border: 0;
    border-radius: 16px;
    background: var(--panel);
    color: var(--text);
    scrollbar-width: thin;
    scrollbar-color: var(--line) transparent;
  }
  .wide {
    width: min(760px, calc(100vw - 32px));
  }
  dialog::backdrop {
    background: rgb(0 0 0 / 0.5);
  }
  .page {
    display: grid;
    gap: 6px;
    padding: 20px 24px 24px;
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .icon {
    display: grid;
    place-items: center;
    min-width: 40px;
    height: 40px;
    border-radius: 10px;
    color: var(--soft);
    transition: background var(--quick), color var(--quick);
  }
  .icon:hover {
    background: var(--raised);
    color: var(--text);
  }
  h2 {
    font-size: 22px;
  }
  @media (max-width: 819px) {
    .page {
      padding: 14px 16px 18px;
    }
  }
</style>

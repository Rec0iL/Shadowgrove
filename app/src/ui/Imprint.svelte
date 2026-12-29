<script module lang="ts">
  /** Put in when the page is built (vite.config.ts); without it there is no Impressum to show. */
  declare const __LEGAL__: { name: string; street: string; city: string; email: string } | null;
  export const LEGAL = __LEGAL__;
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from './Icon.svelte';

  let { onclose }: { onclose: () => void } = $props();
  let dialog: HTMLDialogElement;
  let mail = $state('');
  onMount(() => dialog.showModal());
  const reveal = () => (mail = new TextDecoder().decode(Uint8Array.from(atob(LEGAL!.email), (c) => c.charCodeAt(0))));
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog bind:this={dialog} lang="de" aria-labelledby="imprint-title" {onclose} onclick={(e) => e.target === dialog && dialog.close()}>
  <div class="page">
    <header>
      <h2 id="imprint-title">Impressum</h2>
      <button class="icon" aria-label="Schließen" title="Schließen (Esc)" onclick={() => dialog.close()}><Icon name="close" /></button>
    </header>
    {#if LEGAL}
      <h3>Angaben gemäß § 5 DDG</h3>
      <p>{LEGAL.name}<br />{LEGAL.street}<br />{LEGAL.city}</p>
      <h3>Kontakt</h3>
      <p>E-Mail: {#if mail}<a href="mailto:{mail}">{mail}</a>{:else}<button class="link" onclick={reveal}>anzeigen</button>{/if}</p>
      <h3>Verantwortlich für den Inhalt nach § 18 Abs. 2 MStV</h3>
      <p>{LEGAL.name}, Anschrift wie oben.</p>
    {/if}
    <h3>Haftung für Inhalte und Links</h3>
    <p>Shadowgrove ist ein Hobbyprojekt. Die Inhalte sind mit Sorgfalt erstellt, für Richtigkeit und Vollständigkeit gibt es keine Gewähr. Auf verlinkte Seiten Dritter besteht kein Einfluss, für deren Inhalte sind die jeweiligen Betreiber verantwortlich. Bei Hinweisen auf Rechtsverstöße werden betroffene Inhalte oder Links umgehend entfernt.</p>
    <h3>Urheberrecht und Lizenz</h3>
    <p>Der Quellcode steht wahlweise unter der MIT- oder der Apache-2.0-Lizenz: <a href="https://github.com/Rec0iL/Shadowgrove" target="_blank" rel="noopener">github.com/Rec0iL/Shadowgrove</a>.</p>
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
  h3 {
    margin-top: 10px;
    font-size: 15px;
    font-weight: 620;
  }
  p {
    color: var(--soft);
    overflow-wrap: anywhere;
  }
  a,
  .link {
    color: var(--key);
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .link {
    padding: 0;
    border: 0;
    background: none;
    font: inherit;
    cursor: pointer;
  }
</style>

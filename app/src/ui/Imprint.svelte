<script module lang="ts">
  /** Put in when the page is built (vite.config.ts); without it there is no Impressum to show. */
  declare const __LEGAL__: { name: string; street: string; city: string; email: string } | null;
  export const LEGAL = __LEGAL__;
</script>

<script lang="ts">
  import Dialog from './Dialog.svelte';

  let { onclose }: { onclose: () => void } = $props();
  let mail = $state('');
  const reveal = () => (mail = new TextDecoder().decode(Uint8Array.from(atob(LEGAL!.email), (c) => c.charCodeAt(0))));
</script>

<Dialog title="Impressum" lang="de" label="Schließen" {onclose}>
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
</Dialog>

<style>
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
</style>

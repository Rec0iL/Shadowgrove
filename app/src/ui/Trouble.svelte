<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import { studio } from '../lib/state.svelte';
  import { BUILD } from '../lib/update.svelte';
  import Dialog from './Dialog.svelte';
  import Icon from './Icon.svelte';
  import { LEGAL } from './Imprint.svelte';

  let { onclose }: { onclose: () => void } = $props();

  // Only what helps to find it, and the user reads it before it is sent.
  const body = `What happened?\n\n\nWhat did you do just before?\n\n\n---\nVersion: ${BUILD}\nBrowser: ${navigator.userAgent}\n`;
  const link = `https://github.com/Rec0iL/Shadowgrove/issues/new?body=${encodeURIComponent(body)}`;
</script>

<Dialog title={t('Something wrong?')} {onclose}>
  <p>{t('Tell me what happened, in any language you like. The link opens a form on GitHub, where you need a free account. Everyone can read what you write there.')}</p>
  <p>{t('Nothing is sent from here by itself. The form only names your browser and this version.')}</p>
  <p>{t('Does it happen with one certain lamp? Then save that lamp and drag the file into the form. Your picture is in it, so only do that if others may see it.')}</p>
  <div>
    <a class="button main" href={link} target="_blank" rel="noopener"><Icon name="ladybug" /> {t('Open the form')}</a>
    <button class="button" onclick={() => studio.saveProject()}><Icon name="save" /> {t('Save my lamp')}</button>
  </div>
  {#if LEGAL}<p class="note">{t('No account? There is an e-mail address in the Impressum.')}</p>{/if}
</Dialog>

<style>
  p {
    margin-top: 6px;
    text-wrap: pretty;
  }
  div {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin: 14px 0 6px;
  }
  a {
    text-decoration: none;
  }
</style>

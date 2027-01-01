<script lang="ts">
  import { language, LANGUAGES, t, type Lang } from '../lib/i18n.svelte';
  import Flag from './Flag.svelte';
  import Icon from './Icon.svelte';

  const all = Object.entries(LANGUAGES) as [Lang, string][];
</script>

<button class="now" popovertarget="languages" title={t('Language')} aria-label="{t('Language')}: {LANGUAGES[language.now]}"><Flag of={language.now} /></button>
<div id="languages" popover>
  {#each all as [l, name] (l)}
    <button lang={l} aria-pressed={l === language.now} popovertarget="languages" popovertargetaction="hide" onclick={() => language.pick(l)}>
      <Flag of={l} />{name}{#if l === language.now}<Icon name="check" size={16} />{/if}
    </button>
  {/each}
</div>

<style>
  .now {
    display: grid;
    place-items: center;
    width: 42px;
    height: 40px;
    border-radius: 10px;
    transition: background var(--quick), transform var(--quick);
  }
  .now:hover {
    background: var(--raised);
  }
  .now:active {
    transform: scale(0.92);
  }
  div {
    inset: 70px 14px auto auto;
    margin: 0;
    padding: 6px;
    max-height: calc(100dvh - 90px);
    overflow-y: auto;
    border: 0;
    border-radius: 14px;
    background: var(--panel);
    color: var(--text);
    box-shadow: var(--shadow);
  }
  div button {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    min-height: 40px;
    padding: 0 12px;
    border-radius: 10px;
    font-weight: 550;
    text-align: left;
  }
  div button:hover {
    background: var(--raised);
  }
  div button :global(svg:last-child:not(:first-child)) {
    margin-left: auto;
    color: var(--key);
  }
  @media (max-width: 819px) {
    .now {
      width: 34px;
    }
    div {
      inset: 62px 10px auto auto;
    }
  }
</style>

<script lang="ts">
  import { slide } from 'svelte/transition';
  import { t } from '../lib/i18n.svelte';
  import { title } from '../lib/names';
  import { paint } from '../lib/picture';
  import { calm } from '../lib/scene';
  import { studio } from '../lib/state.svelte';
  import type { Ink } from '../lib/types';
  import Icon from './Icon.svelte';

  const ms = calm() ? 0 : 220;
  let input: HTMLInputElement;

  /** The uppermost first, as they lie on each other. */
  const rows = $derived(
    studio.layers
      .map(({ source: s, ink }, at) => ({ at, ink, name: title(s) }))
      .reverse(),
  );
  const draw = (ink: Ink) => (canvas: HTMLCanvasElement) => paint(canvas, ink, '#1d191f');
</script>

<section>
  <h3>{t('Several pictures')}</h3>
  {#if rows.length > 1}
    <ul transition:slide={{ duration: ms }}>
      {#each rows as r, i (r.at)}
        <li class={{ on: r.at === studio.below }}>
          <button class="pick" aria-pressed={r.at === studio.below} onclick={() => studio.pick(r.at)}>
            {#if r.ink}<canvas width="72" height="72" {@attach draw(r.ink)}></canvas>{/if}
            <span>{r.name}</span>
          </button>
          <button class="icon" disabled={i === 0} aria-label={t('Move {0} up', r.name)} title={t('Move up')} onclick={() => studio.raise(r.at)}><Icon name="raise" size={18} /></button>
          <button class="icon" aria-label={t('Remove {0}', r.name)} title={t('Remove')} onclick={() => studio.remove(r.at)}><Icon name="close" size={18} /></button>
        </li>
      {/each}
    </ul>
  {/if}
  <div class="more">
    <button class="button" onclick={() => input.click()}><Icon name="plus" size={18} /> {t('Add a picture')}</button>
    <button class="button" onclick={() => studio.add({ type: 'text', text: t('Hello'), font: 'plain' })}><Icon name="letters" size={18} /> {t('Add text')}</button>
  </div>
  <p class="note">
    {rows.length > 1
      ? t('Click one here or on the wall to work on it. Together they become one shadow. One that lies over the lamp can show on its cover: see Lamp, Picture on the cover.')
      : t('Put more on the same lamp, such as a name or a logo. Each can be moved, sized and turned on its own.')}
  </p>
  <input
    bind:this={input}
    type="file"
    accept=".svg,.png,.jpg,.jpeg,.webp,image/*"
    hidden
    onchange={(e) => {
      const f = e.currentTarget.files?.[0];
      if (f) void studio.open(f, true);
      e.currentTarget.value = '';
    }}
  />
</section>

<style>
  section {
    display: grid;
    gap: 8px;
  }
  h3 {
    font-size: 16px;
    font-weight: 620;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 4px;
  }
  li {
    display: flex;
    align-items: center;
    border-radius: 11px;
    transition: background var(--quick);
  }
  li:hover {
    background: var(--raised);
  }
  li.on {
    background: var(--raised);
    box-shadow: inset 0 0 0 1.5px var(--key);
  }
  .pick {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 5px;
    text-align: left;
    border-radius: 11px;
  }
  .pick span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  canvas {
    flex: none;
    width: 36px;
    height: 36px;
    padding: 2px;
    border-radius: 7px;
    background: radial-gradient(circle at 50% 60%, #fff0c2, #f0a04b 95%);
  }
  .icon {
    display: grid;
    place-items: center;
    width: 32px;
    height: 36px;
    color: var(--soft);
    transition: color var(--quick);
  }
  .icon:hover:not(:disabled) {
    color: var(--text);
  }
  .more {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  .more .button {
    padding: 0 8px;
    font-size: 13px;
  }
</style>

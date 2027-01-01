<script lang="ts">
  import { tick } from 'svelte';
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
  /** Row `i` on its way, `dy` px from its place, which would be row `to` if let go. */
  let held = $state<{ i: number; to: number; dy: number } | null>(null);
  let [start, step] = [0, 0];
  let list = $state<HTMLUListElement>();

  function grab(e: PointerEvent & { currentTarget: HTMLElement }, i: number) {
    if (e.button !== 0) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    const [a, b] = [...list!.children].map((c) => c.getBoundingClientRect().top);
    [start, step] = [e.clientY, b - a];
    held = { i, to: i, dy: 0 };
  }
  function pull(e: PointerEvent) {
    if (!held) return;
    const dy = Math.min(Math.max(e.clientY - start, -held.i * step), (rows.length - 1 - held.i) * step);
    held = { i: held.i, dy, to: held.i + Math.round(dy / step) };
  }
  function drop() {
    if (held) studio.move(rows[held.i].at, rows[held.to].at);
    held = null;
  }
  async function key(e: KeyboardEvent, i: number) {
    const to = i + ({ ArrowUp: -1, ArrowDown: 1 }[e.key] ?? 0);
    if (to === i) return;
    e.preventDefault();
    if (!rows[to]) return;
    studio.move(rows[i].at, rows[to].at);
    await tick();
    list?.children[to].querySelector<HTMLElement>('.grip')?.focus();
  }
  /** Where a row shows while another one is pulled past it. */
  const shift = (i: number) => {
    if (!held) return 0;
    if (i === held.i) return held.dy;
    return i > held.i && i <= held.to ? -step : i < held.i && i >= held.to ? step : 0;
  };
  const draw = (ink: Ink) => (canvas: HTMLCanvasElement) => paint(canvas, ink, '#1d191f');
</script>

<section>
  <h3>{t('Several pictures')}</h3>
  {#if rows.length > 1}
    <ul bind:this={list} class={{ sorting: held }} transition:slide={{ duration: ms }}>
      {#each rows as r, i (r.at)}
        <li class={{ on: r.at === studio.below, held: held?.i === i }} style:translate={held ? `0 ${shift(i)}px` : null}>
          <button class="pick" aria-pressed={r.at === studio.below} onclick={() => studio.pick(r.at)}>
            {#if r.ink}<canvas width="72" height="72" {@attach draw(r.ink)}></canvas>{/if}
            <span>{r.name}</span>
          </button>
          <button
            class="icon grip"
            aria-label={t('Move {0} up or down with the arrow keys', r.name)}
            title={t('Drag to change the order')}
            onpointerdown={(e) => grab(e, i)}
            onpointermove={pull}
            onpointerup={drop}
            onpointercancel={() => (held = null)}
            onkeydown={(e) => key(e, i)}><Icon name="grip" size={18} /></button>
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
    grid-template-columns: minmax(0, 1fr);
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
    grid-template-columns: minmax(0, 1fr);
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
  .sorting li:not(.held) {
    transition: translate var(--quick);
  }
  .held {
    position: relative;
    z-index: 1;
    background: var(--raised);
    box-shadow: var(--shadow);
  }
  .grip {
    cursor: grab;
    touch-action: none;
  }
  .sorting,
  .sorting .grip {
    cursor: grabbing;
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

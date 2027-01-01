<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { slide } from 'svelte/transition';
  import { Bench } from '../lib/guide';
  import { say, t } from '../lib/i18n.svelte';
  import { calm } from '../lib/scene';
  import type { Built } from '../lib/types';
  import Icon from './Icon.svelte';
  import Sheet from './Sheet.svelte';

  let { base, shade, extent, dark, onclose }: { base: Built; shade: Built; extent: number; dark: boolean; onclose: () => void } = $props();

  let dialog: HTMLDialogElement;
  let canvas: HTMLCanvasElement;
  let bench = $state.raw<Bench>();
  let noGraphics = $state(false);
  /** 0 is the list of what is needed, then the engine's steps. */
  let at = $state(0);
  let time = $state(0);
  let playing = $state(false);
  /** Goes on to the next step by itself. */
  let through = $state(false);
  let rest = 0;

  const steps = $derived([{ id: 'needs', title: t('What you need'), text: t('Everything to buy and to print for the lamp as it is set now.') }, ...shade.steps.map((s) => ({ id: s.id, title: say(s.title), text: say(s.text) }))]);
  const step = $derived(steps[Math.min(at, steps.length - 1)]);

  function play(on: boolean) {
    if (!bench || !at) return;
    clearTimeout(rest);
    if (on && time >= 1) bench.seek((time = 0));
    bench.playing = playing = on;
    if (!on) through = false;
  }

  function go(to: number, on = !calm()) {
    if (to < 0 || to >= steps.length) return;
    clearTimeout(rest);
    if (bench) bench.playing = playing = false;
    at = to;
    time = 0;
    if (!to || !bench) return play(false);
    bench.show(steps[to].id, 0);
    bench.playing = playing = on;
  }

  function ontime(now: number) {
    time = now;
    if (now < 1) return;
    playing = false;
    if (!through) return;
    if (at === steps.length - 1) through = false;
    // Time to read what was not read while it moved.
    else rest = window.setTimeout(() => go(at + 1, true), 1200 + step.text.length * 25);
  }

  function all() {
    if (through) return play(false);
    through = true;
    if (!at || (at === steps.length - 1 && time >= 1)) go(1, true);
    else play(true);
  }

  function keys(e: KeyboardEvent) {
    if (e.target instanceof HTMLInputElement) return;
    const by = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (!by) return;
    e.preventDefault();
    go(at + by);
  }

  $effect(() => bench?.setDark(dark));
  $effect(() => {
    // The parts can still change once: a draft may be on screen when this opens.
    bench?.setBuilt(base, shade, extent);
    untrack(() => {
      if (at >= steps.length) at = 1;
      if (at) bench?.show(steps[at].id, time, true);
    });
  });

  onMount(() => {
    dialog.showModal();
    try {
      bench = new Bench(canvas);
    } catch {
      noGraphics = true;
      return;
    }
    const b = bench;
    b.ontime = ontime;
    b.playing = playing = at > 0 && !calm();
    const watch = new ResizeObserver(() => b.resize());
    watch.observe(canvas);
    return () => {
      clearTimeout(rest);
      watch.disconnect();
      b.dispose();
    };
  });
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<dialog bind:this={dialog} aria-labelledby="guide-title" {onclose} onkeydown={keys}>
  <div class="view">
    <canvas bind:this={canvas} aria-label={t('The parts of your lamp being put together. Drag to look round, scroll to come closer.')}></canvas>
    {#if noGraphics}<p class="none">{t('Your browser cannot show 3D graphics here. The steps still tell you what to do.')}</p>{/if}
    {#if !at}<Sheet {base} {shade} />{/if}
    {#if step.id === 'wire'}<p class="key"><span class="plus"></span>{t('Red: plus')} <span class="minus"></span>{t('Blue: minus')}</p>{/if}
  </div>
  <section>
    <header>
      <h2 id="guide-title">{t('How to build it')}</h2>
      <button class="icon" aria-label={t('Close')} title={t('Close (Esc)')} onclick={() => dialog.close()}><Icon name="close" /></button>
    </header>
    <ol>
      {#each steps as s, i (s.id)}
        <li class={{ now: i === at, done: i < at }}>
          <button aria-current={i === at ? 'step' : undefined} onclick={() => go(i)}>
            <span class="no">{#if i < at}<Icon name="check" size={16} />{:else if i}{i}{:else}<Icon name="list" size={16} />{/if}</span>{s.title}
          </button>
          {#if i === at}<p
              aria-live="polite"
              transition:slide={{ duration: calm() ? 0 : 220 }}
              onintroend={(e) => e.currentTarget.parentElement?.scrollIntoView({ block: 'nearest' })}>{s.text}</p>{/if}
        </li>
      {/each}
    </ol>
    <footer>
      <div class={['time', { off: !at }]}>
        <button class="icon" aria-label={playing ? t('Pause') : time >= 1 ? t('Show this step again') : t('Play this step')} title={playing ? t('Pause') : time >= 1 ? t('Again') : t('Play')} onclick={() => play(!playing)}>
          <Icon name={playing ? 'pause' : time >= 1 ? 'again' : 'play'} />
        </button>
        <input
          type="range"
          min="0"
          max="1"
          step="0.001"
          aria-label={t('Progress of this step')}
          value={time}
          oninput={(e) => {
            play(false);
            bench?.seek((time = e.currentTarget.valueAsNumber));
          }}
        />
        <button class={['icon wide', { through }]} aria-pressed={through} onclick={all}>{t('Play all')}</button>
      </div>
      <div class="move">
        <button class="button" disabled={at === 0} onclick={() => go(at - 1)}>{t('Back')}</button>
        <span class="note">{at ? t('{0} of {1}', at, steps.length - 1) : ''}</span>
        {#if at < steps.length - 1}
          <button class="button main" onclick={() => go(at + 1)}>{at ? t('Next step') : t('Start')}</button>
        {:else}
          <button class="button main" onclick={() => dialog.close()}>{t('Done')}</button>
        {/if}
      </div>
    </footer>
  </section>
</dialog>

<style>
  dialog[open] {
    display: grid;
    grid-template-columns: 400px minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    width: 100vw;
    height: 100dvh;
    max-width: none;
    max-height: none;
    margin: 0;
    padding: 0;
    border: 0;
    background: var(--ground);
    color: var(--text);
    animation: in 260ms cubic-bezier(0.22, 1, 0.36, 1);
  }
  @keyframes in {
    from {
      opacity: 0;
      transform: translateY(14px);
    }
  }
  .view {
    position: relative;
    order: 2;
    min-width: 0;
    min-height: 0;
  }
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    touch-action: none;
  }
  .none {
    position: absolute;
    inset: auto 24px 50%;
    text-align: center;
    color: var(--soft);
  }
  .key {
    position: absolute;
    left: 16px;
    bottom: 16px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 14px;
    border-radius: 10px;
    background: var(--panel);
    font-weight: 550;
  }
  .key span {
    width: 18px;
    height: 4px;
    border-radius: 2px;
  }
  .plus {
    background: #e2513c;
  }
  .minus {
    margin-left: 8px;
    background: #5b8def;
  }
  section {
    display: flex;
    flex-direction: column;
    min-height: 0;
    padding: 16px;
    gap: 12px;
    background: var(--panel);
    box-shadow: var(--shadow);
    z-index: 1;
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  h2 {
    font-size: 22px;
    font-weight: 600;
    letter-spacing: -0.01em;
  }
  ol {
    flex: 1;
    min-height: 0;
    overflow: hidden auto;
    list-style: none;
    margin: 0 -8px;
    padding: 0;
    scrollbar-width: thin;
    scrollbar-color: var(--line) transparent;
  }
  li {
    border-radius: 12px;
    transition: background var(--quick);
  }
  li.now {
    background: var(--raised);
  }
  li button {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    min-height: 42px;
    padding: 0 10px;
    border-radius: 12px;
    text-align: left;
    color: var(--soft);
    transition: color var(--quick);
  }
  li button:hover,
  li.now button {
    color: var(--text);
  }
  li.now button {
    font-size: 16px;
    font-weight: 620;
  }
  .no {
    display: grid;
    place-items: center;
    flex: none;
    width: 26px;
    height: 26px;
    border-radius: 50%;
    background: var(--raised);
    font-size: 13px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .now .no {
    background: var(--key);
    color: var(--on-key);
  }
  .done .no {
    color: var(--good);
  }
  li p {
    padding: 0 14px 14px 48px;
    text-wrap: pretty;
  }
  footer {
    display: grid;
    gap: 10px;
  }
  .time,
  .move {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  /* Keeps its place, so that the buttons below stay put. */
  .off {
    visibility: hidden;
  }
  .time input {
    flex: 1;
    min-width: 0;
    accent-color: var(--key);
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
  .wide {
    padding: 0 12px;
    font-weight: 550;
  }
  .through {
    background: var(--raised);
    color: var(--key);
  }
  .move {
    justify-content: space-between;
  }
  .move .button {
    min-width: 112px;
    min-height: 44px;
  }
  @media (max-width: 819px) {
    dialog[open] {
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: minmax(0, 1fr) auto;
    }
    .view {
      order: 0;
    }
    section {
      padding: 12px 16px;
      gap: 6px;
      border-radius: 20px 20px 0 0;
    }
    /* Only the step at hand; its text always has the same room, so the picture stays still. */
    ol {
      flex: none;
      height: 156px;
    }
    li:not(.now) {
      display: none;
    }
    h2 {
      font-size: 18px;
    }
  }
</style>

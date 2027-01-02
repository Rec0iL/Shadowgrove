<script lang="ts">
  import { flip } from 'svelte/animate';
  import { slide } from 'svelte/transition';
  import { say, t } from '../lib/i18n.svelte';
  import { calm } from '../lib/scene';
  import { studio } from '../lib/state.svelte';
  import type { Part } from '../lib/types';
  import Choice from './Choice.svelte';
  import Icon from './Icon.svelte';
  import Slider from './Slider.svelte';
  import Toggle from './Toggle.svelte';

  let { onneeds }: { onneeds: () => void } = $props();
  const open = { duration: calm() ? 0 : 220 };

  const s = $derived(studio.spec);
  const change = (live: boolean) => studio.changed(live);
  const shade = $derived((studio.shade?.parts ?? []).filter((p) => p.group !== 'loose'));
  const base = $derived(studio.base?.parts ?? []);
  const grams = (l: Part[]) => Math.round(l.reduce((a, p) => a + p.grams, 0));
  const loose = $derived(studio.shade?.report?.loose ?? 0);
  let getting = $state('');

  async function get(name: string) {
    getting = name;
    await studio.download(name);
    getting = '';
  }
  function set(f: () => void) {
    f();
    studio.changed();
  }
</script>

{#snippet list(title: string, parts: Part[], what: string)}
  <section>
    <header>
      <h3>{title}</h3>
      <span class="note">{t('up to {0} g', grams(parts))}</span>
      <button class="button small" disabled={!!getting || !parts.length} onclick={() => get(what)}><Icon name="down" size={16} /> 3MF</button>
    </header>
    <ul>
      {#each parts as p (p.file)}
        <li animate:flip={{ duration: 220 }}>
          <span class="name">{say(p.name)}</span>
          <span class={['size', { bad: !p.fits }]}>
            {p.size.map((v) => v.toFixed(0)).join(' × ')} mm
          </span>
          <button class="icon" aria-label={t('Save {0} as STL', say(p.name))} title={t('Save as STL')} disabled={!!getting} onclick={() => get(p.file)}>
            <Icon name="down" size={18} />
          </button>
        </li>
      {/each}
    </ul>
  </section>
{/snippet}

<div class="all">
  <button class="button main" disabled={!!getting || loose > 0} onclick={() => get('bundle')}>
    <Icon name="down" />
    {getting === 'bundle' ? t('Packing…') : t('Download the whole lamp')}
  </button>
  <p class="note">
    {loose > 0
      ? t('Some bits of the shade would fall off. Turn bridges on first.')
      : t('A ZIP with 3MF and STL files, a shopping list, wiring and assembly steps. Your project is in it too: open it here to change the lamp later.')}
  </p>
  <button class="button" disabled={!studio.shade || !studio.base} onclick={onneeds}><Icon name="list" /> {t('What you need')}</button>
</div>

{@render list(t('Shade'), shade, 'shade')}
{@render list(t('Base'), base, 'base')}

<section>
  <h3>{t('Bridges and thin lines')}</h3>
  <Toggle label={t('Add bridges')} hint={t('Loose bits are tied to the rest.')} checked={s.bridges} onpick={(v) => set(() => (s.bridges = v))} />
  <Slider label={t('Widest bridge')} unit=" mm" step={0.1} min={0.4} max={6} bind:value={s.bridge_width} onchange={change} hint={t('A bridge starts as narrow as the thinnest line and only gets wider where a piece needs it.')} />
  {#if s.bridges}
    <div class="group" transition:slide={open}>
      <Toggle label={t('Extra bars for heavy pieces')} hint={t('Pieces that hold on to too little get more bars. Off: only loose bits are tied.')} checked={s.braces} onpick={(v) => set(() => (s.braces = v))} />
      {#if s.braces}
        <div transition:slide={open}>
          <Slider label={t('Must hold its own weight')} unit=" ×" min={1} max={60} bind:value={s.load} onchange={change} hint={t('A piece that holds less gets bars. Lower: fewer bars. Higher: it bears more knocks.')} />
        </div>
      {/if}
    </div>
  {/if}
  <Slider label={t('Thinnest line')} unit=" mm" step={0.1} min={0.4} max={2} bind:value={s.min_width} onchange={change} hint={t('Anything thinner in the picture is made this wide. Twice the nozzle is a good start.')} />
</section>

<section>
  <header>
    <h3>{t('Test print')}</h3>
    <button class="button small" disabled={!!getting} onclick={() => get('test')}><Icon name="down" size={16} /> STL</button>
  </header>
  <p class="note">{t('A small plate that shows what your printer needs. Signs on it say where to try the switch, a magnet and the LED. Then pick what fitted:')}</p>
  <Choice
    label={t('Holes with this many dots fit')}
    value={s.clearance}
    options={[
      { value: 0, label: '1' },
      { value: 0.1, label: '2' },
      { value: 0.2, label: '3' },
      { value: 0.3, label: '4' },
    ]}
    onpick={(v) => set(() => (s.clearance = v))}
  />
  <Choice
    label={t('Narrowest bar that came out clean, mm')}
    value={s.min_width}
    options={[0.4, 0.6, 0.8, 1, 1.4].map((v) => ({ value: v, label: `${v}` }))}
    onpick={(v) => set(() => ((s.min_width = v), (s.bridge_width = Math.max(s.bridge_width, v))))}
  />
</section>

<section>
  <h3>{t('Printer')}</h3>
  <div class="bed">
    {#each [t('Width'), t('Depth'), t('Height')] as name, i (i)}
      <label>
        {name}
        <input
          type="number"
          min="80"
          max="1000"
          value={s.bed[i]}
          onchange={(e) => {
            const v = e.currentTarget.valueAsNumber;
            if (Number.isFinite(v)) set(() => (s.bed[i] = Math.min(Math.max(v, 80), 1000)));
            e.currentTarget.value = String(s.bed[i]);
          }}
        />
      </label>
    {/each}
    <span class="note">mm</span>
  </div>
</section>

<style>
  section,
  .group,
  .all {
    display: grid;
    gap: 8px;
  }
  .all .button {
    min-height: 46px;
    font-size: 15px;
  }
  header {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  header .button {
    margin-left: auto;
  }
  h3 {
    font-size: 16px;
    font-weight: 620;
  }
  .small {
    min-height: 32px;
    font-size: 13px;
    padding: 0 10px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 38px;
    border-top: 1px solid var(--line);
  }
  .size {
    margin-left: auto;
    color: var(--soft);
    font-variant-numeric: tabular-nums;
  }
  .bad {
    color: var(--warn);
    font-weight: 600;
  }
  .icon {
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    border-radius: 9px;
    color: var(--soft);
    transition: background var(--quick), color var(--quick);
  }
  .icon:hover:not(:disabled) {
    background: var(--raised);
    color: var(--text);
  }
  .bed {
    display: flex;
    align-items: end;
    gap: 10px;
  }
  .bed label {
    flex: 1;
    min-width: 0;
    font-size: 13px;
    color: var(--soft);
  }
  .bed input {
    width: 100%;
    height: 38px;
    margin-top: 4px;
    padding: 0 10px;
    border: 1px solid var(--line);
    border-radius: 9px;
    background: var(--raised);
    color: var(--text);
  }
  .bed .note {
    padding-bottom: 9px;
  }
</style>

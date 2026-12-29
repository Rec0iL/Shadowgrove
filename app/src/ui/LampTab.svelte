<script lang="ts">
  import { slide } from 'svelte/transition';
  import { studio } from '../lib/state.svelte';
  import Choice from './Choice.svelte';
  import Slider from './Slider.svelte';
  import Toggle from './Toggle.svelte';

  const s = $derived(studio.spec);
  const change = (live: boolean) => studio.changed(live);
  const ceiling = $derived(s.mode === 'ceiling');
  const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const open = { duration: calm ? 0 : 220 };
  /** Head diameters usual for each hole. */
  const HEADS: Record<number, number> = { 12: 14, 16: 18, 19: 22, 22: 25 };
  const least = $derived(studio.base?.least_half ?? 48);
  const SHAPES = [
    { n: 4, label: 'Square' },
    { n: 0, label: 'Round' },
    { n: 3, label: '3 sides' },
    { n: 5, label: '5 sides' },
    { n: 6, label: '6 sides' },
    { n: 8, label: '8 sides' },
  ];
  const outline = (n: number) => {
    const k = n || 60;
    return Array.from({ length: k }, (_, i) => {
      const a = Math.PI / 2 - Math.PI / k + (i * 2 * Math.PI) / k;
      return `${(16 + 11 * Math.cos(a)).toFixed(2)},${((n === 3 ? 14 : 16) + 11 * Math.sin(a)).toFixed(2)}`;
    }).join(' ');
  };
  function set(f: () => void) {
    f();
    studio.changed();
  }
</script>

<Choice
  label="Where the picture appears"
  value={s.mode}
  options={[
    { value: 'wall', label: 'Wall', icon: 'wall' },
    { value: 'corner', label: 'Corner', icon: 'corner' },
    { value: 'ceiling', label: 'Ceiling', icon: 'ceiling' },
  ]}
  onpick={(m) => studio.setMode(m)}
/>

{#if s.mode === 'corner'}
  <div class="group" transition:slide={open}>
    <Choice
      label="The second wall is"
      value={s.corner_side}
      options={[
        { value: 'left', label: 'On the left' },
        { value: 'right', label: 'On the right' },
      ]}
      onpick={(v) => set(() => (s.corner_side = v))}
    />
    <Slider label="From the lamp to the second wall" unit=" cm" step={0.5} min={7} max={60} show={(v) => v / 10} read={(v) => v * 10} bind:value={s.corner} onchange={change} hint="Measured from the middle of the lamp. The picture runs on round the corner." />
  </div>
{:else if ceiling}
  <div class="group" transition:slide={open}>
    <Slider label="From the table to the ceiling" unit=" m" step={0.05} min={0.6} max={4} show={(v) => v / 1000} read={(v) => v * 1000} bind:value={s.ceiling} onchange={change} />
    <Slider label="Height of the shade" unit=" mm" min={80} max={220} bind:value={s.disc_height} onchange={change} hint="The picture is a flat disc that lies in the top of the shade." />
  </div>
{/if}

<fieldset>
  <legend>Shape</legend>
  <div class="shapes">
    {#each SHAPES as o (o.n)}
      <label class={{ on: s.sides === o.n }}>
        <input class="sr" type="radio" name="shape" checked={s.sides === o.n} onchange={() => set(() => (s.sides = o.n))} />
        <svg viewBox="0 0 32 32" aria-hidden="true"><polygon points={outline(o.n)} /><circle cx="16" cy="16" r="1.8" /></svg>
        {o.label}
      </label>
    {/each}
  </div>
</fieldset>

{#if s.sides !== 0 && !ceiling}
  <Toggle
    label="Print the shade in one piece"
    hint={s.hidden > 0 ? 'A hidden picture always needs this.' : 'Otherwise the sides print flat, without supports, and are glued.'}
    checked={s.one_piece || s.hidden > 0}
    onpick={(v) => set(() => (s.one_piece = v))}
  />
{/if}

{#if !ceiling}
  <Slider
    label="Hide the picture"
    unit=" %"
    min={0}
    max={100}
    show={(v) => v * 100}
    read={(v) => v / 100}
    bind:value={s.hidden}
    onchange={change}
    hint="Folds the shade into facets. Switched off, it looks abstract; the shadow stays exactly the same. Needs supports."
  />
{/if}

<section>
  <h3>Size</h3>
  <Slider label="Width of the shade" unit=" mm" min={Math.ceil(least) * 2} max={240} step={2} show={(v) => v * 2} read={(v) => v / 2} bind:value={() => Math.max(s.half, least), (v) => (s.half = v)} onchange={change} />
  <Slider
    label={ceiling ? 'Height of the light' : 'Light to wall'}
    unit=" mm"
    min={ceiling ? 45 : 60}
    max={ceiling ? Math.max(s.disc_height - 25, 50) : 220}
    bind:value={s.led_height}
    onchange={change}
    hint={ceiling ? 'Closer to the disc makes the picture larger.' : ''}
  />
  {#if s.mode === 'wall'}
    <Slider label="Tallest shade" unit=" %" min={60} max={95} show={(v) => v * 100} read={(v) => v / 100} bind:value={s.reach} onchange={change} hint="Of the light's height. Taller reaches further out, where the shadow gets softer." />
  {/if}
  <Slider label="Wall thickness" unit=" mm" step={0.1} min={0.8} max={4} bind:value={s.thickness} onchange={change} />
</section>

<section>
  <h3>Power</h3>
  <Choice
    label="Power"
    hidden
    value={s.power}
    options={[
      { value: 'battery', label: '2 × AA' },
      { value: 'usb_c', label: 'USB-C' },
    ]}
    onpick={(v) => set(() => (s.power = v))}
  />
  <p class="note">
    {s.power === 'battery'
      ? 'A bought battery holder goes in from behind. No cable on the wall.'
      : 'A small USB-C socket board at the bottom; the button moves to the side. The LED needs a resistor.'}
  </p>
</section>

<section>
  <h3>Push button</h3>
  <Choice
    label="Hole"
    hidden
    value={s.switch_hole}
    options={[12, 16, 19, 22].map((v) => ({ value: v, label: `${v} mm` }))}
    onpick={(v) => set(() => { s.switch_hole = v; s.switch_head = HEADS[v]; })}
  />
  <Slider label="Diameter of its head" unit=" mm" step={0.1} min={s.switch_hole + 0.5} max={s.switch_hole + 8} bind:value={s.switch_head} onchange={change} hint="Measure yours: the shade leaves an opening of this size." />
</section>

<section>
  <h3>Swappable shades</h3>
  <Toggle
    label="Hold the shade with magnets"
    hint="One base, many pictures: lift one shade off, put the next one on."
    checked={s.magnets}
    onpick={(v) => set(() => (s.magnets = v))}
  />
  {#if s.magnets}
    <div class="group" transition:slide={open}>
      <Slider label="Magnet diameter" unit=" mm" step={0.5} min={3} max={10} bind:value={s.magnet_d} onchange={change} />
      <Slider label="Magnet thickness" unit=" mm" step={0.1} min={1} max={2.4} bind:value={s.magnet_h} onchange={change} />
    </div>
  {/if}
</section>

<style>
  .group,
  section {
    display: grid;
    gap: 8px;
  }
  h3 {
    font-size: 16px;
    font-weight: 620;
  }
  fieldset {
    border: 0;
    margin: 0;
    padding: 0;
  }
  legend {
    padding: 0 0 6px;
  }
  .shapes {
    display: grid;
    grid-template-columns: repeat(6, 1fr);
    gap: 6px;
  }
  label:has(polygon) {
    display: grid;
    justify-items: center;
    gap: 2px;
    padding: 8px 0 6px;
    border-radius: 10px;
    font-size: 12px;
    color: var(--soft);
    background: var(--raised);
    cursor: pointer;
    transition: color var(--quick), background var(--quick);
  }
  svg {
    width: 34px;
    height: 34px;
    transition: transform var(--slide);
  }
  polygon {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linejoin: round;
  }
  circle {
    fill: currentColor;
  }
  label:hover {
    color: var(--text);
  }
  label:has(polygon):hover svg {
    transform: scale(1.1);
  }
  label.on {
    background: var(--key);
    color: var(--on-key);
  }
  label:has(polygon):has(:focus-visible) {
    outline: 2px solid var(--text);
    outline-offset: 1px;
  }
</style>

<script lang="ts" module>
  import type { Ink, PatternKind } from '../lib/types';

  /** Kept while other tabs are open. */
  let drawn: Partial<Record<PatternKind, Ink>> = {};
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import { engine } from '../lib/engine';
  import { paint } from '../lib/picture';
  import { isRing, studio } from '../lib/state.svelte';
  import { PATTERNS } from '../lib/types';
  import Choice from './Choice.svelte';
  import Icon from './Icon.svelte';
  import Slider from './Slider.svelte';
  import Toggle from './Toggle.svelte';

  let { onfit }: { onfit: () => void } = $props();

  const NAMES: Record<PatternKind, string> = {
    tree: 'Tree of life',
    mandala: 'Mandala',
    stars: 'Night sky',
    cells: 'Leaded glass',
    leaves: 'Leaves',
    skyline: 'Skyline',
    forest: 'Forest',
    mountains: 'Mountains',
  };

  let thumbs = $state.raw(drawn);
  let over = $state(false);
  let input: HTMLInputElement;

  const s = $derived(studio.spec);
  const src = $derived(studio.source);
  const ceiling = $derived(s.mode === 'ceiling');
  const change = (live: boolean) => studio.changed(live);

  onMount(async () => {
    for (const kind of PATTERNS) {
      drawn = { ...drawn, [kind]: drawn[kind] ?? (await engine.thumb({ kind, seed: 1, detail: 0.3 })) };
      thumbs = drawn;
    }
  });

  const draw = (ink: Ink) => (canvas: HTMLCanvasElement) => paint(canvas, ink, '#1d191f');

  /** A tall crop of a panorama says more than the whole strip. */
  function crop(ink: Ink): Ink {
    if (ink.w <= ink.h * 1.5) return ink;
    const w = Math.round(ink.h * 1.35);
    const data = new Uint8Array(w * ink.h);
    for (let y = 0; y < ink.h; y++) data.set(ink.data.subarray(y * ink.w + 900, y * ink.w + 900 + w), y * w);
    return { w, h: ink.h, data, round: 0 };
  }

  function take(files: FileList | null | undefined) {
    if (files?.[0]) void studio.open(files[0]);
  }
</script>

<button
  class={['drop', { over }]}
  onclick={() => input.click()}
  ondragover={(e) => {
    e.preventDefault();
    over = true;
  }}
  ondragleave={() => (over = false)}
  ondrop={(e) => {
    e.preventDefault();
    e.stopPropagation();
    over = false;
    take(e.dataTransfer?.files);
  }}
>
  {#if src.type === 'image' && studio.ink}
    <canvas width="120" height="120" {@attach draw(studio.ink)}></canvas>
    <span><b>{src.name}</b><small class="note">Click to choose another picture</small></span>
  {:else}
    <Icon name="upload" size={24} />
    <span><b>Use your own picture</b><small class="note">SVG, PNG or JPG. Dark areas become shadow.</small></span>
  {/if}
</button>
<input
  bind:this={input}
  type="file"
  accept=".svg,.png,.jpg,.jpeg,.webp,image/*"
  hidden
  onchange={(e) => {
    take(e.currentTarget.files);
    e.currentTarget.value = '';
  }}
/>

{#if src.type === 'image' && studio.ink?.uneven}
  <Toggle
    label="Make it perfectly even"
    hint="This picture repeats round its middle. Small flaws in the drawing are evened out, so the bridges come out even too."
    checked={!src.as_drawn}
    onpick={(v) => studio.setSource({ ...src, as_drawn: !v })}
  />
{/if}

<fieldset>
  <legend>Or draw one</legend>
  <div class="kinds">
    {#each PATTERNS as kind (kind)}
      <label class={{ on: src.type === 'pattern' && src.kind === kind }}>
        <input
          class="sr"
          type="radio"
          name="pattern"
          checked={src.type === 'pattern' && src.kind === kind}
          onchange={() => studio.setSource({ type: 'pattern', kind, seed: 1, detail: 0.4 })}
        />
        <span class="thumb">
          {#if thumbs[kind]}<canvas width="140" height="104" {@attach draw(crop(thumbs[kind]))}></canvas>{/if}
        </span>
        {NAMES[kind]}
      </label>
    {/each}
  </div>
</fieldset>

{#if src.type === 'pattern'}
  <div class="with">
    <Slider
      label="Detail"
      min={0}
      max={100}
      unit=" %"
      show={(v) => v * 100}
      read={(v) => v / 100}
      onchange={() => {}}
      bind:value={() => (studio.source.type === 'pattern' ? studio.source.detail : 0), (v) => {
        if (studio.source.type === 'pattern') void studio.setSource({ ...studio.source, detail: v });
      }}
    />
    <button
      class="button dice"
      onclick={() => src.type === 'pattern' && studio.setSource({ ...src, seed: (src.seed % 99999) + 1 })}
    >
      <Icon name="dice" /> Another one
    </button>
  </div>
{/if}

<Choice
  label="Arrangement"
  value={s.placement.layout}
  options={[
    { value: 'flat', label: 'One picture' },
    { value: 'ring', label: 'Ring round the lamp' },
  ]}
  onpick={(v) => {
    s.placement.layout = v;
    studio.changed();
  }}
/>
<Toggle
  label="Swap light and dark"
  checked={s.placement.invert}
  onpick={(v) => {
    s.placement.invert = v;
    studio.changed();
  }}
/>
<Toggle
  label="Darken around the picture"
  hint="Everything outside the picture becomes shadow. The shade goes on up past the light."
  checked={s.placement.surround}
  onpick={(v) => {
    s.placement.surround = v;
    studio.changed();
  }}
/>
{#if !ceiling && !s.placement.surround}
  <Toggle
    label="Black out the rest"
    hint="The shade goes on up past the light, so light only leaves through the picture. Posts in the corners, two bridges wide, hold the upper part; you see them as lines on the wall."
    checked={s.blackout}
    onpick={(v) => {
      s.blackout = v;
      studio.changed();
    }}
  />
{/if}
{#if src.type === 'image'}
  <Slider label="Shadow starts at" unit=" %" min={5} max={95} show={(v) => v * 100} read={(v) => v / 100} bind:value={s.placement.threshold} onchange={change} />
  <Slider label="Smooth the outline" min={0} max={20} bind:value={s.placement.smooth} onchange={change} />
{/if}

<section>
  <header>
    <h3>{s.placement.layout === 'ring' ? 'Ring' : 'Place on the ' + (ceiling ? 'ceiling' : 'wall')}</h3>
    <button class="button small" onclick={onfit}><Icon name="fit" size={16} /> Fit to lamp</button>
  </header>
  {#if s.placement.layout === 'ring'}
    <Slider label="Height of the ring" unit=" cm" min={ceiling ? 20 : 5} max={ceiling ? 160 : 60} show={(v) => v / 10} read={(v) => v * 10} bind:value={s.placement.ring_height} onchange={change} />
    <Slider label="Repeats" min={1} max={8} bind:value={s.placement.ring_repeat} onchange={change} />
    <Slider label="Turn" unit="°" min={-180} max={180} bind:value={s.placement.rotation} onchange={change} />
  {:else}
    <p class="note">Drag it, or pull its corners and the round handle.</p>
    <Toggle
      label="Snap into place"
      hint="To the lamp's middle, and to straight or 45° when you turn it. A line shows what it caught. Alt does the opposite while you hold it."
      checked={studio.snap}
      onpick={(v) => studio.setSnap(v)}
    />
    <Slider label="Width" unit=" cm" min={ceiling ? 40 : 15} max={ceiling ? 500 : 150} show={(v) => v / 10} read={(v) => v * 10} bind:value={s.placement.width} onchange={change} />
    <Slider label="Sideways" unit=" cm" step={0.5} min={ceiling ? -150 : -50} max={ceiling ? 150 : 50} show={(v) => v / 10} read={(v) => v * 10} bind:value={s.placement.x} onchange={change} />
    <Slider label="Up and down" unit=" cm" step={0.5} min={ceiling ? -150 : -50} max={ceiling ? 150 : 50} show={(v) => v / 10} read={(v) => v * 10} bind:value={s.placement.y} onchange={change} />
    <Slider label="Turn" unit="°" min={-180} max={180} bind:value={s.placement.rotation} onchange={change} />
  {/if}
  {#if src.type === 'pattern' && isRing(src.kind) && s.mode === 'wall' && s.sides !== 0}
    <p class="note">A ring looks best on a round shade.</p>
  {/if}
</section>

<style>
  .drop {
    display: flex;
    align-items: center;
    gap: 14px;
    text-align: left;
    padding: 14px;
    border: 1.5px dashed var(--line);
    border-radius: var(--r);
    transition: border-color var(--quick), background var(--quick);
  }
  .drop:hover,
  .drop.over {
    border-color: var(--key);
    background: var(--raised);
  }
  .drop b {
    display: block;
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  .drop canvas {
    width: 60px;
    height: 60px;
    border-radius: 8px;
    background: radial-gradient(circle at 50% 60%, #fff0c2, #f0a04b 95%);
    padding: 4px;
  }
  small {
    display: block;
  }
  fieldset {
    border: 0;
    margin: 0;
    padding: 0;
  }
  legend {
    padding: 0 0 8px;
  }
  .kinds {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 10px 8px;
  }
  label {
    font-size: 12px;
    text-align: center;
    color: var(--soft);
    cursor: pointer;
    transition: color var(--quick);
  }
  label.on,
  label:hover {
    color: var(--text);
  }
  .thumb {
    display: block;
    height: 62px;
    margin-bottom: 4px;
    border-radius: 10px;
    background: radial-gradient(circle at 50% 60%, #fff0c2, #f0a04b 95%);
    box-shadow: 0 0 0 0 var(--key);
    overflow: hidden;
    transition: box-shadow var(--quick);
  }
  .thumb canvas {
    width: 100%;
    height: 100%;
    padding: 4px;
    animation: arrive 420ms cubic-bezier(0.22, 1, 0.36, 1);
    transition: transform var(--slide);
    object-fit: contain;
  }
  label:hover canvas {
    transform: scale(1.08);
  }
  .on .thumb {
    box-shadow: 0 0 0 2px var(--key);
  }
  label:has(:focus-visible) .thumb {
    box-shadow: 0 0 0 2px var(--panel), 0 0 0 4px var(--key);
  }
  @keyframes arrive {
    from {
      opacity: 0;
      transform: scale(0.85);
    }
  }
  .with {
    display: grid;
    grid-template-columns: 1fr auto;
    align-items: center;
    gap: 16px;
  }
  .dice :global(svg) {
    transition: transform var(--slide);
  }
  .dice:active :global(svg) {
    transform: rotate(140deg);
  }
  section {
    display: grid;
    gap: 6px;
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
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
</style>

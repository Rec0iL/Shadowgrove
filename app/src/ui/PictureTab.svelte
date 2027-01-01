<script lang="ts" module>
  import type { Ink, PatternKind } from '../lib/types';

  /** Kept while other tabs are open. */
  let drawn: Partial<Record<PatternKind, Ink>> = {};
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import { engine } from '../lib/engine';
  import { t } from '../lib/i18n.svelte';
  import { patternNames } from '../lib/names';
  import { letters, paint } from '../lib/picture';
  import { isRing, studio } from '../lib/state.svelte';
  import { FONTS, PATTERNS, type Font } from '../lib/types';
  import Blend from './Blend.svelte';
  import Choice from './Choice.svelte';
  import Icon from './Icon.svelte';
  import Pictures from './Pictures.svelte';
  import Slider from './Slider.svelte';
  import Toggle from './Toggle.svelte';

  let { onfit }: { onfit: () => void } = $props();

  const NAMES = $derived(patternNames());

  let thumbs = $state.raw(drawn);
  let over = $state(false);
  let input: HTMLInputElement;

  const s = $derived(studio.spec);
  const src = $derived(studio.source);
  const ceiling = $derived(s.mode === 'ceiling');
  const change = (live: boolean) => studio.changed(live);

  onMount(async () => {
    for (const kind of PATTERNS) {
      drawn = { ...drawn, [kind]: drawn[kind] ?? (await engine.pattern({ kind, seed: 1, detail: 0.3 })) };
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

  const FONT_NAMES: Record<Font, string> = $derived({ plain: t('Simple'), round: t('Round'), script: t('Handwritten'), serif: t('Elegant'), stencil: t('Stencil') });
  const lowest = $derived(studio.below === 0);

  let fontInput = $state<HTMLInputElement>();
  let installed = $state.raw<Awaited<ReturnType<typeof queryLocalFonts>>>([]);
  /** The browser asks the user first. Every family once, in its plain style if it has one. */
  async function askInstalled() {
    const found = await queryLocalFonts().catch(() => []);
    const one = new Map<string, (typeof found)[number]>();
    for (const f of found) if (!one.has(f.family) || /^(regular|book|normal|roman)$/i.test(f.style)) one.set(f.family, f);
    installed = [...one.values()].sort((a, b) => a.family.localeCompare(b.family));
    if (!installed.length) studio.fail(new Error('The browser does not show its fonts to this page. Choose a font file instead.'));
  }

  /** Locked, the two switch together and stay to each other as they are. */
  function tone(what: 'invert' | 'surround') {
    const p = s.placement;
    p[what] = !p[what];
    if (studio.linked && lowest) {
      const other = what === 'invert' ? 'surround' : 'invert';
      p[other] = !p[other];
    }
    studio.changed();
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
    // The page clears its own sign that something is being dropped, and leaves the file to this.
    over = false;
    take(e.dataTransfer?.files);
  }}
>
  {#if src.type === 'image' && studio.ink}
    <canvas width="120" height="120" {@attach draw(studio.ink)}></canvas>
    <span><b>{src.name}</b><small class="note">{t('Click to choose another picture')}</small></span>
  {:else}
    <Icon name="upload" size={24} />
    <span><b>{t('Use your own picture')}</b><small class="note">{t('SVG, PNG or JPG. Dark areas become shadow.')}</small></span>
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

{#if src.type === 'text'}
  <div class="text">
    <label for="words">{t('Your text')}</label>
    <!-- An empty field is no picture: the last text stays until something is typed again. -->
    <textarea
      id="words"
      rows="2"
      maxlength="200"
      spellcheck="false"
      value={src.text}
      oninput={(e) => {
        const text = e.currentTarget.value;
        if (text.trim() && studio.source.type === 'text') void studio.setSource({ ...studio.source, text });
      }}
    ></textarea>
    <fieldset class="fonts">
      <legend class="sr">{t('Font')}</legend>
      {#each FONTS as font (font)}
        <label class={{ on: !src.own && src.font === font }} title={FONT_NAMES[font]}>
          <input class="sr" type="radio" name="font" checked={!src.own && src.font === font} aria-label={FONT_NAMES[font]} onchange={() => studio.setSource({ type: 'text', text: src.text, font })} />
          <span style:font={letters(font, 21)}>Ag</span>
        </label>
      {/each}
      {#each studio.fonts as { family, name, url } (family)}
        <label class={{ on: src.own?.url === url }} title={name}>
          <input class="sr" type="radio" name="font" checked={src.own?.url === url} aria-label={name} onchange={() => studio.setSource({ ...src, own: { name, url } })} />
          <span style:font={letters('plain', 21, family)}>Ag</span>
        </label>
      {/each}
    </fieldset>
    <button class="button" onclick={() => fontInput?.click()}><Icon name="plus" size={18} /> {t('Your own font file')}</button>
    <input
      bind:this={fontInput}
      type="file"
      accept=".ttf,.otf,.woff,.woff2"
      hidden
      onchange={(e) => {
        const file = e.currentTarget.files?.[0];
        if (file) void studio.useFont(file, file.name.replace(/\.\w+$/, ''));
        e.currentTarget.value = '';
      }}
    />
    {#if installed.length}
      <select
        aria-label={t('Fonts on this computer')}
        onchange={async (e) => {
          const f = installed[+e.currentTarget.value];
          if (f) await studio.useFont(await f.blob(), f.family);
        }}
      >
        <option value="">{t('Fonts on this computer')}</option>
        {#each installed as f, i (f.family)}<option value={i}>{f.family}</option>{/each}
      </select>
    {:else if 'queryLocalFonts' in window}
      <button class="button" onclick={askInstalled}><Icon name="letters" size={18} /> {t('Fonts on this computer')}</button>
    {/if}
  </div>
{:else}
  <button class="button" onclick={() => studio.setSource({ type: 'text', text: t('Hello'), font: 'plain' })}><Icon name="letters" /> {t('Write a name or a text')}</button>
{/if}

{#if src.type === 'image' && studio.ink?.uneven}
  <Toggle
    label={t('Make it perfectly even')}
    hint={t('This picture repeats round its middle. Small flaws in the drawing are evened out, so the bridges come out even too.')}
    checked={!src.as_drawn}
    onpick={(v) => studio.setSource({ ...src, as_drawn: !v })}
  />
{/if}

<fieldset>
  <legend>{t('Or draw one')}</legend>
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
      label={t('Detail')}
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
      <Icon name="dice" /> {t('Another one')}
    </button>
  </div>
{/if}

<Pictures />

<Choice
  label={t('Arrangement')}
  value={s.placement.layout}
  options={[
    { value: 'flat', label: t('One picture') },
    { value: 'ring', label: t('Ring round the lamp') },
  ]}
  onpick={(v) => {
    s.placement.layout = v;
    studio.changed();
  }}
/>
<div class="pair">
  <Toggle label={t('Swap light and dark')} checked={s.placement.invert} onpick={() => tone('invert')} />
  {#if lowest}
    <button
      class={['link', { on: studio.linked }]}
      aria-pressed={studio.linked}
      aria-label={t('Switch both together')}
      title={studio.linked ? t('Both switch together. Click to switch them one by one.') : t('Each switches on its own. Click to switch both together.')}
      onclick={() => studio.setLinked(!studio.linked)}><Icon name={studio.linked ? 'lock' : 'unlock'} size={18} /></button>
  {/if}
  <Toggle
    label={t('Darken around the picture')}
    hint={t('Everything outside the picture becomes shadow. The shade goes on up past the light.')}
    checked={studio.layers[0].placement.surround}
    onpick={() => (lowest ? tone('surround') : studio.darken())}
  />
</div>
{#if !lowest}
  <Blend
    value={s.placement.joins}
    onpick={(v) => {
      s.placement.joins = v;
      studio.changed();
    }}
  />
{/if}
{#if !ceiling && !studio.layers[0].placement.surround}
  <Toggle
    label={t('Black out the rest')}
    hint={t('The shade goes on up past the light, so light only leaves through the picture. Posts in the corners, two bridges wide, hold the upper part; you see them as lines on the wall.')}
    checked={s.blackout}
    onpick={(v) => {
      s.blackout = v;
      studio.changed();
    }}
  />
{/if}
{#if src.type === 'image'}
  <Slider label={t('Shadow starts at')} unit=" %" min={5} max={95} show={(v) => v * 100} read={(v) => v / 100} bind:value={s.placement.threshold} onchange={change} />
  <Slider label={t('Smooth the outline')} min={0} max={20} bind:value={s.placement.smooth} onchange={change} />
{/if}

<section>
  <header>
    <h3>{s.placement.layout === 'ring' ? t('Ring') : ceiling ? t('Place on the ceiling') : t('Place on the wall')}</h3>
    <button class="button small" onclick={onfit}><Icon name="fit" size={16} /> {t('Fit to lamp')}</button>
  </header>
  {#if s.placement.layout === 'ring'}
    <Slider label={t('Height of the ring')} unit=" cm" min={ceiling ? 20 : 5} max={ceiling ? 160 : 60} show={(v) => v / 10} read={(v) => v * 10} bind:value={s.placement.ring_height} onchange={change} />
    <Slider label={t('Repeats')} min={1} max={8} bind:value={s.placement.ring_repeat} onchange={change} />
    <Slider label={t('Turn')} unit="°" min={-180} max={180} bind:value={s.placement.rotation} onchange={change} />
  {:else}
    <p class="note">{t('Drag it, or pull its corners and the round handle.')}</p>
    <Toggle
      label={t('Snap into place')}
      hint={t('To the lamp\'s middle, and to straight or 45° when you turn it. A line shows what it caught. Alt does the opposite while you hold it.')}
      checked={studio.snap}
      onpick={(v) => studio.setSnap(v)}
    />
    <Slider label={t('Width')} unit=" cm" min={ceiling ? 40 : 15} max={ceiling ? 500 : 150} show={(v) => v / 10} read={(v) => v * 10} bind:value={s.placement.width} onchange={change} />
    <Slider label={t('Sideways')} unit=" cm" step={0.5} min={ceiling ? -150 : -50} max={ceiling ? 150 : 50} show={(v) => v / 10} read={(v) => v * 10} bind:value={s.placement.x} onchange={change} />
    <Slider label={t('Up and down')} unit=" cm" step={0.5} min={ceiling ? -150 : -50} max={ceiling ? 150 : 50} show={(v) => v / 10} read={(v) => v * 10} bind:value={s.placement.y} onchange={change} />
    <Slider label={t('Turn')} unit="°" min={-180} max={180} bind:value={s.placement.rotation} onchange={change} />
  {/if}
  {#if src.type === 'pattern' && isRing(src.kind) && s.mode === 'wall' && s.sides !== 0}
    <p class="note">{t('A ring looks best on a round shade.')}</p>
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
  .text {
    display: grid;
    gap: 8px;
  }
  .text > label {
    font-size: inherit;
    text-align: left;
    color: inherit;
  }
  textarea {
    width: 100%;
    min-height: 62px;
    padding: 10px 12px;
    resize: vertical;
    font: inherit;
    font-size: 16px;
    color: var(--text);
    background: var(--raised);
    border: 1px solid var(--line);
    border-radius: 10px;
  }
  select {
    width: 100%;
    min-height: 44px;
    padding: 0 12px;
    font: inherit;
    color: var(--text);
    background: var(--raised);
    border: 1px solid var(--line);
    border-radius: 10px;
  }
  .fonts {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 6px;
  }
  .fonts label {
    display: grid;
    place-items: center;
    height: 44px;
    border-radius: 10px;
    background: var(--raised);
  }
  .fonts label.on {
    background: var(--key);
    color: var(--on-key);
  }
  .fonts label:has(:focus-visible) {
    outline: 2px solid var(--text);
    outline-offset: 1px;
  }
  /* The lock sits between the two switches it ties together. */
  .pair {
    display: grid;
    gap: 2px;
  }
  .link {
    position: relative;
    justify-self: end;
    display: grid;
    place-items: center;
    width: 42px;
    height: 32px;
    color: var(--soft);
    transition: color var(--quick);
  }
  .link::before,
  .link::after {
    content: '';
    position: absolute;
    width: 1.6px;
    height: 7px;
    background: currentColor;
    opacity: 0;
    transition: opacity var(--quick);
  }
  .link::before {
    top: -1px;
  }
  .link::after {
    bottom: -1px;
  }
  .link.on {
    color: var(--key);
  }
  .link.on::before,
  .link.on::after {
    opacity: 1;
  }
  .link:hover {
    color: var(--text);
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

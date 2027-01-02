<script lang="ts">
  import { slide } from 'svelte/transition';
  import { t } from '../lib/i18n.svelte';
  import { even, leastOf, tabRoom } from '../lib/live';
  import { calm } from '../lib/scene';
  import { studio } from '../lib/state.svelte';
  import Choice from './Choice.svelte';
  import Icon from './Icon.svelte';
  import Lock from './Lock.svelte';
  import Slider from './Slider.svelte';
  import Socket from './Socket.svelte';
  import Toggle from './Toggle.svelte';

  let { onwall }: { onwall: () => void } = $props();

  const s = $derived(studio.spec);
  const change = (live: boolean) => studio.changed(live);
  const ceiling = $derived(s.mode === 'ceiling');
  const open = { duration: calm() ? 0 : 220 };
  /** Head diameters usual for each hole. */
  const HEADS: Record<number, number> = { 6: 10, 12: 14, 16: 18, 19: 22, 22: 25 };
  const half = $derived(Math.max(s.half, leastOf(studio.base, s)));
  const room = $derived(tabRoom(s, half));
  /** Width and height from the front, in mm; `one` is what 1 mm of `half` gives the regular shape. */
  const one = $derived(even(s));
  const size = $derived([half * one[0], half * s.tall * one[1]]);
  /** Width and height each on their own. A shape that is stretched already must have been. */
  let free = $state(false);
  const locked = $derived(s.tall === 1 && !free);
  const LARGEST = 120;
  /** Least and most for the width (0) and the height (1). */
  const range = (k: 0 | 1) => {
    if (locked) return { min: Math.ceil(leastOf(studio.base, s) * one[k]), max: Math.floor(LARGEST * one[k]) };
    // Up to twice as long as the other way, as in the engine (spec.rs, MOST and STRETCH). What fits in it only the engine knows.
    const other = k ? half : half * s.tall;
    const least = Math.max(Math.min(studio.base?.ranges[k][0] ?? Infinity, size[k]), (other / 2) * one[k]);
    return { min: Math.ceil(least), max: Math.floor(Math.max(Math.min(other * 2, 140) * one[k], size[k])) };
  };
  function resize(k: 0 | 1, mm: number) {
    const to = mm / one[k];
    if (locked) s.half = to;
    else if (k) [s.half, s.tall] = [half, to / half];
    else [s.half, s.tall] = [to, (half * s.tall) / to];
  }
  function lock() {
    free = locked;
    if (!free && s.tall !== 1) set(() => ([s.half, s.tall] = [half, 1]));
  }
  /** The narrowest a clear tube may be inside (spec.rs, bore). */
  const STAR_BORE = 23;
  const bore = $derived(s.led_kind === 'star' ? STAR_BORE : s.led_d + 5);
  const SHAPES = $derived([
    { n: 4, label: t('Square') },
    { n: 4, pointed: true, label: t('Diamond') },
    { n: 0, label: t('Round') },
    { n: 3, label: t('3 sides') },
    { n: 5, label: t('5 sides') },
    { n: 6, label: t('6 sides') },
    { n: 8, label: t('8 sides') },
  ]);
  const is = (n: number, pointed: boolean) => s.sides === n && s.pointed === pointed;
  const outline = (n: number, pointed: boolean) => {
    const k = n || 60;
    return Array.from({ length: k }, (_, i) => {
      const a = Math.PI / 2 - (pointed ? 0 : Math.PI / k) + (i * 2 * Math.PI) / k;
      return `${(16 + 11 * Math.cos(a)).toFixed(2)},${((n === 3 ? 14 : 16) + 11 * Math.sin(a)).toFixed(2)}`;
    }).join(' ');
  };
  function set(f: () => void) {
    f();
    studio.changed();
  }
</script>

<Choice
  label={t('Where the picture appears')}
  value={s.mode}
  options={[
    { value: 'wall', label: t('Wall'), icon: 'wall' },
    { value: 'corner', label: t('Corner'), icon: 'corner' },
    { value: 'ceiling', label: t('Ceiling'), icon: 'ceiling' },
  ]}
  onpick={(m) => studio.setMode(m)}
/>

{#if s.mode === 'wall'}
  <button class="button" onclick={onwall}><Icon name="photo" /> {t('See it on your own wall')}</button>
{/if}

{#if s.mode === 'corner'}
  <p class="note" transition:slide={open}>{t('The lamp is folded into the corner. The light looks back into it, and the shade throws the picture over both walls.')}</p>
  <Slider label={t('You look from')} unit=" m" step={0.1} min={0.5} max={6} show={(v) => v / 1000} read={(v) => v * 1000} bind:value={s.viewer} onchange={change} hint={t('The picture is bent to look right from here, straight in front of the corner. Front shows that view.')} />
{:else if ceiling}
  <div class="group" transition:slide={open}>
    <Slider label={t('From the table to the ceiling')} unit=" m" step={0.05} min={0.6} max={4} show={(v) => v / 1000} read={(v) => v * 1000} bind:value={s.ceiling} onchange={change} />
    <Slider label={t('Height of the shade')} unit=" mm" min={80} max={220} bind:value={s.disc_height} onchange={change} hint={t('The picture is a flat disc that lies in the top of the shade.')} />
  </div>
{/if}

<fieldset>
  <legend>{t('Shape')}</legend>
  <div class="shapes">
    {#each SHAPES as { pointed = false, ...o } (o.label)}
      <label class={{ on: is(o.n, pointed) }}>
        <input class="sr" type="radio" name="shape" checked={is(o.n, pointed)} onchange={() => set(() => ([s.sides, s.pointed] = [o.n, pointed]))} />
        <svg viewBox="0 0 32 32" aria-hidden="true"><polygon points={outline(o.n, pointed)} /><circle cx="16" cy="16" r="1.8" /></svg>
        {o.label}
      </label>
    {/each}
  </div>
</fieldset>
{#if s.mode === 'corner' && s.sides === 0}
  <p class="note" transition:slide={open}>{t('A round shade comes in two halves.')} {t('Print them with adaptive layer height.')} {t('Supports help with complex pictures.')}</p>
{/if}

{#if s.sides !== 0 && s.mode === 'wall'}
  <Toggle
    label={t('Print the shade in one piece')}
    hint={s.hidden > 0 ? t('A hidden picture always needs this.') : t('Otherwise the sides print flat, without supports, and are glued.')}
    checked={s.one_piece || s.hidden > 0}
    onpick={(v) => set(() => (s.one_piece = v))}
  />
{/if}
{#if s.sides !== 0 && (s.mode === 'corner' || (s.mode === 'wall' && !s.one_piece && s.hidden === 0))}
  <Toggle
    label={t('Number the sides')}
    hint={t('A small number on the inside of each side, low down where the base hides it. So you know which goes where.')}
    checked={s.side_numbers}
    onpick={(v) => set(() => (s.side_numbers = v))}
  />
{/if}

{#if s.mode === 'wall'}
  <Slider
    label={t('Hide the picture')}
    unit=" %"
    min={0}
    max={100}
    show={(v) => v * 100}
    read={(v) => v / 100}
    bind:value={s.hidden}
    onchange={change}
    hint={t('Folds the shade into facets. Switched off, it looks abstract; the shadow stays exactly the same. Needs supports.')}
  />
{/if}

<section>
  <h3>{t('Size')}</h3>
  <div class="pair">
    <Slider label={t('Width of the shade')} unit=" mm" {...range(0)} bind:value={() => size[0], (v) => resize(0, v)} onchange={change} />
    <Lock
      label={t('Width and height go together')}
      on={locked}
      title={locked ? t('The shape stays regular. Click to set width and height one by one.') : t('Width and height are set one by one. Click for the regular shape.')}
      onclick={lock}
    />
    <Slider label={ceiling ? t('Depth of the shade') : t('Height of the shade')} unit=" mm" {...range(1)} bind:value={() => size[1], (v) => resize(1, v)} onchange={change} />
  </div>
  <Slider
    label={ceiling ? t('Height of the light') : s.mode === 'corner' ? t('Light to corner') : t('Light to wall')}
    unit=" mm"
    min={ceiling ? 45 : 60}
    max={ceiling ? Math.max(s.disc_height - 25, 50) : 220}
    bind:value={s.led_height}
    onchange={change}
    hint={ceiling ? t('Closer to the disc makes the picture larger.') : s.mode === 'corner' ? t('Further out lights more of both walls.') : ''}
  />
  {#if !ceiling}
    <Slider label={t('Tallest shade')} unit=" %" min={60} max={95} show={(v) => v * 100} read={(v) => v / 100} bind:value={s.reach} onchange={change} hint={t('Of the light\'s height. Taller reaches further out, where the shadow gets softer.')} />
  {/if}
  <Slider label={t('Wall thickness')} unit=" mm" step={0.1} min={0.8} max={4} bind:value={s.thickness} onchange={change} />
</section>

{#if !ceiling && studio.flat}
  <section>
    <h3>{t('Picture on the cover')}</h3>
    <Choice
      label={t('Picture on the cover')}
      hidden
      value={s.cover_picture}
      options={[
        { value: 'none', label: t('Plain') },
        { value: 'inlay', label: t('Two colours') },
        { value: 'glued', label: t('Glued on') },
      ]}
      onpick={(v) => set(() => (s.cover_picture = v))}
    />
    <p class="note">
      {s.cover_picture === 'none'
        ? t('The lamp hides the middle of the shadow. The cover can show that part instead.')
        : s.cover_picture === 'inlay'
          ? t('Printed into the cover with a second filament. In the 3MF file, cover and picture are one object with two parts.')
          : t('For one filament at a time: the pieces are printed on their own and glued into shallow pockets in the cover.')}
      {#if s.cover_picture !== 'none' && s.magnets}{t('Another picture then needs another cover.')}{/if}
    </p>
    {#if s.cover_picture === 'inlay'}
      <div class="group" transition:slide={open}>
        <Slider label={t('How deep the picture goes')} unit=" mm" step={0.2} min={0.6} max={3.2} bind:value={s.cover_depth} onchange={change} hint={t('0.6 mm does for a dense filament. One that lets light through needs more, and glow filament shines longer the deeper it goes. 3.2 mm is right through the cover.')} />
        <Toggle
          label={t('Picture on the light holder\'s cap too')}
          hint={t('The cap in the middle of the cover gets its part of the picture, in two colours as well.')}
          checked={s.cap_picture}
          onpick={(v) => set(() => (s.cap_picture = v))}
        />
      </div>
    {/if}
  </section>
{/if}

<section>
  <h3>LED</h3>
  <Choice
    label={t('LED')}
    hidden
    value={s.led_kind}
    options={[
      { value: 'hat', label: t('5 mm LED') },
      { value: 'star', label: t('1 W star') },
    ]}
    onpick={(v) => set(() => {
      s.led_kind = v;
      s.led_spot = v === 'star' ? 1 : 1.6;
      if (v === 'star' && s.tube_inner < STAR_BORE) [s.tube_outer, s.tube_inner] = [30, 26];
    })}
  />
  <p class="note">
    {s.led_kind === 'star'
      ? t('A 1 W LED on a star-shaped board, 20 mm wide, with its own resistor (6R8). Brighter and with a smaller spot. It runs far below its full power here, so it stays cool in its printed holder.')
      : t('A wide-angle "straw hat" LED with two legs.')}
  </p>
</section>

{#if !ceiling}
  <section>
    <h3>{t('Light holder')}</h3>
    <Toggle
      label={t('Hold the light in a clear tube')}
      hint={t('A bought piece of acrylic or similar tube takes the place of the two printed arms, so they throw no stripes into the shadow.')}
      checked={s.clear_tube}
      onpick={(v) => set(() => (s.clear_tube = v))}
    />
    {#if s.clear_tube}
      <div class="group" transition:slide={open}>
        <Slider label={t('Outside diameter')} unit=" mm" step={0.5} min={bore + 1} max={30} bind:value={() => s.tube_outer, (v) => { s.tube_outer = v; s.tube_inner = Math.min(s.tube_inner, v - 1); }} onchange={change} />
        <Slider label={t('Inside diameter')} unit=" mm" step={0.5} min={bore} max={s.tube_outer - 1} bind:value={s.tube_inner} onchange={change} />
        <Slider label={t('Length')} unit=" mm" min={15} max={150} bind:value={s.tube_length} onchange={change} hint={t('5 mm at each end sit in printed holders. Longer keeps the foot further away from the light.')} />
      </div>
    {/if}
  </section>
{/if}

<section>
  <h3>{t('Sharpness')}</h3>
  <Slider label={t('Glowing spot in the LED')} unit=" mm" step={0.1} min={0.3} max={3} bind:value={s.led_spot} onchange={change} hint={t('The yellow spot you see in the LED when it is off. The smaller it is, the sharper the shadow: buy a clear LED, not a frosted one. This only changes the preview. A wider shade or a smaller picture sharpens it too.')} />
</section>

<section>
  <h3>{t('Power')}</h3>
  <Choice
    label={t('Power')}
    hidden
    value={s.power === 'battery' && s.led_kind === 'star' ? s.cells : s.power}
    options={s.led_kind === 'star'
      ? [
          { value: 'aaa', label: '3 × AAA' },
          { value: 'aa', label: '3 × AA' },
          { value: 'usb_c', label: 'USB-C' },
        ]
      : [
          { value: 'battery', label: '2 × AA' },
          { value: 'usb_c', label: 'USB-C' },
        ]}
    onpick={(v) => set(() => {
      s.power = v === 'usb_c' ? v : 'battery';
      if (v === 'aaa' || v === 'aa') s.cells = v;
    })}
  />
  <p class="note">
    {s.power === 'battery'
      ? t('A bought battery holder goes in from behind. No cable on the wall.')
      : s.mode === 'corner' ? t('A USB-C socket at the bottom; the switch moves to the top.') : t('A USB-C socket at the bottom; the switch moves to the side.')}
    {#if s.led_kind === 'star'}
      {s.power === 'battery' ? t('The star needs three cells, and a second resistor, 33 Ω. AA cells last more than twice as long as AAA, but their holder makes the lamp wider.') : t('The star needs a second resistor, 47 Ω, or it would melt its holder.')}
    {:else if s.power === 'usb_c'}{t('The LED needs a resistor.')}{/if}
  </p>
  {#if s.power === 'usb_c'}
    <div class="group" transition:slide={open}><Socket /></div>
  {/if}
</section>

<section>
  <h3>{t('Switch')}</h3>
  <Choice
    label={t('Kind of switch')}
    hidden
    value={s.switch_kind}
    options={[
      { value: 'button', label: t('Round') },
      { value: 'slot', label: t('Rectangular') },
    ]}
    onpick={(v) => set(() => (s.switch_kind = v))}
  />
  {#if s.switch_kind === 'button'}
  <Choice
    label={t('Hole, mm')}
    value={s.switch_hole}
    options={[6, 12, 16, 19, 22].map((v) => ({ value: v, label: `${v}` }))}
    onpick={(v) => set(() => { s.switch_hole = v; s.switch_head = HEADS[v]; })}
  />
  <Slider label={t('Diameter of the switch')} unit=" mm" step={0.1} min={4} max={22} bind:value={() => s.switch_hole, (v) => { s.switch_head += v - s.switch_hole; s.switch_hole = v; }} onchange={change} hint={t('Another size? Measure what goes through the hole. Small toggle switches, like those of an RC remote, mostly have 5 or 6 mm.')} />
  <Slider label={t('Diameter of its head')} unit=" mm" step={0.1} min={s.switch_hole + 0.5} max={s.switch_hole + 8} bind:value={s.switch_head} onchange={change} hint={t('Measure yours: the shade leaves an opening of this size.')} />
  {:else}
    <p class="note">{t('For a switch that is pushed into the wall and clicks in, such as a rocker switch. Measure yours: they differ a little from maker to maker.')}</p>
    <Slider label={t('Width of the cutout')} unit=" mm" step={0.1} min={4} max={30} bind:value={s.slot_width} onchange={change} hint={t('Of the part that goes into the wall. A little play is added.')} />
    <Slider label={t('Height of the cutout')} unit=" mm" step={0.1} min={3} max={22} bind:value={s.slot_height} onchange={change} />
    <Slider label={t('Its edge stands over by')} unit=" mm" step={0.1} min={0.3} max={4} bind:value={s.slot_rim} onchange={change} hint={t('On each side. The shade leaves room for it.')} />
  {/if}
</section>

<section>
  <h3>{t('Swappable shades')}</h3>
  <Toggle
    label={t('Hold the shade with magnets')}
    hint={t('One base, many pictures: lift one shade off, put the next one on.')}
    checked={s.magnets}
    onpick={(v) => set(() => (s.magnets = v))}
  />
  {#if s.magnets}
    <div class="group" transition:slide={open}>
      <Slider label={t('Magnet diameter')} unit=" mm" step={0.5} min={3} max={10} bind:value={s.magnet_d} onchange={change} />
      <Slider label={t('Magnet thickness')} unit=" mm" step={0.1} min={1} max={2.4} bind:value={s.magnet_h} onchange={change} />
      <Toggle
        label={t('Glue tabs on the frame')}
        hint={t('Tabs stand up along the shade, so the frame sits straight and has more to glue. The shade\'s closed edge gets taller by their height to hide them.')}
        checked={s.frame_tabs}
        onpick={(v) => set(() => (s.frame_tabs = v))}
      />
      {#if s.frame_tabs}
        <div class="group" transition:slide={open}>
          <Slider label={t('Tab height')} unit=" mm" min={2} max={20} bind:value={s.tab_height} onchange={change} />
          <Slider label={t('Tab width')} unit=" mm" min={4} max={room} bind:value={() => Math.min(s.tab_width, room), (v) => (s.tab_width = v)} onchange={change} hint={t('At most a whole side of the shade, or a quarter of a round one.')} />
          <Slider label={t('Tab thickness')} unit=" mm" step={0.1} min={0.8} max={3.4} bind:value={s.tab_thickness} onchange={change} hint={t('What is left of the frame\'s 3.4 mm becomes a chamfer at the foot of the tabs.')} />
        </div>
      {/if}
    </div>
  {/if}
</section>

<section>
  <button class="button" onclick={() => studio.reset()}><Icon name="undo" /> {t('Reset to defaults')}</button>
  <p class="note">{t('All settings of the lamp, as at the start. Your pictures stay.')}</p>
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
  .pair {
    display: grid;
    gap: 2px;
  }
  .shapes {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 6px;
  }
  label:has(polygon) {
    display: grid;
    justify-items: center;
    gap: 2px;
    padding: 8px 0 6px;
    border-radius: 10px;
    font-size: 11.5px;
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

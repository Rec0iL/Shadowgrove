<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import { studio } from '../lib/state.svelte';
  import Slider from './Slider.svelte';

  const s = $derived(studio.spec);
  const change = (live: boolean) => studio.changed(live);
  const name = $props.id();

  /** Sockets that are easy to buy. `art` is drawn to scale, 3.6 to the millimetre, the middle of the front edge at 0, 0. */
  const PRESETS = [
    { usb_mount: 'board', usb_width: 21.5, usb_length: 12.5, size: '21.5 × 12.5', art: 'red' },
    { usb_mount: 'board', usb_width: 20, usb_length: 14, size: '20 × 14', art: 'blue' },
    { usb_mount: 'plate', usb_width: 20, usb_height: 6.8, usb_thickness: 1.5, size: '20 × 6.8', art: 'plate' },
  ] as const;
  type Preset = (typeof PRESETS)[number];
  const is = (p: Preset) =>
    p.usb_mount === s.usb_mount && p.usb_width === s.usb_width
    && (p.usb_mount === 'board' ? p.usb_length === s.usb_length : p.usb_height === s.usb_height && p.usb_thickness === s.usb_thickness);
  const pick = ({ size: _, art: __, ...measures }: Preset) => {
    Object.assign(s, measures);
    studio.changed();
  };
  const row = (n: number) => Array.from({ length: n }, (_, i) => (i - (n - 1) / 2) * 9.1);
</script>

<fieldset>
  <legend>{t('Your socket')}</legend>
  <div class="cards">
    {#each PRESETS as p (p.size)}
      <label class={{ on: is(p) }}>
        <input class="sr" type="radio" {name} checked={is(p)} onchange={() => pick(p)} />
        <svg viewBox="-42 -58 84 66" aria-hidden="true">
          {#if p.art === 'plate'}
            <g transform="translate(0 -25)">
              <rect class="edge" x="-36" y="-12.2" width="72" height="24.4" rx="1.5" fill="#26262c" />
              <circle class="hole" cx="-28.5" r="3.8" /><circle class="hole" cx="28.5" r="3.8" />
              <rect x="-17" y="-6.6" width="34" height="13.2" rx="6.6" fill="#c9ccd0" />
              <rect x="-14.6" y="-4.3" width="29.2" height="8.6" rx="4.3" fill="#131318" /><rect x="-10.5" y="-1.1" width="21" height="2.2" rx="1" fill="#6d6f78" />
            </g>
          {:else if p.art === 'red'}
            <rect class="edge" x="-38.7" y="-45" width="77.4" height="45" rx="1" fill="#c23a2c" />
            <circle class="hole" cx="-28.8" cy="-9" r="5.6" /><circle class="hole" cx="28.8" cy="-9" r="5.6" />
            {#each row(6) as x (x)}<circle class="pin" cx={x} cy="-40" r="2.8" />{/each}
            <rect x="-16" y="-21" width="32" height="26" rx="2.5" fill="#c9ccd0" /><path d="M-16-3h32" stroke="#8d9097" />
          {:else}
            <path class="edge" d="M-36-46l4-4.4h64l4 4.4v42l-4 4h-64l-4-4z" fill="#1f74ad" />
            <circle class="hole" cx="-28.8" cy="-8" r="5" /><circle class="hole" cx="28.8" cy="-8" r="5" />
            {#each row(8) as x (x)}<circle class="pin" cx={x * 0.99} cy="-45" r="2.8" />{/each}
            <rect x="-16" y="-26" width="32" height="26" rx="2.5" fill="#c9ccd0" /><path d="M-16-8h32" stroke="#8d9097" />
            <rect x="20" y="-32" width="4" height="7" fill="#1b1b20" /><rect x="27" y="-32" width="4" height="7" fill="#1b1b20" />
          {/if}
        </svg>
        <b>{p.art === 'plate' ? t('Screw-on') : t('Board')}</b><span>{p.size} mm</span>
      </label>
    {/each}
  </div>
</fieldset>
<p class="note">
  {s.usb_mount === 'board'
    ? t('The board is glued onto a bench in the base.')
    : t('The plate slides into a slot from above. The slot takes the push of the plug: no screws needed.')}
  {t('Another one? Pick the kind that looks like yours, then set its measures.')}
</p>
<Slider label={s.usb_mount === 'board' ? t('Width of the board') : t('Width of the plate')} unit=" mm" step={0.1} min={s.usb_mount === 'board' ? 12 : 16} max={30} bind:value={s.usb_width} onchange={change} hint={s.usb_mount === 'board' ? t('Along the side the socket looks out of.') : undefined} />
{#if s.usb_mount === 'board'}
  <Slider label={t('Length of the board')} unit=" mm" step={0.1} min={8} max={25} bind:value={s.usb_length} onchange={change} hint={t('From the socket\'s side to the back.')} />
{:else}
  <Slider label={t('Height of the plate')} unit=" mm" step={0.1} min={4} max={14} bind:value={s.usb_height} onchange={change} />
  <Slider label={t('Thickness of the plate')} unit=" mm" step={0.1} min={0.8} max={3} bind:value={s.usb_thickness} onchange={change} />
{/if}

<style>
  fieldset {
    border: 0;
    margin: 0;
    padding: 0;
    min-width: 0;
  }
  legend {
    padding: 0 0 6px;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
  }
  label {
    display: grid;
    justify-items: center;
    padding: 8px 4px 8px;
    border-radius: 10px;
    font-size: 12px;
    line-height: 1.35;
    color: var(--soft);
    background: var(--raised);
    cursor: pointer;
    transition: color var(--quick), background var(--quick);
  }
  b {
    font-size: 13px;
    font-weight: 620;
    color: var(--text);
  }
  label.on, label.on b {
    color: var(--on-key);
  }
  label.on {
    background: var(--key);
  }
  label:hover:not(.on) {
    color: var(--text);
  }
  label:has(:focus-visible) {
    outline: 2px solid var(--text);
    outline-offset: 1px;
  }
  svg {
    width: 100%;
    max-width: 96px;
    margin-bottom: 4px;
    transition: transform var(--slide);
  }
  label:hover svg {
    transform: scale(1.06);
  }
  .edge {
    stroke: rgb(255 255 255 / 0.28);
    stroke-width: 0.8;
  }
  .hole {
    fill: #121217;
    stroke: #d6d8dc;
    stroke-width: 1.6;
  }
  .pin {
    fill: #121217;
    stroke: #e3c878;
    stroke-width: 1.5;
  }
</style>

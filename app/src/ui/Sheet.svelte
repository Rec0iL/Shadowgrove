<script lang="ts">
  import { say, t } from '../lib/i18n.svelte';
  import type { Built } from '../lib/types';

  let { base, shade }: { base: Built; shade: Built } = $props();

  const s = $derived(shade.spec);
  const kit = $derived(shade.kit);
  const three = $derived(s.led_kind === 'star');
  const parts = $derived([...base.parts, ...shade.parts].filter((p) => p.group !== 'loose'));
  const grams = $derived(Math.round(parts.reduce((a, p) => a + p.grams, 0)));
  const mm = (v: number) => `${+v.toFixed(1)}`;
  const hexagon = (x: number, y: number, r: number) =>
    Array.from({ length: 6 }, (_, i) => `${x + r * Math.cos((i * Math.PI) / 3)},${y + r * Math.sin((i * Math.PI) / 3)}`).join(' ');
  /** A star LED's board: round, with a notch between each two of its six points. */
  const star = (x: number, y: number, r: number) =>
    Array.from({ length: 6 }, (_, i) => {
      const at = (deg: number) => { const a = ((i * 60 + deg) * Math.PI) / 180; return `${x + r * Math.cos(a)} ${y - r * Math.sin(a)}`; };
      return `${i ? 'L' : 'M'}${at(-21)}A${r} ${r} 0 0 0 ${at(21)}A${r * 0.16} ${r * 0.16} 0 0 1 ${at(39)}`;
    }).join('') + 'z';
</script>

<!-- A measure from (x, y), `long` to the right or down, its number beside it. -->
{#snippet across(x: number, y: number, long: number, text: string)}
  <path class="dim" d="M{x} {y - 4}v8M{x + long} {y - 4}v8M{x} {y}h{long}" />
  <text x={x + long / 2} y={y + 13} text-anchor="middle">{text}</text>
{/snippet}
{#snippet down(x: number, y: number, long: number, text: string)}
  <path class="dim" d="M{x - 4} {y}h8M{x - 4} {y + long}h8M{x} {y}v{long}" />
  <text x={x + 7} y={y + long / 2 + 4}>{text}</text>
{/snippet}

{#snippet sketch(id: string)}
  {#if id === 'led' && s.led_kind === 'star'}
    <path class="axis" d="M8 54H112M60 6v96" />
    <path d={star(60, 54, 40)} />
    <circle cx="60" cy="54" r="15" /><circle cx="60" cy="54" r="9" /><circle class="light" cx="60" cy="54" r="2" />
    <circle cx="74" cy="29.8" r="4" /><circle cx="46" cy="78.2" r="4" />
    <text x="80" y="43">−</text><text x="33" y="73">+</text>
    <rect x="58" y="74" width="22" height="10" /><text x="88" y="98">6R8</text>
    <path d="M150 14h6v80h-6zM156 39h9v30h-9zM165 45a10 9 0 0 1 0 18" />
    {@render across(20, 104, 80, '20')}
    {@render across(150, 104, 28, '7')}
  {:else if id === 'led'}
    {const r = 20}
    <path class="light" d="M75.5 43.3 56.5 10.4M75.5 72.7 56.5 105.6M65.0 25.1A38 38 0 0 0 65.0 90.9" />
    <path class="light hidden" d="M79.8 34.4 74.4 3.8M79.8 81.6 74.4 112.2" />
    <path class="light" d="M62.2 15.2A48 48 0 0 1 73.2 11.2M68.2 10.0L73.2 11.2l-3.6 4.2M62.2 100.8A48 48 0 0 0 73.2 104.8M68.2 106.0L73.2 104.8l-3.6 -4.2" />
    <text x="16" y="62">120°</text><text x="82" y="16">{t('wider is better')}</text>
    <path d="M98 {58 - r}h-8a{r} {r} 0 0 0 0 {2 * r}h8zM98 {55 - r}h7v{2 * r + 6}h-7z" />
    <path d="M105 50h88M105 66h66M90 50h6v5M90 66h6v-5" />
    <text x="198" y="54">+</text><text x="176" y="70">−</text>
    {@render across(98, 94, 95, t('long leg: plus'))}
    {@render down(128, 58 - r, 2 * r, '')}
    <text x="134" y="62">Ø {mm(s.led_d)}</text>
  {:else if id === 'switch' && s.switch_kind === 'slot'}
    {const k = $derived(Math.min(62 / (s.slot_width + 2 * s.slot_rim), 46 / (s.slot_height + 2 * s.slot_rim)))}
    {const [w, h, r] = $derived([s.slot_width * k, s.slot_height * k, s.slot_rim * k])}
    <path class="axis" d="M8 52H124M172 16v72M134 52h76" />
    <rect x="26" y={52 - h / 2 - r} width="5" height={h + 2 * r} rx="1.5" />
    <path d="M26 {52 - h * 0.4}l-7 {h * 0.2}v{h * 0.6}h7" />
    <rect x="31" y={52 - h / 2} width="52" height={h} />
    <path d="M83 {52 - h / 4}h14M83 {52 + h / 4}h14" />
    <rect x={172 - w / 2 - r} y={52 - h / 2 - r} width={w + 2 * r} height={h + 2 * r} rx="2" />
    <rect x={172 - w / 2} y={52 - h / 2} width={w} height={h} class="hidden" />
    {@render across(31, 92, 66, t('room for {0}', mm(Math.floor(kit.deep))))}
    {@render across(172 - w / 2, 92, w, `${mm(s.slot_width)} × ${mm(s.slot_height)}`)}
  {:else if id === 'switch'}
    {const k = $derived(42 / s.switch_head)}
    {const hole = $derived(s.switch_hole * k)}
    {const n = $derived(kit.nut * k)}
    {const body = $derived(18 * k)}
    <path class="axis" d="M8 56H140M176 20v72M144 56h64" />
    <rect x="26" y="35" width={2 * k} height="42" rx="1.5" />
    <rect x={26 - 2.6 * k} y="42" width={2.6 * k} height="28" rx="2" />
    <rect x={26 + 2 * k} y={56 - hole / 2} width={body} height={hole} />
    <path d={Array.from({ length: 7 }, (_, i) => `M${26 + (3 + i * 1.5) * k} ${56 - hole / 2}l${-0.8 * k} ${hole}`).join('')} class="thin" />
    <rect x={26 + 5 * k} y={56 - n / 2} width={2.4 * k} height={n} class="hidden" />
    <path d="M{26 + 2 * k + body} 49h{5 * k}M{26 + 2 * k + body} 63h{5 * k}" />
    <circle cx="176" cy="56" r="21" /><circle cx="176" cy="56" r="14" />
    <polygon class="hidden" points={hexagon(176, 56, n / 2)} />
    {@render across(26 + 2 * k, 94, body + 5 * k, t('room for {0}', mm(Math.floor(kit.deep))))}
    {@render across(155, 94, 42, `Ø ${mm(s.switch_head)}`)}
    <text x={26 + 2 * k + body / 2} y="18" text-anchor="middle">{t('hole Ø {0}', mm(s.switch_hole))}</text>
  {:else if id === 'tube'}
    {const k = $derived(Math.min(110 / s.tube_length, 58 / s.tube_outer))}
    {const [o, i, l] = $derived([s.tube_outer * k, s.tube_inner * k, s.tube_length * k])}
    <path class="axis" d="M8 52H{30 + l}M176 16v72M140 52h72" />
    <rect x="18" y={52 - o / 2} width={l} height={o} />
    <path class="hidden" d="M18 {52 - i / 2}h{l}M18 {52 + i / 2}h{l}" />
    <circle cx="176" cy="52" r={o / 2} /><circle cx="176" cy="52" r={i / 2} />
    {@render across(18, 92, l, mm(s.tube_length))}
    {@render across(176 - o / 2, 92, o, t('Ø {0}, in {1}', mm(s.tube_outer), mm(s.tube_inner)))}
  {:else if id === 'holder'}
    {const [n, wide, tall, deep] = $derived(three ? (s.cells === 'aaa' ? [3, 54, 38, 14] : [3, 60, 49, 16]) : [2, 60, 33, 16])}
    {const k = $derived(Math.min(120 / wide, 76 / tall))}
    {const [w, h, d] = $derived([wide * k, tall * k, deep * k])}
    {const row = $derived((h - 8) / n)}
    <rect x="10" y="14" width={w} height={h} rx="3" />
    {#each { length: n } as _, i (i)}
      {const y = $derived(18 + i * row)}
      {const way = $derived(i % 2)}
      <rect x="20" {y} width={w - 24} height={row - 2} rx="3" /><path d={way ? `M20 ${y + row * 0.3}h-4v${row * 0.35}h4` : `M${w - 4} ${y + row * 0.3}h4v${row * 0.35}h-4`} />
      <text x={way ? 28 : w - 18} y={y + row / 2 + 3}>+</text><text x={way ? w - 18 : 28} y={y + row / 2 + 3}>−</text>
    {/each}
    <path class="light" d="M{w + 4} 14c0-8 8-8 14-10M{w - 4} 14c0-10 10-12 20-12" />
    <rect x="156" y="14" width={d} height={h} rx="2" />
    {#each { length: n } as _, i (i)}<circle class="hidden" cx={156 + d / 2} cy={18 + (i + 0.5) * row - 1} r={Math.min(row, d) / 2 - 2} />{/each}
    {@render across(10, h + 22, w, t('{0} at most', wide))}
    {@render across(156, h + 22, d, `${deep}`)}
    {@render down(162 + d, 14, h, `${tall}`)}
  {:else if id === 'cells'}
    {const aaa = $derived(three && s.cells === 'aaa')}
    <rect x="34" y={aaa ? 41 : 36} width="126" height={aaa ? 26 : 36} rx="4" /><path d="M160 47h6v14h-6" /><path d={aaa ? 'M128 41v26' : 'M128 36v36'} />
    <text x="142" y="58">+</text><text x="44" y="58">−</text><text x="86" y="58" text-anchor="middle">{aaa ? 'AAA' : 'AA'} 1.5 V</text>
    {@render across(34, 86, 132, aaa ? '44.5' : '50.5')}
    {@render down(180, aaa ? 41 : 36, aaa ? 26 : 36, aaa ? 'Ø 10' : 'Ø 14')}
  {:else if id === 'usb' && s.usb_mount === 'plate'}
    {const k = $derived(Math.min(104 / s.usb_width, 60 / s.usb_height))}
    {const [w, h, deep] = $derived([s.usb_width * k, s.usb_height * k, s.usb_thickness * k])}
    <rect x="14" y={54 - h / 2} width={w} height={h} rx="2" />
    <rect x={14 + w / 2 - 4.5 * k} y={54 - 1.6 * k} width={9 * k} height={3.2 * k} rx={1.6 * k} /><path d="M{14 + w / 2 - 3 * k} 54h{6 * k}" />
    {#each [-1, 1] as way (way)}<circle cx={14 + w / 2 + way * (w / 2 - 2.1 * k)} cy="54" r={1.05 * k} />{/each}
    <rect x="156" y={54 - h / 2} width={deep} height={h} /><rect x={156 + deep} y={54 - 1.6 * k} width="26" height={3.2 * k} /><path d="M{182 + deep} 51h14v6h-14" />
    {@render across(14, 98, w, mm(s.usb_width))}
    {@render across(156, 98, deep, mm(s.usb_thickness))}
    {@render down(20 + w, 54 - h / 2, h, mm(s.usb_height))}
    <text x="116" y="16" text-anchor="middle">{t('pads: V +, G −')}</text>
  {:else if id === 'usb'}
    {const k = $derived(Math.min(100 / s.usb_width, 64 / s.usb_length))}
    {const [w, l] = $derived([s.usb_width * k, s.usb_length * k])}
    <rect x={90 - w / 2} y={84 - l} width={w} height={l} rx="3" /><rect x={90 - 4.5 * k} y={84 - 6 * k} width={9 * k} height={7 * k} rx="4" />
    {#each [-3, 3] as x (x)}<circle cx={90 + x * k} cy={84 - l + 1.4 * k} r={0.8 * k} />{/each}
    <text x={90 - 3 * k} y={78 - l} text-anchor="middle">+</text><text x={90 + 3 * k} y={78 - l} text-anchor="middle">−</text>
    {@render down(98 + w / 2, 84 - l, l, mm(s.usb_length))}
    {@render across(90 - w / 2, 98, w, mm(s.usb_width))}
  {:else if id === 'resistor'}
    <path d="M14 56h54M152 56h54" /><path d="M68 56c0-20 14-18 22-14h40c8-4 22-6 22 14s-14 18-22 14H90c-8 4-22 6-22-14z" />
    <path class="thin" d="M84 42v28M98 42v28M112 42v28M136 41v30" />
    <text x="110" y="98" text-anchor="middle">{s.led_kind === 'star' ? (s.power === 'battery' ? 33 : 47) : t('{0} to {1}', 100, 150)} Ω</text>
  {:else if id === 'magnets'}
    {const k = $derived(48 / s.magnet_d)}
    <path class="axis" d="M66 20v72M30 56h72" />
    <circle cx="66" cy="56" r="24" /><rect x="140" y="32" width={s.magnet_h * k} height="48" />
    {@render across(42, 94, 48, `Ø ${mm(s.magnet_d)}`)}
    {@render across(140, 94, s.magnet_h * k, mm(s.magnet_h))}
  {:else if id === 'screws'}
    <path class="axis" d="M14 40h192" />
    {#each [40, 180] as x (x)}<circle cx={x} cy="40" r="13" /><circle class="hidden" cx={x} cy="40" r="6.5" /><path d="M{x - 7} 40h14M{x} 33v14" />{/each}
    {#if s.mode === 'corner'}<path d="M110 18v44" />{/if}
    {@render across(40, 72, s.mode === 'corner' ? 70 : 140, mm(Math.round((s.mode === 'corner' ? 1 : 2) * kit.hook[0])))}
    <text x={s.mode === 'corner' ? 134 : 110} y="34" text-anchor="middle">{s.mode === 'corner' ? t('corner') : t('level')}</text>
  {:else}
    <path d="M40 74a26 26 0 1 1 52 0 26 26 0 1 1-52 0M46 74a20 20 0 1 1 40 0 20 20 0 1 1-40 0M52 74a14 14 0 1 1 28 0 14 14 0 1 1-28 0" transform="translate(0 -18)" />
    <path class="light" d="M66 82c26 0 30-14 48-14M66 86c30 0 34-10 52-10" />
    <rect x="132" y="28" width="60" height="10" rx="5" /><rect x="132" y="46" width="44" height="10" rx="5" />
    <path d="M138 74h36l10 6-10 6h-36zM184 78h12v4h-12" />
  {/if}
{/snippet}

<div class="sheet">
  <h3>{t('To buy')}</h3>
  <ul class="cards">
    {#each shade.needs as n (n.id)}
      <li>
        <svg viewBox="0 0 220 122" aria-hidden="true">{@render sketch(n.id)}</svg>
        <h4><span>{n.count}×</span> {say(n.name)}</h4>
        <p>{say(n.text)}</p>
      </li>
    {/each}
  </ul>
  <p class="note">{t('Sketches in millimetres, each to its own scale.')}</p>
  <h3>{t('To print')} <span class="note">{t('up to {0} g in all', grams)}</span></h3>
  <ul class="printed">
    {#each parts as p (p.file)}
      <li><span>{say(p.name)}</span><span class="note">{p.size.map((v) => v.toFixed(0)).join(' × ')} mm</span><span class="note g">{Math.round(p.grams)} g</span></li>
    {/each}
  </ul>
  <p class="note test">{t('If you like: a small test print shows beforehand whether the switch, the magnets and the LED fit as your printer makes them. It is under Print. The usual sizes are set already.')}</p>
</div>

<style>
  .sheet {
    position: absolute;
    inset: 0;
    overflow: hidden auto;
    padding: 28px 32px 40px;
    background: var(--ground);
    scrollbar-width: thin;
    scrollbar-color: var(--line) transparent;
  }
  h3 {
    margin-bottom: 12px;
    font-size: 18px;
    font-weight: 620;
  }
  h3 .note {
    margin-left: 8px;
    font-weight: 400;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
    gap: 24px 18px;
  }
  .cards + .note {
    margin: 16px 0 32px;
  }
  /* Drawing paper: the same blue by day and by night. */
  svg {
    display: block;
    width: 100%;
    border-radius: 10px;
    background:
      linear-gradient(rgb(255 255 255 / 0.07) 1px, transparent 1px) 0 0 / 100% 14px,
      linear-gradient(90deg, rgb(255 255 255 / 0.07) 1px, transparent 1px) 0 0 / 14px 100%,
      #1c4a80;
    fill: none;
    stroke: #eef5ff;
    stroke-width: 1.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  svg :global(text) {
    fill: #d3e5ff;
    stroke: none;
    font-size: 10.5px;
    font-weight: 500;
  }
  .dim {
    stroke: #9cc4f5;
    stroke-width: 0.9;
  }
  .axis {
    stroke: #9cc4f5;
    stroke-width: 0.7;
    stroke-dasharray: 9 3 2 3;
  }
  .hidden {
    stroke-width: 0.9;
    stroke-dasharray: 3 3;
  }
  .thin {
    stroke-width: 0.8;
  }
  .light {
    stroke: #ffc56b;
  }
  h4 {
    margin: 12px 0 4px;
    font-size: 15px;
    font-weight: 620;
  }
  h4 span {
    color: var(--key);
    font-variant-numeric: tabular-nums;
  }
  .cards p {
    color: var(--soft);
    font-size: 13px;
    text-wrap: pretty;
  }
  .test {
    max-width: 560px;
    margin-top: 18px;
  }
  .printed {
    max-width: 560px;
  }
  .printed li {
    display: flex;
    align-items: center;
    gap: 14px;
    min-height: 38px;
    border-top: 1px solid var(--line);
    font-variant-numeric: tabular-nums;
  }
  .printed li :nth-child(2) {
    margin-left: auto;
  }
  .g {
    min-width: 44px;
    text-align: right;
  }
  @media (max-width: 819px) {
    .sheet {
      padding: 16px 16px 28px;
    }
  }
</style>

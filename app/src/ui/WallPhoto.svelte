<script lang="ts">
  import { onMount } from 'svelte';
  import { t } from '../lib/i18n.svelte';
  import { studio } from '../lib/state.svelte';
  import { store, type Wall } from '../lib/store';
  import Dialog from './Dialog.svelte';
  import Icon from './Icon.svelte';

  let { wall, onpick, onclose }: { wall: Wall | null; onpick: (w: Wall | null) => void; onclose: () => void } = $props();

  type P = [number, number];
  let photo = $state.raw<Blob | null>(null);
  let url = $state('');
  let size = $state<P>([4, 3]);
  let from = $state<P>([0.3, 0.75]);
  let to = $state<P>([0.7, 0.75]);
  let lamp = $state<P>([0.5, 0.4]);
  /** In cm. */
  let length = $state(100);
  let input: HTMLInputElement;
  let dialog: Dialog;
  let svg = $state<SVGSVGElement>();
  let held: 'from' | 'to' | 'lamp' | null = null;
  const LARGEST = 2048;

  onMount(() => {
    if (wall) {
      [from, to, lamp, length] = [wall.from, wall.to, wall.lamp, wall.length / 10];
      void show(wall.photo);
    }
    return () => URL.revokeObjectURL(url);
  });

  async function show(blob: Blob) {
    const b = await createImageBitmap(blob);
    size = [b.width, b.height];
    b.close();
    URL.revokeObjectURL(url);
    [photo, url] = [blob, URL.createObjectURL(blob)];
  }

  async function take(file: File | undefined) {
    if (!file) return;
    try {
      const b = await createImageBitmap(file);
      const k = Math.min(LARGEST / Math.max(b.width, b.height), 1);
      const c = new OffscreenCanvas(Math.round(b.width * k), Math.round(b.height * k));
      c.getContext('2d')!.drawImage(b, 0, 0, c.width, c.height);
      b.close();
      // Drawn anew: where and when it was taken is not in it any more.
      await show(await c.convertToBlob({ type: 'image/jpeg', quality: 0.88 }));
    } catch {
      studio.say(t('This picture could not be read. Is the file damaged?'));
    }
  }

  const clamp = (v: number) => Math.min(Math.max(v, 0), 1);
  const get = { from: () => from, to: () => to, lamp: () => lamp };
  const set = { from: (p: P) => (from = p), to: (p: P) => (to = p), lamp: (p: P) => (lamp = p) };
  function pull(e: PointerEvent) {
    if (!held || !svg) return;
    const r = svg.getBoundingClientRect();
    set[held]([clamp((e.clientX - r.left) / r.width), clamp((e.clientY - r.top) / r.height)]);
  }
  function key(e: KeyboardEvent, what: keyof typeof get) {
    const by = e.shiftKey ? 0.03 : 0.004;
    const d = { ArrowLeft: [-by, 0], ArrowRight: [by, 0], ArrowUp: [0, -by], ArrowDown: [0, by] }[e.key];
    if (!d) return;
    e.preventDefault();
    const [x, y] = get[what]();
    set[what]([clamp(x + d[0]), clamp(y + d[1])]);
  }
  const px = $derived((p: P): P => [p[0] * size[0], p[1] * size[1]]);
  const unit = $derived(Math.max(...size) / 100);
  const long = $derived(Math.hypot((to[0] - from[0]) * size[0], (to[1] - from[1]) * size[1]));
  const fine = $derived(!!photo && long > unit && length >= 1);

  async function use() {
    if (!photo || !fine) return;
    const w: Wall = { photo, from: [...from], to: [...to], lamp: [...lamp], length: length * 10 };
    onpick(w);
    dialog.close();
    await store.set('wall', w).catch(() => studio.say(t('This browser cannot keep the photo. It is gone when you close the page.')));
  }
  async function remove() {
    onpick(null);
    dialog.close();
    await store.drop('wall').catch(() => {});
  }
</script>

<Dialog bind:this={dialog} title={t('Your own wall')} wide {onclose}>
  <p class="note">{t('See the shadow on a photo of your wall, at its real size. Take the photo straight from the front. It stays on this device.')}</p>
  <input
    bind:this={input}
    type="file"
    accept="image/*"
    hidden
    onchange={(e) => {
      void take(e.currentTarget.files?.[0]);
      e.currentTarget.value = '';
    }}
  />
  {#if photo}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <svg bind:this={svg} viewBox="0 0 {size[0]} {size[1]}" style:aspect-ratio="{size[0]} / {size[1]}" onpointermove={pull} onpointerup={() => (held = null)} onpointercancel={() => (held = null)}>
      <image href={url} width={size[0]} height={size[1]} />
      <path class="back" d="M{px(from)}L{px(to)}" stroke-width={unit * 1.1} /><path class="line" d="M{px(from)}L{px(to)}" stroke-width={unit * 0.5} />
      {#each ['from', 'to', 'lamp'] as const as what (what)}
        {const p = $derived(px(get[what]()))}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
        <g
          class={what}
          tabindex="0"
          role="application"
          aria-label={what === 'lamp' ? t('Where the lamp hangs. Arrow keys move it.') : t('One end of what you measured. Arrow keys move it.')}
          transform="translate({p})"
          onkeydown={(e) => key(e, what)}
          onpointerdown={(e) => {
            held = what;
            e.currentTarget.setPointerCapture(e.pointerId);
          }}
        >
          <circle class="touch" r={unit * 4.5} />
          {#if what === 'lamp'}<rect x={-unit * 2} y={-unit * 2} width={unit * 4} height={unit * 4} rx={unit * 0.6} stroke-width={unit * 0.5} /><circle class="glow" r={unit * 0.9} />{:else}<circle r={unit * 1.5} stroke-width={unit * 0.5} />{/if}
        </g>
      {/each}
    </svg>
    <ol>
      <li>{t('Put the two green ends on something you can measure, such as a door or a shelf.')}</li>
      <li class="long">
        <label for="long">{t('How long is that?')}</label>
        <span><input id="long" type="number" min="1" max="2000" bind:value={length} /> cm</span>
      </li>
      <li>{t('Put the orange square where the lamp will hang.')}</li>
    </ol>
  {/if}
  <div class="do">
    {#if photo}<button class="button main" disabled={!fine} onclick={use}><Icon name="check" size={18} /> {t('Show it')}</button>{/if}
    <button class={['button', { main: !photo }]} onclick={() => input.click()}><Icon name="photo" size={18} /> {photo ? t('Another photo') : t('Choose a photo')}</button>
    {#if wall}<button class="button" onclick={remove}>{t('Back to the plain wall')}</button>{/if}
  </div>
</Dialog>

<style>
  svg {
    display: block;
    justify-self: center;
    max-width: 100%;
    max-height: 52dvh;
    margin-top: 8px;
    border-radius: 10px;
    touch-action: none;
  }
  .line {
    stroke: #4ccaa2;
  }
  .back {
    stroke: rgb(0 0 0 / 0.45);
  }
  g {
    cursor: grab;
    outline: none;
  }
  circle,
  rect {
    fill: rgb(20 19 24 / 0.55);
    stroke: #4ccaa2;
  }
  .lamp rect {
    stroke: #ffb347;
  }
  .glow {
    fill: #ffb347;
    stroke: none;
  }
  .touch {
    fill: transparent;
    stroke: none;
  }
  g:focus-visible .touch {
    fill: rgb(255 255 255 / 0.35);
    stroke: #141318;
    stroke-width: 2px;
    vector-effect: non-scaling-stroke;
  }
  ol {
    margin: 10px 0 0;
    padding-left: 20px;
    display: grid;
    gap: 6px;
  }
  .long span {
    margin-left: 10px;
    white-space: nowrap;
  }
  input[type='number'] {
    width: 84px;
    height: 34px;
    padding: 0 8px;
    border: 1px solid var(--line);
    border-radius: 9px;
    background: var(--raised);
  }
  .do {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 12px;
  }
</style>

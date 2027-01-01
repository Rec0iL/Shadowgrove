<script lang="ts">
  import { fade } from 'svelte/transition';
  import { t } from '../lib/i18n.svelte';
  import { title } from '../lib/names';
  import type { Room } from '../lib/scene';
  import { studio } from '../lib/state.svelte';

  // `tick` counts drawn frames: everything here follows the camera.
  let { room, tick }: { room: Room; tick: number } = $props();

  type P = [number, number];
  interface Spot {
    x: number;
    y: number;
    width: number;
    rotation: number;
  }
  const pl = $derived(studio.spec.placement);
  const high = $derived(studio.ink ? (pl.width * studio.ink.h) / studio.ink.w : pl.width);

  /** From a picture's own axes (centre 0, half size 1) to the wall. */
  function put(p: Spot, tall: number, a: number, b: number, out = 0): P {
    const r = (p.rotation * Math.PI) / 180;
    const [x, y] = [(a * p.width) / 2, (b * tall) / 2 + Math.sign(b) * out];
    return [p.x + x * Math.cos(r) - y * Math.sin(r), p.y + x * Math.sin(r) + y * Math.cos(r)];
  }
  const spot = (a: number, b: number, out = 0) => put(pl, high, a, b, out);

  function path(points: P[], close = true): string {
    void tick;
    const s = points.map((p) => room.toScreen(...p));
    if (s.length === 0 || s.some((p) => !p)) return '';
    return 'M' + s.map((p) => p!.map((v) => v.toFixed(1)).join(' ')).join('L') + (close ? 'Z' : '');
  }

  // Edges in steps, so they can bend round a corner of the room.
  function edges(p: Spot, tall: number): P[] {
    const pts: P[] = [];
    const c: P[] = [[-1, -1], [1, -1], [1, 1], [-1, 1]];
    for (let k = 0; k < 4; k++)
      for (let i = 0; i < 12; i++) {
        const [a, b] = [c[k], c[(k + 1) % 4]];
        pts.push(put(p, tall, a[0] + ((b[0] - a[0]) * i) / 12, a[1] + ((b[1] - a[1]) * i) / 12));
      }
    return pts;
  }
  /** One frame for each picture, the small ones on top: none is out of the pointer's reach. */
  const frames = $derived(
    studio.layers
      .map(({ source, placement: p, ink }, at) => ({ at, p, name: title(source), tall: ink ? (p.width * ink.h) / ink.w : p.width }))
      .filter((f) => f.p.layout === 'flat')
      .sort((a, b) => b.p.width * b.tall - a.p.width * a.tall),
  );
  const corners = $derived.by(() => {
    void tick;
    return ([[-1, -1], [1, -1], [1, 1], [-1, 1]] as P[]).map(([a, b]) => room.toScreen(...spot(a, b)));
  });
  const top = $derived.by(() => {
    void tick;
    const [a, b] = [room.toScreen(...spot(0, 1)), room.toScreen(...spot(0, 1, pl.width * 0.07 + 12))];
    return a && b ? { a, b } : null;
  });
  const bounds = $derived.by(() => {
    void tick;
    return room.bounds;
  });
  const size = $derived(`${(pl.width / 10).toFixed(0)} × ${(high / 10).toFixed(0)} cm`);
  const under = $derived.by(() => {
    void tick;
    return room.toScreen(...spot(0, -1, pl.width * 0.03 + 8));
  });

  let drag: { kind: 'move' | 'size' | 'turn'; at: P; x: number; y: number; width: number; rotation: number } | null = $state(null);

  /** What the drag has snapped to: the lamp's middle across or up, or a straight angle. */
  let caught = $state({ x: false, y: false, turn: false });
  const guides = $derived.by(() => {
    if (!drag) return [];
    const far = room.extent() * 1.5;
    // In steps, so they can bend round a corner of the room.
    const line = (x: number, y: number, a: number): P[] =>
      Array.from({ length: 41 }, (_, i) => (i / 20 - 1) * far).map((d) => [x + d * Math.cos(a), y + d * Math.sin(a)]);
    const r = (pl.rotation * Math.PI) / 180;
    return [
      ...(caught.x ? [line(0, 0, Math.PI / 2)] : []),
      ...(caught.y ? [line(0, 0, 0)] : []),
      ...(caught.turn ? [line(pl.x, pl.y, r), line(pl.x, pl.y, r + Math.PI / 2)] : []),
    ];
  });

  function grab(e: PointerEvent, kind: 'move' | 'size' | 'turn') {
    if (e.button !== 0) return room.pass(e);
    // The push button lies under the picture and still wants to be pressed.
    if (kind === 'move' && room.overSwitch(e)) {
      room.onswitch();
      return;
    }
    const at = room.toWall(e);
    if (!at) return;
    (e.currentTarget as Element).setPointerCapture(e.pointerId);
    caught = { x: false, y: false, turn: false };
    drag = { kind, at, x: pl.x, y: pl.y, width: pl.width, rotation: pl.rotation };
    e.preventDefault();
  }

  function pull(e: PointerEvent) {
    const at = drag && room.toWall(e);
    if (!drag || !at) return;
    const p = studio.spec.placement;
    const snaps = studio.snap !== e.altKey;
    if (drag.kind === 'move') {
      const [x, y] = [drag.x + at[0] - drag.at[0], drag.y + at[1] - drag.at[1]];
      caught.x = snaps && Math.abs(x) < 6;
      caught.y = snaps && Math.abs(y) < 6;
      p.x = caught.x ? 0 : Math.round(x);
      p.y = caught.y ? 0 : Math.round(y);
    } else {
      const from = (q: P): P => [q[0] - pl.x, q[1] - pl.y];
      const [a, b] = [from(drag.at), from(at)];
      if (drag.kind === 'size') {
        p.width = Math.round(Math.min(Math.max((drag.width * Math.hypot(...b)) / Math.max(Math.hypot(...a), 1), 40), 6000));
      } else {
        let r = drag.rotation + ((Math.atan2(b[1], b[0]) - Math.atan2(a[1], a[0])) * 180) / Math.PI;
        r = ((((r + 180) % 360) + 360) % 360) - 180;
        const straight = Math.round(r / 45) * 45;
        caught.turn = snaps && Math.abs(r - straight) < 3;
        p.rotation = caught.turn ? straight : Math.round(r);
      }
    }
    studio.changed(true);
  }

  function drop() {
    if (drag) studio.changed();
    drag = null;
  }

  function key(e: KeyboardEvent) {
    const p = studio.spec.placement;
    const by = e.shiftKey ? 50 : 5;
    const moves: Record<string, () => void> = {
      ArrowLeft: () => (p.x -= by),
      ArrowRight: () => (p.x += by),
      ArrowUp: () => (p.y += by),
      ArrowDown: () => (p.y -= by),
      '+': () => (p.width = Math.round(p.width * 1.03)),
      '-': () => (p.width = Math.round(p.width / 1.03)),
    };
    if (!moves[e.key]) return;
    e.preventDefault();
    moves[e.key]();
    studio.changed();
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<svg transition:fade={{ duration: 180 }} class={{ dragging: drag }} onwheel={(e) => room.pass(e)} oncontextmenu={(e) => e.preventDefault()}>
  {#if bounds}
    <path class="reach" d={path(bounds.reach)} />
    <path class="dead" d={path(bounds.dead_zone)} />
  {/if}
  {#each guides as g, i (i)}<path class="guide" d={path(g, false)} />{/each}
  {#each frames as f (f.at)}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <path
      class={['frame', { other: f.at !== studio.below }]}
      d={path(edges(f.p, f.tall))}
      tabindex="0"
      role="application"
      aria-label={t('Picture on the wall, {0}. Arrow keys move it, plus and minus change its size.', `${f.name}, ${(f.p.width / 10).toFixed(0)} × ${(f.tall / 10).toFixed(0)} cm`)}
      onfocus={() => !drag && studio.pick(f.at)}
      onpointerdown={(e) => {
        if (e.button === 0 && !room.overSwitch(e)) studio.pick(f.at);
        grab(e, 'move');
      }}
      onpointermove={pull}
      onpointerup={drop}
      onpointercancel={drop}
      onkeydown={key}
    />
  {/each}
  {#if pl.layout === 'flat'}
    {#if top}
      <line x1={top.a[0]} y1={top.a[1]} x2={top.b[0]} y2={top.b[1]} />
      <circle
        class="turn"
        cx={top.b[0]}
        cy={top.b[1]}
        r="8"
        role="presentation"
        onpointerdown={(e) => grab(e, 'turn')}
        onpointermove={pull}
        onpointerup={drop}
        onpointercancel={drop}
      />
    {/if}
    {#each corners as c, i (i)}
      {#if c}
        <rect
          class={['size', { other: i % 2 === 1 }]}
          x={c[0] - 7}
          y={c[1] - 7}
          width="14"
          height="14"
          rx="4"
          role="presentation"
          onpointerdown={(e) => grab(e, 'size')}
          onpointermove={pull}
          onpointerup={drop}
          onpointercancel={drop}
        />
      {/if}
    {/each}
    {#if under}
      <text x={under[0]} y={under[1] + 14}>{drag?.kind === 'turn' ? `${pl.rotation}°` : size}</text>
    {/if}
  {/if}
</svg>

<style>
  svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
    overflow: hidden;
  }
  .reach,
  .dead {
    fill: none;
    stroke: var(--soft);
    stroke-width: 1.2;
    stroke-dasharray: 3 6;
    stroke-linecap: round;
    opacity: 0.55;
  }
  .dead {
    stroke-dasharray: none;
    opacity: 0.4;
  }
  .guide {
    fill: none;
    stroke: #ff2f9e;
    stroke-width: 1.5;
  }
  .frame {
    fill: transparent;
    stroke: var(--key);
    stroke-width: 1.4;
    opacity: 0.7;
    pointer-events: fill;
    cursor: grab;
    transition: opacity var(--quick);
    touch-action: none;
  }
  .frame.other {
    stroke: var(--soft);
    stroke-dasharray: 5 5;
  }
  .frame:hover,
  .dragging .frame,
  .frame:focus-visible {
    opacity: 1;
    stroke-width: 2;
  }
  .frame:focus-visible {
    outline: none;
    stroke-width: 3;
  }
  .dragging .frame {
    cursor: grabbing;
  }
  line {
    stroke: var(--key);
    stroke-width: 1.4;
  }
  .size,
  .turn {
    fill: var(--panel);
    stroke: var(--key);
    stroke-width: 2;
    pointer-events: all;
    cursor: nesw-resize;
    touch-action: none;
    transition: fill var(--quick);
  }
  .size.other {
    cursor: nwse-resize;
  }
  .turn {
    cursor: grab;
  }
  .size:hover,
  .turn:hover {
    fill: var(--key);
  }
  text {
    fill: var(--text);
    font-size: 13px;
    font-weight: 600;
    text-anchor: middle;
    font-variant-numeric: tabular-nums;
    paint-order: stroke;
    stroke: var(--ground);
    stroke-width: 4px;
  }
  @media (pointer: coarse) {
    .size,
    .turn {
      stroke-width: 3;
      transform-box: fill-box;
      transform-origin: center;
      scale: 1.6;
    }
  }
</style>

<script lang="ts">
  import { onMount } from 'svelte';
  import { fade, fly, slide } from 'svelte/transition';
  import { language, say, t } from './lib/i18n.svelte';
  import { Room, calm, type View } from './lib/scene';
  import { studio } from './lib/state.svelte';
  import { store, type Wall } from './lib/store';
  import { update, watchForUpdates } from './lib/update.svelte';
  import Choice from './ui/Choice.svelte';
  import Guide from './ui/Guide.svelte';
  import Imprint, { LEGAL } from './ui/Imprint.svelte';
  import icon from '../../branding/icon.svg?inline';
  import Icon, { type IconName } from './ui/Icon.svelte';
  import Language from './ui/Language.svelte';
  import LampTab from './ui/LampTab.svelte';
  import Lamps from './ui/Lamps.svelte';
  import News, { seen, unseen } from './ui/News.svelte';
  import PictureTab from './ui/PictureTab.svelte';
  import Placer from './ui/Placer.svelte';
  import PrintTab from './ui/PrintTab.svelte';
  import Trouble from './ui/Trouble.svelte';
  import WallPhoto from './ui/WallPhoto.svelte';

  type Tab = 'picture' | 'lamp' | 'print';

  let canvas: HTMLCanvasElement;
  let panel: HTMLElement;
  let room = $state.raw<Room>();
  let noGraphics = $state(false);
  let tick = $state(0);
  let tab = $state<Tab>('picture');
  let view = $state<View>('room');
  let on = $state(true);
  let dark = $state(localStorage.getItem('shadowgrove-theme') !== 'light');
  let dropping = $state(false);
  let showBridges = $state(false);
  let ready = $state(false);
  /** The build guide is open. */
  let building = $state(false);
  let open = $state<'' | 'imprint' | 'lamps' | 'news' | 'trouble' | 'wall'>('');
  const shut = () => (open = '');
  const news = () => {
    open = 'news';
    fresh = false;
  };
  let wall = $state.raw<Wall | null>(null);
  // Who is here for the first time has missed nothing.
  if (!localStorage.getItem('shadowgrove-theme')) seen();
  let fresh = $state(unseen());
  let later = $state(false);

  const ms = (v: number) => (calm() ? 0 : v);
  const report = $derived(studio.shade?.report);

  interface Check {
    id: string;
    level: 'good' | 'info' | 'warn';
    icon: IconName;
    text: string;
    act?: { label: string; go: () => void };
  }

  const checks = $derived.by((): Check[] => {
    if (!report || !studio.shade) return [];
    const out: Check[] = [];
    const parts = [...studio.shade.parts, ...(studio.base?.parts ?? [])];
    const pct = (v: number) => `${Math.max(1, Math.round(v * 100))} %`;
    if (report.loose > 0)
      out.push({
        id: 'loose',
        level: 'warn',
        icon: 'alert',
        text: t(report.loose === 1 ? '1 bit is loose and would fall off.' : '{0} bits are loose and would fall off.', report.loose),
        act: {
          label: t('Add bridges'),
          go: () => {
            studio.spec.bridges = true;
            studio.changed();
          },
        },
      });
    const big = parts.find((p) => p.group !== 'loose' && !p.fits);
    if (big) out.push({ id: 'big', level: 'warn', icon: 'alert', text: t('{0} is larger than your printer\'s bed.', say(big.name)) });
    if (parts.some((p) => p.group !== 'loose' && !p.closed))
      out.push({ id: 'open', level: 'warn', icon: 'alert', text: t('A part has a hole in its surface. Change the thinnest line a little.') });
    if (report.out_of_reach > 0.01)
      out.push({
        id: 'reach',
        level: 'info',
        icon: 'fit',
        text: t('Cropped: {0} of the picture lies beyond the light. Fine if you want it so.', pct(report.out_of_reach)),
        act: { label: t('Fit to lamp'), go: fit },
      });
    if (report.behind_base > 0.45 && studio.spec.cover_picture === 'none')
      out.push({ id: 'behind', level: 'info', icon: 'alert', text: t('The lamp itself covers {0} of the picture. Make it larger or move it.', pct(report.behind_base)) });
    if (report.weak > 0)
      out.push({
        id: 'weak',
        level: 'warn',
        icon: 'alert',
        text: `${t(report.weak === 1 ? '1 heavy piece hangs on too little.' : '{0} heavy pieces hang on too little.', report.weak)} ${t('Make the bridges wider or the wall thicker, or let them hold less.')}`,
      });
    const ties = report.bridges.length - report.braces;
    if (report.bridges.length > 0)
      out.push({
        id: 'bridges',
        level: 'info',
        icon: 'bridge',
        text: [
          ties > 0 && t(ties === 1 ? '1 loose bit is held by a bridge.' : '{0} loose bits are held by bridges.', ties),
          report.braces > 0 && t(report.braces === 1 ? '1 more bar shares the weight.' : '{0} more bars share the weight.', report.braces),
        ].filter(Boolean).join(' '),
        act: { label: showBridges ? t('Hide them') : t('Show them'), go: () => (showBridges = !showBridges) },
      });
    for (const n of studio.base?.notes ?? []) out.push({ id: n, level: 'info', icon: 'alert', text: say(n) });
    if (!out.some((c) => c.level === 'warn')) out.unshift({ id: 'good', level: 'good', icon: 'check', text: t('Ready to print: every piece holds together.') });
    return out;
  });

  /** As large as the lamp can show it, round its middle. */
  function fit() {
    const p = studio.spec.placement;
    if (!report || !studio.ink) return;
    const radius = (l: [number, number][], pick: (...v: number[]) => number) => pick(...l.map(([x, y]) => Math.hypot(x, y)));
    const far = radius(report.reach, Math.min);
    if (p.layout === 'ring') {
      const near = studio.spec.mode === 'ceiling' ? 0 : radius(report.dead_zone, Math.max);
      p.ring_height = Math.round((far - near) * (studio.spec.mode === 'ceiling' ? 0.7 : 0.96));
    } else {
      p.x = p.y = 0;
      p.width = Math.floor((2 * far * 0.97) / Math.max(1, studio.ink.h / studio.ink.w));
    }
    studio.changed();
  }

  let ghost: HTMLCanvasElement;
  /** What was on screen fades away over what comes next: all that changes at once blends. */
  function blend() {
    if (calm() || !ready) return;
    [ghost.width, ghost.height] = [canvas.width, canvas.height];
    ghost.getContext('2d')!.drawImage(canvas, 0, 0);
    ghost.getAnimations().forEach((a) => a.cancel());
    ghost.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 380, easing: 'ease-in-out' });
  }

  async function hang(w: Wall | null) {
    wall = w;
    const b = w && (await createImageBitmap(w.photo));
    if (!w || !b) return room?.setPhoto(null);
    const [x, y] = [(w.to[0] - w.from[0]) * b.width, (w.to[1] - w.from[1]) * b.height];
    room?.setPhoto(b, [w.lamp[0] * b.width, w.lamp[1] * b.height], Math.hypot(x, y) / w.length);
  }

  /** A small picture of what is on screen, without what lies under the sidebar. */
  async function face(): Promise<Blob | null> {
    const whole = await room?.snapshot();
    if (!whole) return null;
    const b = await createImageBitmap(whole);
    const k = b.width / canvas.clientWidth;
    const p = panel.getBoundingClientRect();
    const below = innerWidth < 820;
    const [left, high] = [below ? 0 : p.right * k, below ? p.top * k : b.height];
    const side = Math.min((b.width - left) / 4, high / 3) * 0.86;
    const c = new OffscreenCanvas(400, 300);
    c.getContext('2d')!.drawImage(b, left + (b.width - left) / 2 - side * 2, high / 2 - side * 1.5, side * 4, side * 3, 0, 0, 400, 300);
    b.close();
    return c.convertToBlob({ type: 'image/jpeg', quality: 0.85 });
  }

  const AGAIN = 'shadowgrove-again';
  async function reload() {
    await studio.noteNow();
    // Also when nothing is new here: another tab may have kept its own lamp since.
    await studio.save();
    sessionStorage.setItem(AGAIN, '1');
    location.reload();
  }

  function press() {
    on = !on;
    room?.setOn(on);
  }

  function show(v: View) {
    view = v;
    room?.setView(v);
  }

  function pick(t: Tab) {
    // The print tab is about the parts, the others about the light.
    if (t === 'print' && tab !== 'print') show('parts');
    else if (t !== 'print' && view === 'parts') show('room');
    tab = t;
  }

  $effect(() => {
    document.documentElement.dataset.theme = dark ? 'dark' : 'light';
    localStorage.setItem('shadowgrove-theme', dark ? 'dark' : 'light');
    room?.setDark(dark);
  });
  $effect(() => {
    document.documentElement.lang = language.tag;
  });
  const bridgeLines = $derived.by(() => {
    void tick;
    return room && report && showBridges && view !== 'parts' ? report.bridges.flatMap((b) => room!.bridgeLines(b)) : [];
  });

  function keys(e: KeyboardEvent) {
    const typing = (e.target instanceof HTMLInputElement && e.target.type === 'text') || e.target instanceof HTMLTextAreaElement;
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z' && !typing) {
      e.preventDefault();
      void (e.shiftKey ? studio.redo() : studio.undo());
    } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'y' && !typing) {
      e.preventDefault();
      void studio.redo();
    }
  }

  let openProject: HTMLInputElement;

  onMount(() => {
    try {
      room = new Room(canvas);
    } catch {
      noGraphics = true;
    }
    const r = room;
    if (r) {
      r.onframe = () => tick++;
      r.onswitch = press;
      studio.onaim = (spec, ink) => {
        r.aim(spec, ink);
        ready = true;
      };
      studio.onleap = blend;
      studio.onbuilt = (kind, built) => r.setBuilt(kind, built);
    }
    void studio.start();
    store.get<Wall>('wall').then((w) => w && hang(w)).catch(() => {});
    watchForUpdates();
    if (sessionStorage.getItem(AGAIN)) {
      sessionStorage.removeItem(AGAIN);
      news();
    }
    const size = () => {
      const p = panel.getBoundingClientRect();
      const below = innerWidth < 820;
      r?.resize(below ? 0 : p.right, below ? innerHeight - p.top : 0);
    };
    const watch = new ResizeObserver(size);
    watch.observe(document.body);
    watch.observe(panel);
    return () => {
      watch.disconnect();
      r?.dispose();
    };
  });
</script>

<!-- Here and not in index.html, so that the icon stays inside the one file. -->
<svelte:head><link rel="icon" type="image/svg+xml" href={icon} /></svelte:head>

<svelte:window
  onpagehide={() => void studio.noteNow()}
  onkeydown={keys}
  ondragenter={(e) => e.preventDefault()}
  ondragover={(e) => {
    e.preventDefault();
    // Without it some systems show a no-entry sign, though the file can be dropped.
    if (e.dataTransfer) e.dataTransfer.dropEffect = 'copy';
    dropping = !!e.dataTransfer?.types.includes('Files');
  }}
  ondragleave={(e) => {
    if (!e.relatedTarget) dropping = false;
  }}
  ondrop={(e) => {
    const taken = e.defaultPrevented;
    e.preventDefault();
    dropping = false;
    if (!taken) void studio.openAll(e.dataTransfer?.files);
  }}
  onpaste={(e) => {
    const file = [...(e.clipboardData?.files ?? [])].find((f) => f.type.startsWith('image/'));
    // Some programs hand over a picture of copied text as well: in a field the text is meant.
    const field = e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement;
    if (!file || open || building || (field && e.clipboardData?.types.includes('text/plain'))) return;
    e.preventDefault();
    void studio.open(file);
  }}
/>

<main>
  <div class="stage">
    <canvas bind:this={canvas} aria-label={t('The lamp and its shadow. Drag to look round, scroll to come closer.')}></canvas>
    <canvas class="ghost" bind:this={ghost} aria-hidden="true"></canvas>
    {#if room && ready && tab === 'picture' && view !== 'parts' && on}<Placer {room} {tick} />{/if}
    {#if bridgeLines.length}
      <svg class="bridges" aria-hidden="true" transition:fade={{ duration: ms(160) }}>
        {#each bridgeLines as [a, b], i (i)}<line x1={a[0]} y1={a[1]} x2={b[0]} y2={b[1]} />{/each}
      </svg>
    {/if}
    {#if !ready && !noGraphics}
      <p class="wait" transition:fade={{ duration: ms(300) }}><img src={icon} width="104" height="104" alt="" />{t('Lighting the lamp…')}</p>
    {/if}
    {#if noGraphics}
      <p class="wait">{t('Your browser cannot show 3D graphics here. The lamp is still worked out and can be downloaded.')}</p>
    {/if}
  </div>

  <aside bind:this={panel} aria-label={t('Settings')}>
    <header>
      <h1>
        <img class={{ on }} src={icon} width="36" height="36" alt="" />
        Shadowgrove
      </h1>
      <div class="tools">
        <button class="tool" title={t('Undo (Ctrl+Z)')} aria-label={t('Undo')} disabled={!studio.past.length} onclick={studio.undo}><Icon name="undo" /></button>
        <button class="tool" title={t('Redo (Ctrl+Shift+Z)')} aria-label={t('Redo')} disabled={!studio.future.length} onclick={studio.redo}><Icon name="redo" /></button>
        <button class="tool" title={t('My lamps')} aria-label={t('My lamps')} onclick={() => (open = 'lamps')}><Icon name="lamps" /></button>
        <button class="tool" title={t('Open a project')} aria-label={t('Open a project')} onclick={() => openProject.click()}><Icon name="folder" /></button>
        <button class="tool" title={t('Save the project')} aria-label={t('Save the project')} onclick={() => studio.saveProject()}><Icon name="save" /></button>
        <input
          bind:this={openProject}
          type="file"
          accept=".json"
          hidden
          onchange={(e) => {
            const f = e.currentTarget.files?.[0];
            if (f) void studio.open(f);
            e.currentTarget.value = '';
          }}
        />
      </div>
    </header>
    <Choice
      label={t('Step')}
      hidden
      value={tab}
      options={[
        { value: 'picture', label: t('Picture') },
        { value: 'lamp', label: t('Lamp') },
        { value: 'print', label: t('Print') },
      ]}
      onpick={pick}
    />
    <div class="scroll">
      {#key tab}
        <div class="tab" in:fly={{ y: ms(12), duration: ms(260) }}>
          {#if tab === 'picture'}<PictureTab onfit={fit} />{:else if tab === 'lamp'}<LampTab onwall={() => (open = 'wall')} />{:else}<PrintTab onneeds={() => (building = true)} />{/if}
        </div>
      {/key}
    </div>
    <ul class="checks" aria-live="polite" aria-label={t('Checks')}>
      {#if studio.error}
        <li class="warn" transition:slide={{ duration: ms(200) }}><Icon name="alert" size={18} /><span>{t(studio.error)}</span></li>
      {/if}
      {#each checks as c (c.id)}
        <li class={c.level} transition:slide={{ duration: ms(200) }}>
          <Icon name={c.icon} size={18} /><span>{c.text}</span>
          {#if c.act}<button onclick={c.act.go}>{c.act.label}</button>{/if}
        </li>
      {/each}
    </ul>
    <div class={['work', { busy: studio.busy }]}></div>
  </aside>

  <nav aria-label={t('View')}>
    <Choice
      label={t('View')}
      hidden
      value={view}
      options={[
        { value: 'room', label: t('Room') },
        { value: 'front', label: studio.spec.mode === 'ceiling' ? t('Below') : t('Front') },
        { value: 'parts', label: t('Parts') },
      ]}
      onpick={show}
    />
  </nav>

  <div class="corner">
    <button class={['tool big lamp', { on }]} aria-pressed={on} title={t('Switch the lamp on or off')} onclick={press}><Icon name="power" size={22} /><span class="sr">{t('Lamp')}</span></button>
    <button class="tool big" title={dark ? t('Day') : t('Evening')} aria-label={dark ? t('Change to daylight') : t('Change to evening')} onclick={() => (dark = !dark)}>
      {#key dark}<span in:fly={{ y: ms(10), duration: ms(240) }}><Icon name={dark ? 'sun' : 'moon'} size={22} /></span>{/key}
    </button>
    <button class="tool big" title={t('Save this view as a picture')} aria-label={t('Save this view as a picture')} disabled={!ready} onclick={async () => studio.savePicture((await room?.snapshot()) ?? null)}><Icon name="camera" size={22} /></button>
    <Language />
  </div>

  <div class="foot">
    <button class="pill main" disabled={!studio.shade || !studio.base} onclick={() => (building = true)}><Icon name="build" />{t('How to build')}</button>
    <a class="pill small" href="https://ko-fi.com/rec0il" target="_blank" rel="noopener" title={t('Support Shadowgrove on Ko-fi')}><Icon name="cup" /><span>{t('Support on Ko-fi')}</span></a>
    <button class={['pill small', { fresh }]} title={t('What\'s new')} onclick={news}><Icon name="news" /><span>{t('What\'s new')}</span></button>
    <button class="pill small" title={t('Something wrong?')} onclick={() => (open = 'trouble')}><Icon name="ladybug" /><span>{t('Something wrong?')}</span></button>
    <button class="pill legal" title={t('Safety')} onclick={() => (open = 'imprint')}><Icon name="shield" /><span><span class="word">{t('Safety')}{#if LEGAL}{', '}{/if}</span>{#if LEGAL}<span lang="de">Impressum &amp; Datenschutz</span>{/if}</span></button>
  </div>

  {#if building && studio.base && studio.shade}
    <Guide base={studio.base} shade={studio.shade} extent={room?.extent() ?? 300} {dark} onclose={() => (building = false)} />
  {/if}

  {#if open === 'imprint'}<Imprint onclose={shut} />
  {:else if open === 'lamps'}<Lamps {face} onclose={shut} />
  {:else if open === 'news'}<News onclose={shut} />
  {:else if open === 'trouble'}<Trouble onclose={shut} />
  {:else if open === 'wall'}<WallPhoto {wall} onpick={(w) => void hang(w).then(() => show(w ? 'front' : view))} onclose={shut} />{/if}

  {#if update.ready && !later}
    <p class="update" role="status" transition:fly={{ y: ms(-16), duration: ms(260) }}>
      <span>{t('There is a new version. Your lamp stays as it is.')}</span>
      <button class="button main" onclick={reload}>{t('Get it')}</button>
      <button class="tool" aria-label={t('Later')} title={t('Later')} onclick={() => (later = true)}><Icon name="close" size={18} /></button>
    </p>
  {/if}

  {#if studio.message}
    <p class="toast" role="status" popover="manual" {@attach (e) => e.showPopover()} transition:fly={{ y: ms(16), duration: ms(260) }}>{studio.message}</p>
  {/if}
  {#if dropping}
    <div class="dropping" transition:fade={{ duration: ms(140) }}><p>{t('Drop one or more pictures')}</p></div>
  {/if}
</main>

<style>
  main,
  .stage {
    position: absolute;
    inset: 0;
    overflow: hidden;
  }
  canvas {
    display: block;
    width: 100%;
    height: 100%;
    touch-action: none;
  }
  .ghost {
    position: absolute;
    inset: 0;
    opacity: 0;
    pointer-events: none;
  }
  .bridges {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
  .bridges line {
    stroke: #ff7a4d;
    stroke-width: 4;
    stroke-linecap: round;
  }
  aside {
    position: absolute;
    inset: 14px auto 14px 14px;
    width: 372px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 16px 16px 0;
    background: var(--panel);
    border-radius: 20px;
    box-shadow: var(--shadow);
    overflow: hidden;
  }
  aside > header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  h1 {
    display: flex;
    align-items: center;
    gap: 9px;
    margin: 0;
    font-size: 22px;
    font-weight: 600;
    letter-spacing: -0.01em;
  }
  h1 img {
    filter: brightness(0.55) saturate(0.6);
    transition: filter 500ms;
  }
  h1 img.on {
    filter: none;
  }
  .tools {
    display: flex;
  }
  .tool span {
    display: grid;
  }
  .tool {
    display: grid;
    place-items: center;
    width: 31px;
    height: 36px;
    border-radius: 10px;
    color: var(--soft);
    transition: background var(--quick), color var(--quick), transform var(--quick);
  }
  .tool:hover:not(:disabled) {
    background: var(--raised);
    color: var(--text);
  }
  .tool:active:not(:disabled) {
    transform: scale(0.92);
  }
  .scroll {
    /* Holds the hidden inputs: else they stay behind when it scrolls, and a click slides the sidebar away. */
    position: relative;
    flex: 1;
    min-height: 0;
    overflow: hidden auto;
    margin: 0 -16px;
    padding: 2px 16px 18px;
    scrollbar-width: thin;
    scrollbar-color: var(--line) transparent;
  }
  .tab {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 22px;
  }
  .checks {
    list-style: none;
    margin: 0 -16px;
    padding: 6px 16px 10px;
    border-top: 1px solid var(--line);
    font-size: 13px;
  }
  .checks li {
    display: flex;
    align-items: center;
    gap: 9px;
    min-height: 32px;
    color: var(--soft);
  }
  .checks span {
    text-wrap: pretty;
  }
  .checks .good :global(svg) {
    color: var(--good);
  }
  .checks .warn {
    color: var(--warn);
  }
  .checks button {
    margin-left: auto;
    padding: 5px 9px;
    border-radius: 8px;
    white-space: nowrap;
    font-weight: 600;
    color: var(--key);
    transition: background var(--quick);
  }
  .checks button:hover {
    background: var(--raised);
  }
  .work {
    position: absolute;
    inset: auto 0 0;
    height: 2px;
    background: var(--lamp);
    transform-origin: left;
    opacity: 0;
    transition: opacity 300ms 120ms;
  }
  .work.busy {
    opacity: 1;
    animation: work 900ms ease-in-out infinite;
  }
  @keyframes work {
    from {
      transform: translateX(-100%);
    }
    to {
      transform: translateX(100%);
    }
  }
  nav {
    position: absolute;
    top: 14px;
    left: calc(50% + 193px);
    width: 270px;
    translate: -50%;
    border-radius: 14px;
    background: var(--panel);
    padding: 3px;
    box-shadow: var(--shadow);
  }
  nav :global(.track) {
    background: none;
  }
  .corner {
    position: absolute;
    top: 14px;
    right: 14px;
    display: flex;
    gap: 2px;
    padding: 4px;
    border-radius: 14px;
    background: var(--panel);
    box-shadow: var(--shadow);
  }
  .big {
    width: 42px;
    height: 40px;
  }
  .lamp.on {
    color: var(--lamp);
  }
  .foot {
    position: absolute;
    right: 14px;
    bottom: 14px;
    display: flex;
    gap: 8px;
  }
  .pill {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 40px;
    padding: 0 14px 0 11px;
    border-radius: 14px;
    background: var(--panel);
    box-shadow: var(--shadow);
    color: var(--soft);
    font-weight: 550;
    text-decoration: none;
    transition: color var(--quick);
  }
  /* Something in there has not been read yet. */
  .pill.fresh {
    position: relative;
  }
  .pill.fresh::after {
    content: '';
    position: absolute;
    top: 5px;
    left: 26px;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--lamp);
  }
  .update {
    position: absolute;
    top: 74px;
    left: calc(50% + 193px);
    translate: -50%;
    display: flex;
    align-items: center;
    gap: 12px;
    width: max-content;
    max-width: min(calc(100vw - 20px), 520px);
    padding: 8px 8px 8px 16px;
    border-radius: 14px;
    background: var(--panel);
    box-shadow: var(--shadow);
    text-wrap: pretty;
  }
  .update .button {
    min-height: 36px;
  }
  .pill:hover:not(:disabled) {
    color: var(--text);
  }
  .pill.main,
  .pill.main:hover:not(:disabled) {
    background: var(--facets);
    color: var(--on-key);
  }
  .pill.main:hover:not(:disabled) {
    filter: brightness(1.07);
  }
  /* A popover, so that it also lies over an open window. */
  .toast {
    inset: auto auto 26px calc(50% + 193px);
    margin: 0;
    border: 0;
    translate: -50%;
    max-width: min(90vw, 460px);
    padding: 11px 18px;
    border-radius: 12px;
    background: var(--text);
    color: var(--ground);
    font-weight: 550;
    box-shadow: var(--shadow);
  }
  .wait {
    position: absolute;
    top: 50%;
    left: calc(50% + 193px);
    translate: -50% -50%;
    display: grid;
    justify-items: center;
    gap: 14px;
    max-width: 320px;
    text-align: center;
    color: var(--soft);
  }
  .wait img {
    animation: glow 1.2s ease-in-out infinite alternate;
  }
  @keyframes glow {
    from {
      filter: brightness(0.45) saturate(0.6);
    }
  }
  .dropping {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    background: color-mix(in oklab, var(--ground), transparent 25%);
    pointer-events: none;
  }
  .dropping p {
    padding: 26px 44px;
    border: 2px dashed var(--key);
    border-radius: 20px;
    background: var(--panel);
    font-size: 20px;
    font-weight: 620;
  }
  /* Narrow windows: the row at the bottom and the views stay clear of the sidebar. */
  @media (min-width: 820px) and (max-width: 1279px) {
    .foot {
      max-width: calc(100% - 414px);
    }
    .pill.main {
      white-space: nowrap;
    }
    .pill.small span {
      position: absolute;
      clip-path: inset(50%);
    }
  }
  @media (min-width: 820px) and (max-width: 1059px) {
    .foot,
    .pill {
      gap: 6px;
    }
    .pill {
      padding: 0 9px 0 8px;
    }
    nav {
      left: 400px;
      width: 210px;
      translate: none;
    }
  }
  @media (max-width: 819px) {
    aside {
      inset: 46% 0 0;
      width: auto;
      gap: 10px;
      border-radius: 20px 20px 0 0;
    }
    nav {
      left: 10px;
      top: 10px;
      /* Up to the buttons beside it. */
      width: calc(100vw - 180px);
      translate: none;
    }
    /* Three names in any language. */
    nav :global(label) {
      font-size: 12px;
    }
    .corner {
      top: 10px;
      right: 10px;
    }
    .big {
      width: 34px;
    }
    .foot {
      left: 10px;
      right: 10px;
      bottom: calc(54% + 10px);
      justify-content: space-between;
    }
    .foot,
    .pill {
      gap: 6px;
    }
    .pill {
      padding: 0 9px 0 8px;
    }
    .pill.small span {
      position: absolute;
      clip-path: inset(50%);
    }
    .pill.main {
      white-space: nowrap;
    }
    /* The shield stands for the word here. */
    .legal .word {
      position: absolute;
      clip-path: inset(50%);
    }
    .foot {
      gap: 4px;
    }
    .legal {
      gap: 3px;
      padding: 0 5px;
      font-size: 11px;
      line-height: 1.3;
    }
    .legal :global(svg) {
      width: 15px;
      flex: none;
    }
    .update {
      left: 50%;
      top: 64px;
    }
    .checks {
      flex: none;
      max-height: 80px;
      overflow-y: auto;
    }
    .toast,
    .wait {
      left: 50%;
    }
    .wait {
      top: 27%;
    }
  }
  /* The smallest phones: the name says enough. */
  @media (max-width: 385px) {
    .pill.main {
      padding: 0 12px;
    }
    .pill.main :global(svg) {
      display: none;
    }
    h1 {
      font-size: 20px;
    }
  }
</style>

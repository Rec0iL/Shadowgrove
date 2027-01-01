<script lang="ts">
  import { onMount } from 'svelte';
  import { flip } from 'svelte/animate';
  import { language, t } from '../lib/i18n.svelte';
  import { title } from '../lib/names';
  import { calm } from '../lib/scene';
  import { studio } from '../lib/state.svelte';
  import { store, type Kept } from '../lib/store';
  import Dialog from './Dialog.svelte';
  import Icon from './Icon.svelte';

  let { face, onclose }: { face: () => Promise<Blob | null>; onclose: () => void } = $props();

  let lamps = $state.raw<Kept[]>([]);
  let asking = $state('');
  let busy = $state(false);
  let dialog: Dialog;
  const faces = new Map<string, string>();
  const now = $derived(lamps.find((l) => l.id === studio.lamp));
  const day = $derived(new Intl.DateTimeFormat(language.tag, { dateStyle: 'medium' }));
  const same = (l: Kept) => l.text === studio.project;

  onMount(() => {
    void load();
    return () => faces.forEach((u) => URL.revokeObjectURL(u));
  });

  async function guarded(f: () => Promise<void>) {
    busy = true;
    try {
      await f();
    } catch {
      studio.say(t('This browser cannot keep lamps here. Save the project as a file instead.'));
    }
    busy = false;
  }
  const load = () =>
    guarded(async () => {
      lamps = (await store.all<Kept>('lamp:')).sort((a, b) => b.when - a.when);
    });
  function picture(l: Kept) {
    const key = `${l.id} ${l.when}`;
    if (l.face && !faces.has(key)) faces.set(key, URL.createObjectURL(l.face));
    return faces.get(key);
  }

  const keep = (old?: Kept) =>
    guarded(async () => {
      const id = old?.id ?? crypto.getRandomValues(new Uint32Array(2)).join('');
      const name = old?.name ?? title(studio.layers.at(-1)!.source).replace(/\.\w{2,4}$/, '').slice(0, 60);
      await store.set(`lamp:${id}`, { id, name, when: Date.now(), face: await face(), text: studio.project } satisfies Kept);
      studio.setLamp(id);
      await load();
    });
  const rename = (l: Kept, name: string) =>
    guarded(async () => {
      if (name.trim()) await store.set(`lamp:${l.id}`, { ...l, name: name.trim() });
      await load();
    });
  const drop = (l: Kept) =>
    guarded(async () => {
      await store.drop(`lamp:${l.id}`);
      if (studio.lamp === l.id) studio.setLamp('');
      asking = '';
      await load();
    });
  async function open(l: Kept) {
    if (await studio.openKept(l)) dialog.close();
  }
</script>

<Dialog bind:this={dialog} title={t('My lamps')} wide {onclose}>
  <p class="note">{t('They are kept in this browser, on this device only. To have one elsewhere too, save its project as a file.')}</p>
  <div class="do">
    {#if now && !same(now)}<button class="button main" disabled={busy} onclick={() => keep(now)}><Icon name="check" size={18} /> {t('Save the changes to “{0}”', now.name)}</button>{/if}
    <button class={['button', { main: !now }]} disabled={busy || (!!now && same(now))} onclick={() => keep()}><Icon name="plus" size={18} /> {now ? t('Keep as another lamp') : t('Keep this lamp')}</button>
  </div>
  {#if lamps.length}
    <ul>
      {#each lamps as l (l.id)}
        <li class={{ on: l.id === studio.lamp }} animate:flip={{ duration: calm() ? 0 : 220 }}>
          <button class="face" aria-label={t('Open {0}', l.name)} onclick={() => open(l)}>
            {#if picture(l)}<img src={picture(l)} alt="" />{:else}<Icon name="lamps" size={34} />{/if}
          </button>
          {#if asking === l.id}
            <div class="ask">
              <button class="button danger" onclick={() => drop(l)}>{t('Delete')}</button>
              <button class="button" {@attach (b) => b.focus()} onclick={() => (asking = '')}>{t('Keep')}</button>
            </div>
          {:else}
            <div class="name">
              <input type="text" aria-label={t('Name')} maxlength="60" value={l.name} onchange={(e) => rename(l, e.currentTarget.value)} />
              <button class="icon" aria-label={t('Delete {0}', l.name)} title={t('Delete')} onclick={() => (asking = l.id)}><Icon name="close" size={18} /></button>
            </div>
          {/if}
          <small class="note">{day.format(l.when)}</small>
        </li>
      {/each}
    </ul>
  {/if}
</Dialog>

<style>
  .do {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin: 8px 0 12px;
  }
  .do .button {
    max-width: 100%;
    overflow-wrap: anywhere;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 14px;
  }
  li {
    min-width: 0;
  }
  .face {
    display: grid;
    place-items: center;
    width: 100%;
    aspect-ratio: 4 / 3;
    border-radius: 12px;
    overflow: hidden;
    background: var(--raised);
    color: var(--soft);
    transition: transform var(--quick), box-shadow var(--quick);
  }
  .face:hover {
    transform: scale(1.02);
  }
  .on .face {
    box-shadow: 0 0 0 2px var(--key);
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .name,
  .ask {
    display: flex;
    align-items: center;
    gap: 4px;
    min-height: 38px;
    margin-top: 4px;
  }
  .ask .button {
    flex: 1;
    min-width: 0;
    min-height: 32px;
    padding: 0 6px;
    font-size: 13px;
  }
  .danger {
    color: var(--warn);
  }
  input {
    flex: 1;
    min-width: 0;
    padding: 4px 2px;
    font-weight: 600;
    text-overflow: ellipsis;
    background: none;
    border: 0;
    border-bottom: 1px solid transparent;
  }
  input:hover {
    border-color: var(--line);
  }
  input:focus {
    outline: 0;
    border-color: var(--key);
  }
  .icon {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    color: var(--soft);
  }
  .icon:hover {
    color: var(--text);
  }
</style>

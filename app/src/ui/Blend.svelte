<script lang="ts">
  import { t } from '../lib/i18n.svelte';
  import type { Joins } from '../lib/types';

  let { value, onpick }: { value: Joins; onpick: (v: Joins) => void } = $props();

  const WAYS: { is: Joins; label: string; text: string }[] = $derived([
    { is: 'adds', label: t('Add shadow'), text: t('Dark where either of them is dark.') },
    { is: 'lights', label: t('Add light'), text: t('Light where either of them is light: for light pictures on a dark wall.') },
    { is: 'cuts', label: t('Cut out'), text: t('Its dark parts become light in the shadow behind it.') },
    { is: 'either', label: t('Either one'), text: t('Dark where only one of them is dark. Where both are, light comes through.') },
    { is: 'covers', label: t('Cover it'), text: t('Inside its frame only this picture counts.') },
  ]);
  const disc = (x: number, y: number) => `M${x - 8} ${y}a8 8 0 1 0 16 0a8 8 0 1 0 -16 0z`;
  const [BACK, FRONT] = [disc(12, 13), disc(20, 19)];
</script>

<fieldset>
  <legend>{t('With what is behind it')}</legend>
  <div>
    {#each WAYS as w (w.is)}
      <label class={{ on: w.is === value }}>
        <input class="sr" type="radio" name="blend" checked={w.is === value} onchange={() => onpick(w.is)} />
        <svg viewBox="0 0 32 32" aria-hidden="true">
          <rect class={w.is === 'lights' ? 'dark' : 'light'} width="32" height="32" rx="5" />
          {#if w.is === 'either'}<path class="dark" fill-rule="evenodd" d={BACK + FRONT} />
          {:else}
            <path class={w.is === 'lights' ? 'light' : 'dark'} d={BACK} />
            {#if w.is === 'covers'}<rect class="light" x="11" y="10" width="18" height="18" />{/if}
            <path class={w.is === 'lights' || w.is === 'cuts' ? 'light' : 'dark'} d={FRONT} />
          {/if}
        </svg>
        {w.label}
      </label>
    {/each}
  </div>
  <p class="note">{WAYS.find((w) => w.is === value)?.text}</p>
</fieldset>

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
  div {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 6px;
  }
  label {
    display: grid;
    justify-items: center;
    align-content: start;
    gap: 5px;
    padding: 8px 4px 6px;
    border-radius: 10px;
    font-size: 12px;
    text-align: center;
    color: var(--soft);
    background: var(--raised);
    cursor: pointer;
    transition: color var(--quick), box-shadow var(--quick);
  }
  label:hover,
  .on {
    color: var(--text);
  }
  .on {
    box-shadow: inset 0 0 0 2px var(--key);
  }
  label:has(:focus-visible) {
    outline: 2px solid var(--text);
    outline-offset: 2px;
  }
  svg {
    width: 38px;
    height: 38px;
  }
  .light {
    fill: #f6b766;
  }
  .dark {
    fill: #1d191f;
  }
  .note {
    margin-top: 6px;
  }
</style>

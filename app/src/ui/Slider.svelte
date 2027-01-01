<script lang="ts">
  import { t } from '../lib/i18n.svelte';

  let {
    label,
    value = $bindable(),
    min,
    max,
    step = 1,
    unit = '',
    show = (v: number) => v,
    read = (v: number) => v,
    hint = '',
    onchange,
  }: {
    label: string;
    value: number;
    min: number;
    max: number;
    step?: number;
    unit?: string;
    /** From the stored value to the number shown, and back. */
    show?: (v: number) => number;
    read?: (v: number) => number;
    hint?: string;
    onchange: (live: boolean) => void;
  } = $props();

  const id = $props.id();
  const digits = $derived(Math.max(0, -Math.floor(Math.log10(step) + 1e-9)));
  const shown = $derived(show(value));
  const fill = $derived(Math.min(Math.max((shown - min) / (max - min), 0), 1) * 100);

  function typed(e: Event & { currentTarget: HTMLInputElement }) {
    const v = Number(e.currentTarget.value.replace(',', '.'));
    if (e.currentTarget.value.trim() !== '' && Number.isFinite(v)) {
      value = read(Math.min(Math.max(v, min), max));
      onchange(false);
    }
    e.currentTarget.value = shown.toFixed(digits);
  }
</script>

<div class="slider">
  <label for={id}>{label}</label>
  <span class="number">
    <input
      type="text"
      inputmode="decimal"
      aria-label={t('{0}, exact value', label)}
      value={shown.toFixed(digits)}
      onchange={typed}
      onfocus={(e) => e.currentTarget.select()}
      onkeydown={(e) => e.key === 'Enter' && e.currentTarget.blur()}
      style:width="{Math.max(shown.toFixed(digits).length, 2) + 1.2}ch"
    />{unit}
  </span>
  <input
    {id}
    type="range"
    {min}
    {max}
    {step}
    value={shown}
    style:--fill="{fill}%"
    aria-describedby={hint ? `${id}-hint` : undefined}
    oninput={(e) => {
      value = read(e.currentTarget.valueAsNumber);
      onchange(true);
    }}
    onchange={() => onchange(false)}
  />
  {#if hint}<p id="{id}-hint" class="note">{hint}</p>{/if}
</div>

<style>
  .slider {
    display: grid;
    grid-template-columns: 1fr auto;
    align-items: baseline;
  }
  .number {
    color: var(--soft);
    font-variant-numeric: tabular-nums;
  }
  .number input {
    text-align: right;
    border: 0;
    border-bottom: 1px solid transparent;
    background: none;
    color: var(--text);
    padding: 2px 3px;
    transition: border-color var(--quick);
  }
  .number input:hover {
    border-color: var(--line);
  }
  .number input:focus {
    outline: 0;
    border-color: var(--key);
  }
  input[type='range'],
  .note {
    grid-column: 1 / -1;
  }
  input[type='range'] {
    appearance: none;
    width: 100%;
    height: 28px;
    margin: 0;
    background: none;
    cursor: pointer;
    --track: linear-gradient(to right, var(--key) var(--fill), var(--line) var(--fill));
  }
  input[type='range']::-webkit-slider-runnable-track {
    height: 4px;
    border-radius: 2px;
    background: var(--track);
  }
  input[type='range']::-moz-range-track {
    height: 4px;
    border-radius: 2px;
    background: var(--track);
  }
  input[type='range']::-webkit-slider-thumb {
    appearance: none;
    width: 18px;
    height: 18px;
    margin-top: -7px;
    border-radius: 50%;
    background: var(--text);
    box-shadow: 0 0 0 0 color-mix(in oklab, var(--key), transparent 65%);
    transition: box-shadow var(--quick), background var(--quick);
  }
  input[type='range']::-moz-range-thumb {
    width: 18px;
    height: 18px;
    border: 0;
    border-radius: 50%;
    background: var(--text);
  }
  input[type='range']:hover::-webkit-slider-thumb {
    box-shadow: 0 0 0 6px color-mix(in oklab, var(--key), transparent 78%);
  }
  input[type='range']:active::-webkit-slider-thumb {
    box-shadow: 0 0 0 9px color-mix(in oklab, var(--key), transparent 70%);
    background: var(--key);
  }
  input[type='range']:focus-visible {
    outline: 0;
  }
  input[type='range']:focus-visible::-webkit-slider-thumb {
    box-shadow: 0 0 0 3px var(--panel), 0 0 0 5px var(--key);
  }
  input[type='range']:focus-visible::-moz-range-thumb {
    box-shadow: 0 0 0 3px var(--panel), 0 0 0 5px var(--key);
  }
</style>

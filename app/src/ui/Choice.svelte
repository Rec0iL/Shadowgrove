<script lang="ts" generics="T extends string | number | boolean">
  import Icon, { type IconName } from './Icon.svelte';

  let {
    label,
    value,
    options,
    hidden = false,
    onpick,
  }: {
    label: string;
    value: T;
    options: { value: T; label: string; icon?: IconName }[];
    /** The label is only read out. */
    hidden?: boolean;
    onpick: (v: T) => void;
  } = $props();

  const name = $props.id();
  const at = $derived(options.findIndex((o) => o.value === value));
</script>

<fieldset>
  <legend class={{ sr: hidden }}>{label}</legend>
  <div class="track" style:--n={options.length} style:--at={at}>
    {#if at >= 0}<span class="pill"></span>{/if}
    {#each options as o (o.value)}
      <label class={{ on: o.value === value }}>
        <input class="sr" type="radio" {name} checked={o.value === value} onchange={() => onpick(o.value)} />
        {#if o.icon}<Icon name={o.icon} size={18} />{/if}
        {o.label}
      </label>
    {/each}
  </div>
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
  .track {
    position: relative;
    display: grid;
    grid-template-columns: repeat(var(--n), minmax(0, 1fr));
    padding: 3px;
    border-radius: 12px;
    background: var(--raised);
  }
  .pill {
    position: absolute;
    inset: 3px auto 3px 3px;
    width: calc((100% - 6px) / var(--n));
    border-radius: 9px;
    background: var(--facets);
    transform: translateX(calc(100% * var(--at)));
    transition: transform var(--slide);
  }
  label {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    min-height: 36px;
    border-radius: 9px;
    font-weight: 550;
    color: var(--soft);
    cursor: pointer;
    transition: color var(--quick);
  }
  label:hover {
    color: var(--text);
  }
  label.on {
    color: var(--on-key);
  }
  label:has(:focus-visible) {
    outline: 2px solid var(--text);
    outline-offset: 1px;
  }
</style>

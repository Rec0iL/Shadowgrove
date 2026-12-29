<script lang="ts">
  let { label, hint = '', checked, onpick }: { label: string; hint?: string; checked: boolean; onpick: (v: boolean) => void } = $props();
  const id = $props.id();
</script>

<label class="toggle">
  <span>
    {label}
    {#if hint}<small class="note" id="{id}-hint">{hint}</small>{/if}
  </span>
  <input
    type="checkbox"
    role="switch"
    {checked}
    aria-describedby={hint ? `${id}-hint` : undefined}
    onchange={(e) => onpick(e.currentTarget.checked)}
  />
</label>

<style>
  .toggle {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 16px;
    min-height: 32px;
    cursor: pointer;
  }
  small {
    display: block;
  }
  input {
    appearance: none;
    flex: none;
    position: relative;
    width: 42px;
    height: 24px;
    margin: 0;
    border-radius: 12px;
    background: var(--line);
    cursor: pointer;
    transition: background var(--quick);
  }
  input::after {
    content: '';
    position: absolute;
    inset: 3px auto auto 3px;
    width: 18px;
    height: 18px;
    border-radius: 9px;
    background: var(--text);
    transition: transform var(--slide), width var(--quick), background var(--quick);
  }
  input:checked {
    background: var(--key);
  }
  input:checked::after {
    transform: translateX(18px);
    background: var(--on-key);
  }
  input:active::after {
    width: 21px;
  }
  input:checked:active::after {
    transform: translateX(15px);
  }
</style>

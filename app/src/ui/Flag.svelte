<script lang="ts">
  import type { Lang } from '../lib/i18n.svelte';

  // Drawn, as Windows has no flags among its emoji.
  let { of }: { of: Lang } = $props();
  const BANDS: Partial<Record<Lang, { down?: boolean; colours: string[] }>> = {
    de: { colours: ['#1b1b1b', '#d8232a', '#f6c500'] },
    nl: { colours: ['#ae1c28', '#fff', '#21468b'] },
    pl: { colours: ['#fff', '#dc143c'] },
    es: { colours: ['#c60b1e', '#ffc400', '#ffc400', '#c60b1e'] },
    fr: { down: true, colours: ['#1f3c88', '#fff', '#e1303a'] },
    it: { down: true, colours: ['#008c45', '#f4f5f0', '#cd212a'] },
  };
  const star = (x: number, y: number, r: number, turn = 0) =>
    Array.from({ length: 10 }, (_, i) => {
      const a = turn + (i * Math.PI) / 5;
      const d = i % 2 ? r * 0.38 : r;
      return `${(x + d * Math.sin(a)).toFixed(2)},${(y - d * Math.cos(a)).toFixed(2)}`;
    }).join(' ');
</script>

<svg width="24" height="16" viewBox="0 0 24 16" aria-hidden="true">
  {#if BANDS[of]}
    {const { down, colours } = $derived(BANDS[of]!)}
    {#each colours as fill, i (i)}
      {#if down}<rect x={(24 / colours.length) * i} width={24 / colours.length + 0.1} height="16" {fill} />
      {:else}<rect y={(16 / colours.length) * i} width="24" height={16 / colours.length + 0.1} {fill} />{/if}
    {/each}
  {:else if of === 'en'}
    <rect width="24" height="16" fill="#1f3a7d" />
    <path d="M0 0 24 16M24 0 0 16" stroke="#fff" stroke-width="3.2" /><path d="M0 0 24 16M24 0 0 16" stroke="#cf1b2b" stroke-width="1.1" />
    <path d="M12 0v16M0 8h24" stroke="#fff" stroke-width="5.2" /><path d="M12 0v16M0 8h24" stroke="#cf1b2b" stroke-width="3" />
  {:else if of === 'pt'}
    <rect width="24" height="16" fill="#1a9a48" /><path d="M12 1.800 22 8 12 14.200 2 8Z" fill="#fedd00" /><circle cx="12" cy="8" r="3.500" fill="#1f2f83" />
    <path d="M8.700 7.300q3.700-.7 6.500 2" stroke="#fff" stroke-width=".7" fill="none" />
  {:else if of === 'ja'}
    <rect width="24" height="16" fill="#fff" /><circle cx="12" cy="8" r="4.800" fill="#bc1a34" />
  {:else if of === 'zh'}
    <rect width="24" height="16" fill="#de2910" /><polygon points={star(4.6, 4.6, 2.8)} fill="#ffde00" />
    {#each [[9, 1.8, 0.4], [10.800, 3.700, 0.9], [10.800, 6.300, 0], [9, 8.200, 0.5]] as [x, y, turn] (y)}<polygon points={star(x, y, 1, turn)} fill="#ffde00" />{/each}
  {/if}
</svg>

<style>
  svg {
    flex: none;
    border-radius: 3px;
    /* White flags need an edge on a light ground. */
    box-shadow: 0 0 0 1px color-mix(in oklab, var(--text), transparent 75%);
  }
</style>

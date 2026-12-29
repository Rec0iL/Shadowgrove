<script lang="ts" module>
  // Drawn on a 20 px grid, 1.6 px lines.
  const paths = {
    undo: 'M7 5 3.5 8.5 7 12M4 8.5h7.5a4 4 0 0 1 0 8H9',
    redo: 'm13 5 3.5 3.5L13 12M16 8.5H8.5a4 4 0 0 0 0 8H11',
    sun: 'M10 6.6a3.4 3.4 0 1 0 0 6.8 3.4 3.4 0 0 0 0-6.8M10 2v1.8M10 16.2V18M2 10h1.8M16.2 10H18M4.4 4.4l1.2 1.2M14.4 14.4l1.2 1.2M4.4 15.6l1.2-1.2M14.4 5.6l1.2-1.2',
    moon: 'M16.5 12A7 7 0 0 1 8 3.5a7 7 0 1 0 8.5 8.5Z',
    camera: 'M3 6.5h3L7.5 4h5L14 6.5h3v9.5H3ZM10 8.4a2.6 2.6 0 1 0 0 5.2 2.6 2.6 0 0 0 0-5.2',
    down: 'M10 3v9.5M6 9l4 4 4-4M4 16.5h12',
    upload: 'M10 13V3.5M6 7l4-4 4 4M4 12v4.5h12V12',
    dice: 'M4 4h12v12H4ZM7.4 7.4h.01M12.6 7.4h.01M10 10h.01M7.4 12.6h.01M12.6 12.6h.01',
    save: 'M4 3.5h9.5l3 3v10H4ZM7 3.5v4h5v-4M7 16.5v-5h6v5',
    folder: 'M3 5h5l1.7 2H17v9H3Z',
    fit: 'M3.5 7.5v-4h4M12.500 3.500h4v4M16.500 12.500v4h-4M7.500 16.500h-4v-4',
    check: 'm4.500 10.500 3.500 3.500 7.500-8',
    alert: 'M10 3.500 17.500 16.500h-15ZM10 8.500v3.500M10 14.300h.01',
    bridge: 'M2.500 7v7M17.500 7v7M2.500 9.500h15M6.500 9.500V14M13.500 9.500V14',
    wall: 'M3 3v14M7 8h4v4H7ZM11 9l6-4M11 11l6 4',
    corner: 'M10 3v9M10 12l-7 4.500M10 12l7 4.500M12.500 6.500h3v3.500h-3Z',
    ceiling: 'M3 3.500h14M7.500 12.500h5v4h-5ZM8 12.500 4.500 5.500M12 12.500l3.500-7',
    cup: 'M3.500 8.500h10v4.500a3 3 0 0 1-3 3h-4a3 3 0 0 1-3-3ZM13.500 9.500h1a2 2 0 0 1 0 4h-1M6.500 3.500v2M10.500 3.500v2',
    close: 'm5 5 10 10M15 5 5 15',
    play: 'M6.500 4v12l9.500-6Z',
    pause: 'M7 4.500v11M13 4.500v11',
    again: 'M15.500 10a5.500 5.500 0 1 1-1.800-4.100M14 2.800v3.400h-3.400',
    list: 'M7.500 5h9M7.500 10h9M7.500 15h9M3.500 5h.01M3.500 10h.01M3.500 15h.01',
    build: 'M3 16.500h14M5 16.500v-4h10v4M7.500 9.500h5M10 2.500v5M7.800 5.500 10 7.700l2.200-2.200',
    power: 'M10 3v6.500M6 5.500a6 6 0 1 0 8 0',
  };
  export type IconName = keyof typeof paths;
</script>

<script lang="ts">
  let { name, size = 20 }: { name: IconName; size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 20 20" aria-hidden="true"><path d={paths[name]} /></svg>

<style>
  svg {
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>

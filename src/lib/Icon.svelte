<script lang="ts" module>
  // 24×24 line icons in Raven Suite's hand (the first group is the hub's own; `stick` is also
  // this app's glyph on its tile).
  export const PATHS: Record<string, string[]> = {
    refresh: ['M20 12a8 8 0 1 1-2.34-5.66', 'M20 4v5h-5'],
    download: ['M12 4v11', 'M7 10l5 5 5-5', 'M5 20h14'],
    'chevron-right': ['M9 6l6 6-6 6'],
    folder: [
      'M3 7.5A1.5 1.5 0 0 1 4.5 6H9l2 2h8.5A1.5 1.5 0 0 1 21 9.5v8a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 17.5z',
    ],
    trash: ['M4 7h16', 'M10 7V4h4v3', 'M6 7l1 13h10l1-13'],
    x: ['M6 6l12 12', 'M18 6L6 18'],
    power: ['M12 3v8', 'M6.3 6.3a8 8 0 1 0 11.4 0'],
    settings: ['M4 7h9', 'M17 7h3', 'M15 5v4', 'M4 17h3', 'M11 17h9', 'M9 15v4'],
    home: ['M4 11l8-7 8 7', 'M6 9.5V20h12V9.5', 'M10 20v-5h4v5'],
    check: ['M5 12.5l4.5 4.5L19 7.5'],
    info: ['M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18', 'M12 11v5', 'M12 7.6h.01'],
    cable: ['M9 3v5', 'M15 3v5', 'M6 8h12v4a6 6 0 0 1-12 0z', 'M12 18v3'],
    // This app's own.
    stick: [
      'M20.8 14.7A9.2 9.2 0 0 1 14.7 20.8',
      'M9.3 20.8A9.2 9.2 0 0 1 3.2 14.7',
      'M3.2 9.3A9.2 9.2 0 0 1 9.3 3.2',
      'M14.7 3.2A9.2 9.2 0 0 1 20.8 9.3',
      'M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0',
      'M10 12a2 2 0 1 0 4 0a2 2 0 1 0-4 0',
      'M11 12a1 1 0 1 0 2 0a1 1 0 1 0-2 0',
      'M12 12h.01',
    ],
    warn: ['M12 4l9 15.5H3z', 'M12 10v4', 'M12 17h.01'],
    psp: ['M5 8h14a3 3 0 0 1 3 3v2a3 3 0 0 1-3 3H5a3 3 0 0 1-3-3v-2a3 3 0 0 1 3-3z', 'M8 10.3h8v3.4H8z', 'M5 12h.01', 'M19 12h.01'],
    gamepad: [
      'M7.8 5.2h8.4c2.7 0 4.6 1.8 5 4.4l1 5.8c.6 3.5-3.3 4.9-5 2.3l-.7-1c-.4-.7-1-1-1.8-1H9.3c-.8 0-1.4.3-1.8 1l-.7 1c-1.7 2.6-5.6 1.2-5-2.3l1-5.8c.4-2.6 2.3-4.4 5-4.4z',
      'M7.8 8.1v4.8',
      'M5.4 10.5h4.8',
      'M13.3 12.2a1 1 0 1 0 2 0a1 1 0 1 0-2 0',
      'M14.3 12.2h.01',
      'M16.7 9a1 1 0 1 0 2 0a1 1 0 1 0-2 0',
      'M17.7 9h.01',
    ],
    archive: ['M4 5h16v4H4z', 'M5.5 9v9.5a1 1 0 0 0 1 1h11a1 1 0 0 0 1-1V9', 'M10 13h4'],
    help: ['M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18', 'M9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.6.3-1 .9-1 1.6v.6', 'M12 17h.01'],
  }
</script>

<script lang="ts">
  let {
    name,
    size = 16,
    spin = false,
    stroke = 2,
  }: { name: string; size?: number; spin?: boolean; stroke?: number } = $props()
</script>

<svg
  class:spin
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width={stroke}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  {#each PATHS[name] ?? [] as d (d)}
    <path {d} />
  {/each}
</svg>

<style>
  svg {
    flex: none;
  }
  .spin {
    animation: spin 0.9s linear infinite;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>

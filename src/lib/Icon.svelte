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
    stick: ['M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18', 'M12 9a3 3 0 1 0 0 6a3 3 0 1 0 0-6', 'M12 3v2.5', 'M12 18.5V21', 'M3 12h2.5', 'M18.5 12H21'],
    warn: ['M12 4l9 15.5H3z', 'M12 10v4', 'M12 17h.01'],
    psp: ['M5 8h14a3 3 0 0 1 3 3v2a3 3 0 0 1-3 3H5a3 3 0 0 1-3-3v-2a3 3 0 0 1 3-3z', 'M8 10.3h8v3.4H8z', 'M5 12h.01', 'M19 12h.01'],
    gamepad: [
      'M7.5 8h9a4.5 4.5 0 0 1 4.4 5.4l-.6 3a2.3 2.3 0 0 1-4 .9L14.5 15h-5l-1.8 2.3a2.3 2.3 0 0 1-4-.9l-.6-3A4.5 4.5 0 0 1 7.5 8z',
      'M8 10.6v2.8',
      'M6.6 12h2.8',
      'M15.4 11h.01',
      'M17.2 12.9h.01',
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

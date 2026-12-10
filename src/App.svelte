<script lang="ts">
  // The window: the sidebar, the page it shows, and what floats above them (messages, the
  // confirmation dialog).
  import { onMount } from 'svelte'
  import { app, start } from './lib/store.svelte.ts'
  import Sidebar from './lib/Sidebar.svelte'
  import Welcome from './lib/Welcome.svelte'
  import Overview from './lib/Overview.svelte'
  import StickPage from './lib/StickPage.svelte'
  import HelpPage from './lib/HelpPage.svelte'
  import Toasts from './lib/Toasts.svelte'
  import ConfirmDialog from './lib/ConfirmDialog.svelte'
  import Icon from './lib/Icon.svelte'

  let main: HTMLElement | undefined = $state()

  onMount(start)

  // A new page or another stick starts at its top.
  $effect(() => {
    void [app.page, app.stick?.root]
    main?.scrollTo(0, 0)
  })
</script>

<div class="shell">
  <Sidebar />
  <main bind:this={main}>
    {#if !app.ready}
      <p class="loading">Loading…</p>
    {:else if app.page === 'help'}
      <HelpPage />
    {:else if !app.stick}
      <Welcome />
    {:else if !app.status}
      <p class="loading"><Icon name="refresh" size={15} spin />Reading {app.stick.name}…</p>
    {:else}
      {#key app.page}
        {#if app.page === 'stick'}
          <StickPage />
        {:else}
          <Overview />
        {/if}
      {/key}
    {/if}
  </main>
</div>

<Toasts />
<ConfirmDialog />

<style>
  /* The sidebar is the window's own colour, the same as its title bar; the page is a sheet
     laid on it. */
  .shell {
    display: grid;
    grid-template-columns: 224px minmax(0, 1fr);
    height: 100vh;
    background: var(--ink-0);
  }
  /* A container, so pages can lay themselves out by the room they have, not the window's. */
  main {
    container-type: inline-size;
    overflow-y: auto;
    border-top: 1px solid var(--line);
    border-left: 1px solid var(--line);
    border-top-left-radius: 14px;
    background: var(--ink-1);
  }
  .loading {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 34px 32px;
    color: var(--text-3);
  }
</style>

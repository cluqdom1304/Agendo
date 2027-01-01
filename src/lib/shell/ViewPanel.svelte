<script lang="ts">
  import type { Snippet } from "svelte";

  import { scrollMemory } from "./scrollMemory";

  interface Props {
    /** Identifies the section, so it opens again where it was left. */
    name: string;
    /** Which context menu answers here. */
    area: "agenda" | "events" | "habits" | "summary" | "notes";
    /** `page` scrolls as a whole; `fixed` has its own scrollers; `flush` also runs to the edge. */
    layout?: "page" | "fixed" | "flush";
    children: Snippet;
  }

  let { name, area, layout = "page", children }: Props = $props();
</script>

<!-- The one container of every section: same top inset, same scrolling, same entrance. -->
{#if layout === "page"}
  <div
    class="content scrolls padded"
    data-menu-area={area}
    {@attach scrollMemory.attach(name)}
  >
    {@render children()}
  </div>
{:else}
  <div class="content" class:padded={layout === "fixed"} data-menu-area={area}>
    {@render children()}
  </div>
{/if}

<style>
  .content {
    flex: 1;
    min-height: 0;
    /* Short: a section is opened many times a day and the reading should not wait for it. */
    animation: view-in var(--motion-fast) var(--ease-out);
  }

  /* The views of the agenda start below the rounded top of the card; the notes run to its edge. */
  .padded {
    padding-top: var(--space-4);
  }

  /* The gutter is always there, so a section does not shift sideways when its list grows. */
  .scrolls {
    overflow: hidden auto;
    overscroll-behavior: contain;
    scrollbar-gutter: stable;
  }
</style>

<script lang="ts">
  import type { Snippet } from "svelte";

  // One setting: what it is, a line that explains it and its control. The control gets the ids
  // that tie it to both texts, so its name stays short and the explanation is read after it.
  interface Props {
    title: string;
    hint?: string;
    /** The title is a `<label>` of the control; off when that is a button or a group. */
    labels?: boolean;
    control: Snippet<[{ id: string; describedby: string | undefined }]>;
  }

  let { title, hint, labels = false, control }: Props = $props();

  const id = $props.id();
  const describedby = $derived(hint ? `${id}-hint` : undefined);
</script>

<div class="row">
  <div class="text">
    {#if labels}
      <label class="title" for={id}>{title}</label>
    {:else}
      <span class="title">{title}</span>
    {/if}
    {#if hint}<p class="hint" id={describedby}>{hint}</p>{/if}
  </div>
  <div class="control">{@render control({ id, describedby })}</div>
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    min-height: 52px;
    box-sizing: border-box;
    padding: 10px 14px;
  }

  .text {
    min-width: 0;
  }

  .title {
    font-size: var(--text-body);
    font-weight: 500;
  }

  .hint {
    max-width: 52ch;
    margin: 2px 0 0;
    color: var(--text-secondary);
    font-size: var(--text-caption);
    line-height: 1.4;
  }

  .control {
    flex: none;
  }
</style>

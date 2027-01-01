<script lang="ts">
  import { t } from "../../i18n";
  import { normalizeHex, TAG_PRESETS } from "../../tagColor";
  import type { Tag } from "../../types";

  interface Props {
    /** Current values when editing; the suggested colour when creating. */
    name?: string;
    color: string;
    /** Returns why the tag was refused, or `null` once it is saved. */
    onSave: (
      name: string,
      color: string,
      parentId: string | null,
    ) => Promise<"duplicate" | "failed" | null>;
    /** Top-level tags a tag may go inside; omitted when subtags do not apply. */
    parentOptions?: Tag[];
    parentId?: string | null;
    /** The tag has subtags of its own, so it cannot go inside another one. */
    hasChildren?: boolean;
    /** Tags the edited one can be folded into. */
    mergeTargets?: Tag[];
    onMerge?: (targetId: string) => Promise<boolean>;
    onDelete?: () => Promise<boolean>;
    onCancel: () => void;
  }

  let {
    name = "",
    color,
    onSave,
    parentOptions = [],
    parentId = null,
    hasChildren = false,
    mergeTargets = [],
    onMerge,
    onDelete,
    onCancel,
  }: Props = $props();

  // The form starts from the props and then owns its state.
  // svelte-ignore state_referenced_locally
  let draftName = $state(name);
  // svelte-ignore state_referenced_locally
  let hexText = $state(color.toUpperCase());
  // svelte-ignore state_referenced_locally
  let draftParent = $state<string>(parentId ?? "");
  let mergeTarget = $state("");
  let merging = $state(false);
  let error = $state("");
  let saving = $state(false);
  let confirming = $state(false);

  const hex = $derived(normalizeHex(hexText));
  const hexInvalid = $derived(hexText.trim() !== "" && hex === null);
  const canSave = $derived(draftName.trim() !== "" && hex !== null && !saving);

  async function submit() {
    if (!canSave || hex === null) return;
    saving = true;
    error = "";
    const failure = await onSave(draftName.trim(), hex, draftParent || null);
    saving = false;
    if (failure) {
      error = failure === "duplicate" ? t.tags.duplicate : t.tags.saveFailed;
    }
  }

  async function merge() {
    if (!onMerge || mergeTarget === "") return;
    saving = true;
    const merged = await onMerge(mergeTarget);
    saving = false;
    if (!merged) error = t.tags.mergeFailed;
  }

  async function remove() {
    if (!onDelete) return;
    saving = true;
    const removed = await onDelete();
    saving = false;
    if (!removed) error = t.tags.deleteFailed;
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key !== "Escape") return;
    event.preventDefault();
    event.stopPropagation();
    onCancel();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<form
  class="editor ui-form"
  onsubmit={(event) => {
    event.preventDefault();
    void submit();
  }}
  onkeydown={onKeydown}
>
  <label class="field">
    <span class="label">{t.tags.nameLabel}</span>
    <input
      type="text"
      class="text"
      maxlength="40"
      autocomplete="off"
      placeholder={t.tags.namePlaceholder}
      data-autofocus
      bind:value={draftName}
    />
  </label>

  {#if parentOptions.length > 0 || draftParent !== ""}
    <label class="field">
      <span class="label">{t.tags.parentLabel}</span>
      <select class="text" bind:value={draftParent} disabled={hasChildren}>
        <option value="">{t.tags.noParent}</option>
        {#each parentOptions as option (option.id)}
          <option value={option.id}>{option.name}</option>
        {/each}
      </select>
      {#if hasChildren}<span class="hint">{t.tags.parentLocked}</span>{/if}
    </label>
  {/if}

  <div class="field">
    <span class="label" id="tag-color-label">{t.tags.colorLabel}</span>
    <div class="swatches" role="radiogroup" aria-labelledby="tag-color-label">
      {#each TAG_PRESETS as preset (preset)}
        <button
          type="button"
          role="radio"
          class="swatch"
          class:selected={hex === preset}
          aria-checked={hex === preset}
          aria-label={t.tags.presetLabel(preset)}
          style:--tag={preset}
          onclick={() => (hexText = preset)}
        ></button>
      {/each}
    </div>
    <div class="custom">
      <input
        type="color"
        class="picker"
        aria-label={t.tags.pickColor}
        title={t.tags.pickColor}
        value={(hex ?? "#4C8DFF").toLowerCase()}
        oninput={(event) => (hexText = event.currentTarget.value.toUpperCase())}
      />
      <input
        type="text"
        class="text hex"
        maxlength="7"
        spellcheck="false"
        autocomplete="off"
        aria-label={t.tags.hexLabel}
        aria-invalid={hexInvalid}
        bind:value={hexText}
      />
    </div>
    {#if hexInvalid}
      <p class="error" role="alert">{t.tags.hexInvalid}</p>
    {/if}
  </div>

  {#if onMerge && mergeTargets.length > 0}
    <div class="field">
      <label class="label" for="tag-merge">{t.tags.mergeLabel}</label>
      {#if merging}
        <p class="confirm">
          {t.tags.mergeConfirm(
            name,
            mergeTargets.find((tag) => tag.id === mergeTarget)?.name ?? "",
          )}
        </p>
        <div class="actions">
          <button
            type="button"
            class="btn small"
            onclick={() => (merging = false)}
          >
            {t.tags.cancel}
          </button>
          <button
            type="button"
            class="btn small danger-fill"
            disabled={saving}
            onclick={merge}
          >
            {t.tags.mergeAction}
          </button>
        </div>
      {:else}
        <div class="merge-row">
          <select id="tag-merge" class="text" bind:value={mergeTarget}>
            <option value="">{t.tags.mergePlaceholder}</option>
            {#each mergeTargets as option (option.id)}
              <option value={option.id}>{option.name}</option>
            {/each}
          </select>
          <button
            type="button"
            class="btn small"
            disabled={mergeTarget === ""}
            onclick={() => (merging = true)}
          >
            {t.tags.mergeAction}
          </button>
        </div>
      {/if}
    </div>
  {/if}

  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}

  {#if confirming}
    <p class="confirm">{t.tags.confirmDelete}</p>
    <div class="actions">
      <button
        type="button"
        class="btn small"
        onclick={() => (confirming = false)}
      >
        {t.tags.cancel}
      </button>
      <button
        type="button"
        class="btn small danger-fill"
        disabled={saving}
        onclick={remove}
      >
        {t.tags.confirmYes}
      </button>
    </div>
  {:else}
    <div class="actions">
      {#if onDelete}
        <button
          type="button"
          class="btn small danger"
          onclick={() => (confirming = true)}
        >
          {t.tags.delete}
        </button>
      {/if}
      <span class="spacer"></span>
      <button type="button" class="btn small" onclick={onCancel}>
        {t.tags.cancel}
      </button>
      <button type="submit" class="btn small primary" disabled={!canSave}>
        {t.tags.save}
      </button>
    </div>
  {/if}
</form>

<style>
  .editor {
    box-sizing: border-box;
    max-width: 100%;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 10px;
    border-radius: var(--radius-menu);
    background: var(--bg-popover);
    box-shadow: var(--shadow-popover);
    transform-origin: top center;
    animation: menu-in var(--motion-base) var(--ease-spring);
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .label {
    color: var(--text-secondary);
    font-size: var(--text-caption);
    font-weight: 600;
  }

  .text {
    min-width: 0;
    font-size: var(--text-caption);
  }

  .hex {
    flex: 1;
    font-family: var(--font-mono);
    text-transform: uppercase;
  }

  .swatches {
    display: grid;
    grid-template-columns: repeat(8, 1fr);
    gap: 6px;
    padding: 2px;
  }

  .swatch {
    aspect-ratio: 1;
    min-width: 0;
    padding: 0;
    border: 0;
    border-radius: var(--radius-chip);
    background: var(--tag);
    cursor: pointer;
    transition:
      transform var(--motion-base) var(--ease-bounce),
      box-shadow var(--motion-fast) var(--ease-out);
  }

  .swatch:hover {
    transform: scale(1.12);
  }

  /* A ring of the same colour with a gap of the card's own background. */
  .swatch.selected {
    box-shadow:
      0 0 0 2px var(--bg-popover),
      0 0 0 3.5px var(--tag);
  }

  .swatch:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 3px;
  }

  .custom {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .picker {
    flex: none;
    width: 32px;
    height: 30px;
    padding: 0;
    border: 0;
    border-radius: var(--radius-small);
    background: transparent;
    cursor: pointer;
  }

  .error {
    margin: 0;
    color: var(--danger);
    font-size: var(--text-micro);
  }

  .confirm {
    margin: 0;
    color: var(--text-primary);
    font-size: var(--text-caption);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }

  .spacer {
    flex: 1;
  }
  .merge-row {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .merge-row select {
    flex: 1;
    min-width: 0;
  }

  .hint {
    color: var(--text-secondary);
    font-size: var(--text-micro);
  }
</style>

<script lang="ts">
  import { tick } from "svelte";

  import { t } from "../../i18n";
  import { findShortcut, focusContextOf, ROW_ATTRIBUTE } from "../../keymap";
  import EmptyState from "../../shell/EmptyState.svelte";
  import Toast from "../../shell/Toast.svelte";
  import { tagsStore } from "../../stores/tags.svelte";
  import { NO_FILTER } from "../../stores/listFilter";
  import type { TasksStore } from "../../stores/tasks.svelte";
  import DayGroup from "./DayGroup.svelte";
  import ListFilters from "./ListFilters.svelte";
  import SectionHeader from "./SectionHeader.svelte";
  import SelectionBar from "./SelectionBar.svelte";

  interface Props {
    store: TasksStore;
    onNewTask?: () => void;
  }

  let { store, onNewTask }: Props = $props();

  const lastDeletion = $derived(store.undoStack.at(-1));
  /** Every open task the list shows, dated ones included. */
  const pendingTotal = $derived(
    [store.listTodoBlock, ...store.listAgendaBlocks].reduce(
      (total, block) => total + block.open.length,
      0,
    ),
  );

  // A date filter that only matches dated tasks leaves POR HACER out, and «Sin fecha» the days.
  const showTodo = $derived(
    store.listFilter.date === "all" || store.listFilter.date === "undated",
  );
  const showAgenda = $derived(store.listFilter.date !== "undated");
  const hasPast = $derived(
    store.listPastBlocks.length + store.listPastFolded > 0,
  );
  const nothingMatches = $derived(
    store.listFiltering &&
      !store.draft &&
      store.listTodoBlock.open.length + store.listTodoBlock.completed.length ===
        0 &&
      store.listAgendaBlocks.length === 0,
  );

  function rows(): HTMLElement[] {
    return [...document.querySelectorAll<HTMLElement>(`[${ROW_ATTRIBUTE}]`)];
  }

  function rowOf(target: EventTarget | null): HTMLElement | null {
    return target instanceof Element
      ? target.closest<HTMLElement>(`[${ROW_ATTRIBUTE}]`)
      : null;
  }

  async function focusRow(id: string) {
    await tick();
    document
      .querySelector<HTMLElement>(`[${ROW_ATTRIBUTE}][data-task-id="${id}"]`)
      ?.focus();
  }

  function move(from: HTMLElement | null, step: 1 | -1) {
    const all = rows();
    const index = from ? all.indexOf(from) : -1;
    const next = index < 0 ? (step === 1 ? 0 : all.length - 1) : index + step;
    all[next]?.focus();
  }

  function onKeydown(event: KeyboardEvent) {
    if (
      event.key === "Escape" &&
      store.batch.count > 0 &&
      focusContextOf(event.target) !== "title"
    ) {
      store.batch.clear();
      event.preventDefault();
      return;
    }
    const shortcut = findShortcut(event, focusContextOf(event.target));
    if (!shortcut) return;
    const row = rowOf(event.target);
    const id = row?.dataset.taskId;

    switch (shortcut) {
      case "newTaskToday":
        store.startDraft(store.todayTarget());
        break;
      case "toggleComplete": {
        const task = id ? store.find(id) : undefined;
        if (!task) return;
        void store.setCompleted(task.id, !task.isCompleted);
        break;
      }
      case "deleteTask": {
        if (!id) return;
        const all = rows();
        const index = row ? all.indexOf(row) : -1;
        const neighbourId = (all[index + 1] ?? all[index - 1])?.dataset.taskId;
        void store.remove(id);
        if (neighbourId) void focusRow(neighbourId);
        break;
      }
      case "undo":
        if (store.batch.entry) void store.batch.undo();
        else if (lastDeletion) void store.undoDelete();
        else return;
        break;
      case "selectPrevious":
        move(row, -1);
        break;
      case "selectNext":
        move(row, 1);
        break;
      default:
        return;
    }
    event.preventDefault();
  }
</script>

<svelte:window onkeydown={onKeydown} />

<div class="document" role="grid" aria-label={t.app.name}>
  <header class="view-head head">
    <div class="view-heading">
      <h2 class="view-title">{t.sidebar.tasks}</h2>
      {#if store.status === "ready"}
        <p class="view-sub">{t.tasks.pendingCount(pendingTotal)}</p>
      {/if}
    </div>
    {#if onNewTask && !store.isEmpty}
      <div class="view-actions">
        <button type="button" class="btn primary" onclick={onNewTask}>
          {t.newTask.button}
        </button>
      </div>
    {/if}
  </header>
  {#if store.status === "loading" || store.status === "idle"}
    <EmptyState variant="loading" title={t.tasks.loading} />
  {:else if store.status === "error"}
    <EmptyState
      variant="error"
      title={t.tasks.loadFailed}
      actionLabel={t.tasks.retry}
      onAction={() => void store.load()}
    />
  {:else if store.allFiltered && !store.draft}
    <EmptyState
      title={t.tags.allHiddenTitle}
      description={t.tags.allHiddenDescription}
      actionLabel={t.tags.showAll}
      onAction={() => tagsStore.showAll()}
    />
  {:else if store.isEmpty && !store.draft}
    <EmptyState
      title={t.empty.title}
      description={t.empty.description}
      actionLabel={t.empty.action}
      shortcut={t.empty.shortcut}
      onAction={() => store.startDraft({ section: "todo" })}
    />
  {:else}
    <ListFilters
      filter={store.listFilter}
      onChange={(filter) => (store.listFilter = filter)}
    />
    {#if nothingMatches}
      <EmptyState
        title={t.listFilter.noneTitle}
        description={t.listFilter.noneDescription}
        actionLabel={t.listFilter.clear}
        onAction={() => (store.listFilter = NO_FILTER)}
      />
    {:else}
      {#if showTodo}
        <SectionHeader
          title={t.tasks.sectionTodo}
          detail={t.tasks.pendingCount(store.listTodoBlock.open.length)}
        />
        <DayGroup block={store.listTodoBlock} {store} />
      {/if}

      {#if showAgenda}
        {#if store.listUpcomingBlocks.length > 0 || !hasPast}
          <SectionHeader title={t.tasks.sectionAgenda} />
          {#each store.listUpcomingBlocks as block (block.date)}
            <DayGroup {block} {store} />
          {/each}
        {/if}
        {#if hasPast}
          <SectionHeader title={t.tasks.sectionPast} />
          {#each store.listPastBlocks as block (block.date)}
            <DayGroup {block} {store} />
          {/each}
          {#if store.listPastFolded > 0 || store.showPast}
            <button
              type="button"
              class="btn past"
              aria-expanded={store.showPast}
              onclick={() => (store.showPast = !store.showPast)}
            >
              {store.showPast
                ? t.tasks.hidePast
                : t.tasks.showPast(store.listPastFolded)}
            </button>
          {/if}
        {/if}
      {/if}
    {/if}
  {/if}
</div>

<SelectionBar {store} />

{#if store.batch.entry}
  {@const entry = store.batch.entry}
  <Toast
    message={entry.message}
    actionLabel={t.tasks.undo}
    closeLabel={t.tasks.dismiss}
    onAction={() => void store.batch.undo()}
    onClose={() => store.batch.dismiss()}
  />
{:else if lastDeletion}
  <Toast
    message={t.tasks.deleted}
    actionLabel={t.tasks.undo}
    closeLabel={t.tasks.dismiss}
    onAction={() => void store.undoDelete()}
    onClose={() => (store.undoStack = [])}
  />
{:else if store.notice}
  <Toast
    kind={store.notice.kind}
    message={store.notice.message}
    closeLabel={t.tasks.dismiss}
    onClose={() => store.dismissNotice()}
  />
{/if}

<style>
  /* The rows carry 12 px of their own, so their text lines up with the titles of .view. */
  .document {
    box-sizing: border-box;
    max-width: var(--view-width);
    margin: 0 auto;
    padding: var(--space-3) var(--space-4) 96px;
  }

  .past {
    margin: var(--space-3);
  }

  .head {
    padding: 0 var(--space-3) var(--space-4);
  }
</style>

<script lang="ts">
  import { formatDisplayDate } from "../../dates";
  import { describeRule } from "../../recurrence";
  import { t } from "../../i18n";
  import {
    describeRepeat,
    formatMoment,
    offsetLabel,
    pending,
    sent,
  } from "../../reminders";
  import {
    durationLabel,
    sessionRange,
    spentLabel,
    timeRange,
  } from "../../schedule";
  import Modal from "../../shell/Modal.svelte";
  import { focusStore } from "../../stores/focus.svelte";
  import { tagsStore } from "../../stores/tags.svelte";
  import type { TasksStore } from "../../stores/tasks.svelte";
  import type { Reminder, Task, TimeEntry } from "../../types";
  import NoteEditor from "../notes/NoteEditor.svelte";
  import {
    convertTaskToNote,
    createNoteForTask,
    showNote,
  } from "../notes/navigation";
  import { notesStore } from "../../stores/notes.svelte";
  import TagChip from "../tags/TagChip.svelte";

  // The view of one task: everything about it, notes included, with the actions that matter
  // (done, edit, delete). Editing opens the same dialog that creates tasks.
  interface Props {
    store: TasksStore;
    taskId: string;
    onEdit: (task: Task) => void;
    /** Leaves this view and shows the task in the list. */
    onShowInList: (task: Task) => void;
    onClose: () => void;
  }

  let { store, taskId, onEdit, onShowInList, onClose }: Props = $props();

  const task = $derived(store.find(taskId));
  const busy = $derived(store.settling.has(taskId));
  // While the exit animation plays the button already shows what it is about to do.
  const done = $derived(task ? task.isCompleted !== busy : false);
  const waiting = $derived(task ? pending(task.reminders) : []);
  const history = $derived(task ? sent(task.reminders) : []);

  // The task disappears from the store when it is deleted (here or by undo timers): close.
  $effect(() => {
    if (!task) onClose();
  });

  function describe(reminder: Reminder): string {
    const moment = formatMoment(reminder.notifyAt);
    const parts =
      reminder.offsetMinutes === null
        ? [moment]
        : [offsetLabel(reminder.offsetMinutes), moment];
    if (reminder.repeat) parts.push(describeRepeat(reminder.repeat));
    return parts.join(" · ");
  }

  const sourceTitle = $derived(
    task?.sourceNoteId ? notesStore.titleOf(task.sourceNoteId) : undefined,
  );

  async function openSource() {
    if (!task?.sourceNoteId) return;
    onClose();
    await showNote(task.sourceNoteId);
  }

  async function noteForTask() {
    if (!task) return;
    const current = task;
    onClose();
    await createNoteForTask(current);
  }

  async function convert() {
    if (!task) return;
    const current = task;
    onClose();
    await convertTaskToNote(current);
  }

  async function toggleDone() {
    if (!task || busy) return;
    await store.setCompleted(task.id, !task.isCompleted);
  }

  let entries = $state.raw<TimeEntry[]>([]);
  let manualMinutes = $state(15);
  const spent = $derived(focusStore.secondsOf(taskId));

  async function loadEntries() {
    entries = await focusStore.entriesOf(taskId);
  }

  $effect(() => {
    // Totals change when a session ends or an entry is added or removed.
    void focusStore.totals;
    void loadEntries();
  });

  async function addManual() {
    if (await focusStore.addManual(taskId, manualMinutes)) manualMinutes = 15;
  }

  let focusMinutes = $state(25);
  const focusBusy = $derived(focusStore.current !== null);

  function focus() {
    if (!task || focusBusy) return;
    void focusStore.start(task.id, focusMinutes);
    onClose();
  }

  function remove() {
    if (!task) return;
    void store.remove(task.id);
    onClose();
  }

  function isEditable(target: EventTarget | null): boolean {
    return (
      target instanceof HTMLElement &&
      (target.isContentEditable ||
        target instanceof HTMLInputElement ||
        target instanceof HTMLTextAreaElement)
    );
  }

  // Supr deletes like in the list, unless the user is typing.
  function onKeydown(event: KeyboardEvent) {
    if (event.key !== "Delete" || isEditable(event.target)) return;
    event.preventDefault();
    remove();
  }
</script>

{#if task}
  <Modal label={t.detail.label} closeLabel={t.detail.close} side {onClose}>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="detail" onkeydown={onKeydown}>
      <h2 class:done title={task.title} tabindex="-1" data-autofocus>
        {task.title || t.calendar.untitled}
      </h2>

      <dl class="facts">
        <div>
          <dt>{t.detail.status}</dt>
          <dd class="status" class:done>
            {done ? t.detail.statusDone : t.detail.statusOpen}
          </dd>
        </div>
        <div>
          <dt>{t.newTask.dateLabel}</dt>
          <dd>
            {task.dueDate ? formatDisplayDate(task.dueDate) : t.detail.noDate}
          </dd>
        </div>
        {#if tagsStore.tagsOf(task).length > 0}
          <div>
            <dt>{t.tags.taskLabel}</dt>
            <dd class="tag-list">
              {#each tagsStore.tagsOf(task) as tag (tag.id)}
                <TagChip name={tag.name} color={tag.colorHex} />
              {/each}
            </dd>
          </div>
        {/if}
        {#if task.rrule}
          <div>
            <dt>{t.recurrence.detail}</dt>
            <dd>{describeRule(task.rrule)}</dd>
          </div>
        {/if}
        {#if task.sourceNoteId && sourceTitle !== undefined}
          <div>
            <dt>{t.notesApp.originNote}</dt>
            <dd>
              <button
                type="button"
                class="origin"
                title={t.notesApp.originNoteOpen(sourceTitle)}
                onclick={() => void openSource()}
              >
                {sourceTitle || t.notesApp.untitled}
              </button>
            </dd>
          </div>
        {/if}
        {#if task.dueTime}
          <div>
            <dt>{t.detail.schedule}</dt>
            <dd>
              {timeRange(task.dueTime, task.durationMinutes)}
              {#if task.durationMinutes !== null}
                <span class="muted">
                  ({durationLabel(task.durationMinutes)})
                </span>
              {/if}
            </dd>
          </div>
        {/if}
      </dl>

      <section class="section" aria-label={t.newTask.remindersHeading}>
        <h3>{t.newTask.remindersHeading}</h3>
        {#if task.isCompleted}
          <p class="muted">{t.newTask.doneNoReminders}</p>
        {:else if waiting.length === 0}
          <p class="muted">{t.detail.noReminders}</p>
        {:else}
          <ul>
            {#each waiting as reminder (reminder.id)}
              <li>{describe(reminder)}</li>
            {/each}
          </ul>
        {/if}
        {#if history.length > 0}
          <ul class="history">
            {#each history.slice(-5) as reminder (reminder.id)}
              <li>{describe(reminder)}</li>
            {/each}
          </ul>
        {/if}
      </section>

      <section class="section" aria-label={t.detail.notes}>
        <h3>{t.detail.notes}</h3>
        <NoteEditor
          contentJson={task.contentJson}
          save={(json) => store.saveNotes(task.id, json)}
        />
      </section>

      <section class="section" aria-label={t.focus.spent}>
        <h3>{t.focus.spent}</h3>
        <p class:muted={spent === 0}>
          {spent > 0 ? spentLabel(spent) : t.focus.none}
        </p>
        {#if entries.length > 0}
          <ul class="entries">
            {#each entries as entry (entry.id)}
              <li>
                <span>
                  {t.focus.entry(
                    sessionRange(
                      entry.startedAt,
                      entry.endedAt ?? entry.startedAt,
                    ),
                    spentLabel(entry.spentSeconds),
                  )}
                </span>
                <button
                  type="button"
                  class="btn quiet"
                  aria-label={t.focus.removeEntry}
                  title={t.focus.removeEntry}
                  onclick={() => void focusStore.deleteEntry(entry.id)}
                >
                  ×
                </button>
              </li>
            {/each}
          </ul>
        {/if}
        <form
          class="manual"
          onsubmit={(event) => {
            event.preventDefault();
            void addManual();
          }}
        >
          <input
            type="number"
            min="1"
            max="600"
            aria-label={t.focus.manualMinutes}
            bind:value={manualMinutes}
          />
          <button type="submit" class="btn quiet">{t.focus.manualAdd}</button>
        </form>
        <div class="extras">
          <select
            class="btn quiet"
            aria-label={t.focus.minutes}
            bind:value={focusMinutes}
          >
            {#each [15, 25, 45, 60] as minutes (minutes)}
              <option value={minutes}>{minutes} min</option>
            {/each}
          </select>
          <button
            type="button"
            class="btn quiet"
            title={t.focus.startHint}
            disabled={focusBusy}
            onclick={focus}
          >
            {t.focus.start}
          </button>
        </div>
      </section>

      <div class="extras">
        <button
          type="button"
          class="btn quiet"
          onclick={() => onShowInList(task)}
        >
          {t.detail.showInList}
        </button>
        <button
          type="button"
          class="btn quiet"
          onclick={() => void noteForTask()}
        >
          {t.notesApp.createNoteForTask}
        </button>
        <button
          type="button"
          class="btn quiet"
          title={t.notesApp.convertToNoteHint}
          onclick={() => void convert()}
        >
          {t.notesApp.convertToNote}
        </button>
      </div>

      <div class="dialog-actions">
        <button type="button" class="btn danger" onclick={remove}>
          {t.detail.remove}
        </button>
        <span class="spacer"></span>
        <button type="button" class="btn" onclick={() => onEdit(task)}>
          {t.detail.edit}
        </button>
        <button
          type="button"
          class="btn primary"
          disabled={busy}
          onclick={() => void toggleDone()}
        >
          {done ? t.detail.reopen : t.detail.markDone}
        </button>
      </div>
    </div>
  </Modal>
{/if}

<style>
  /* Everything stacks inside the dialog's width: nothing may push it sideways. */
  .detail {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
    min-width: 0;
  }

  .section {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  h2 {
    margin: 0;
    padding-right: var(--space-8);
    font-family: var(--font-display);
    font-size: var(--text-title);
    font-weight: 700;
    line-height: 1.25;
    letter-spacing: -0.02em;
    /* A pasted paragraph must not push the facts of the task out of view. */
    display: -webkit-box;
    flex: none;
    overflow: hidden;
    overflow-wrap: anywhere;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 4;
    line-clamp: 4;
  }

  h2.done {
    color: var(--text-secondary);
    text-decoration: line-through;
  }

  /* One grouped card with hairlines between rows, like a settings list. */
  .facts {
    display: grid;
    margin: 0;
    border-radius: var(--radius-card);
    background: var(--bg-card);
  }

  .facts div {
    display: grid;
    grid-template-columns: 96px minmax(0, 1fr);
    align-items: center;
    gap: var(--space-3);
    padding: 10px var(--space-3);
  }

  .facts div + div {
    border-top: 1px solid var(--separator);
  }

  dt {
    color: var(--text-secondary);
    font-size: var(--text-caption);
    font-weight: 600;
  }

  .origin {
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--accent);
    font: inherit;
    text-align: left;
    overflow-wrap: anywhere;
    cursor: pointer;
  }

  .origin:hover {
    text-decoration: underline;
  }

  .tag-list {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }

  dd {
    min-width: 0;
    margin: 0;
    overflow-wrap: anywhere;
    font-size: var(--text-body);
    font-weight: 500;
    font-variant-numeric: tabular-nums;
  }

  .status {
    font-weight: 600;
  }

  .status.done,
  .muted {
    color: var(--text-secondary);
    font-weight: 400;
  }

  .section p,
  .section ul {
    margin: 0;
    font-size: var(--text-callout);
  }

  ul {
    padding-left: var(--space-4);
  }

  .entries {
    padding-left: 0;
    list-style: none;
  }

  .entries li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    font-variant-numeric: tabular-nums;
  }

  .entries li > span {
    min-width: 0;
  }

  .entries .btn {
    flex: none;
  }

  .manual {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin-top: var(--space-2);
  }

  .manual input {
    width: 72px;
  }

  .history {
    margin-top: var(--space-1);
    color: var(--text-secondary);
  }

  /* Six buttons do not fit in one row: they wrap, the primary ones stay together at the end. */
  /* It takes the focus on opening, so no field is changed by accident; it is not a control. */
  h2:focus-visible {
    outline: none;
  }

  .manual + .extras {
    margin-top: var(--space-2);
  }

  .extras {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .spacer {
    flex: 1 1 0;
    min-width: 0;
  }
</style>

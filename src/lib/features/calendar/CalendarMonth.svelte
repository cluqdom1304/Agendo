<script lang="ts">
  import { t } from "../../i18n";
  import { sortDay } from "../../ordering";
  import { spentLabel } from "../../schedule";
  import type { EventOccurrence, Tag, Task } from "../../types";
  import { timeRangeOf } from "../events/occurrences";
  import { isSameMonth, monthGrid, type WeekDay } from "./grid";
  import CalendarItem from "./CalendarItem.svelte";
  import { dayNumber, weekdayName } from "./labels";

  /** Items a day shows before the "more" link, at least; a taller window shows more. */
  const MIN_VISIBLE = 3;
  /** Height of an item with its gap, and of the rest of a cell (number and "more"). */
  const ITEM_PX = 23;
  const CELL_PX = 52;

  interface Props {
    anchor: string;
    firstDay: WeekDay;
    today: string;
    tasksByDate: Map<string, Task[]>;
    /** The events of each day, shown before its tasks. */
    eventsByDate?: Map<string, EventOccurrence[]>;
    /** Seconds of focus of each day (D-102). */
    focusSeconds?: Map<string, number>;
    label: string;
    onShowDay: (date: string) => void;
    /** Starts a task on a day; without it the cells have no «+». */
    onNewTask?: (date: string) => void;
    onOpenTask: (task: Task) => void;
    onToggleTask?: (task: Task) => void;
    onOpenEvent?: (eventId: string) => void;
    /** The task's tag, which gives its colour and the small name on the event. */
    tagOf?: (item: Pick<Task, "tagIds">) => Tag | undefined;
    /** How many more tags the task has besides the one shown. */
    moreTags?: (task: Task) => number;
    /** Pressed on an event: the parent starts dragging it towards a sidebar tag. */
    dragTask?: (event: PointerEvent, task: Task) => void;
  }

  let {
    anchor,
    firstDay,
    today,
    tasksByDate,
    eventsByDate,
    focusSeconds,
    label,
    onShowDay,
    onNewTask,
    onOpenTask,
    onToggleTask,
    onOpenEvent,
    tagOf,
    moreTags,
    dragTask,
  }: Props = $props();

  let monthEl = $state<HTMLElement>();
  let monthHeight = $state(0);

  $effect(() => {
    const node = monthEl;
    if (!node || typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(
      () => (monthHeight = node.clientHeight),
    );
    observer.observe(node);
    return () => observer.disconnect();
  });

  const grid = $derived(monthGrid(anchor, firstDay));
  const visible = $derived(
    Math.max(
      MIN_VISIBLE,
      Math.floor((monthHeight / grid.length - CELL_PX) / ITEM_PX),
    ),
  );
  const weeks = $derived(
    grid.map((week) =>
      week.map((date) => {
        const entries = [
          ...(eventsByDate?.get(date) ?? []).map((occurrence) => ({
            key: `e:${occurrence.eventId}:${occurrence.startDate}`,
            occurrence,
            task: null,
          })),
          ...sortDay(tasksByDate.get(date) ?? []).map((task) => ({
            key: `t:${task.id}`,
            occurrence: null,
            task,
          })),
        ];
        return {
          date,
          outside: !isSameMonth(date, anchor),
          isToday: date === today,
          shown: entries.slice(0, visible),
          hidden: Math.max(entries.length - visible, 0),
          focus: focusSeconds?.get(date) ?? 0,
        };
      }),
    ),
  );
</script>

<div
  class="month"
  role="grid"
  aria-label={label}
  bind:this={monthEl}
  style:--rows={weeks.length}
>
  <div class="row" role="row">
    {#each weeks[0] as day (day.date)}
      <div class="weekday" role="columnheader">{weekdayName(day.date)}</div>
    {/each}
  </div>
  {#each weeks as week (week[0].date)}
    <div class="row" role="row">
      {#each week as day (day.date)}
        <div
          class="cell"
          class:outside={day.outside}
          class:today={day.isToday}
          role="gridcell"
          data-date={day.date}
        >
          <div class="cell-head">
            {#if onNewTask}
              <button
                type="button"
                class="add"
                aria-label={t.calendar.createAt(day.date)}
                title={t.calendar.createAt(day.date)}
                onclick={() => onNewTask(day.date)}
              >
                <svg
                  viewBox="0 0 16 16"
                  width="12"
                  height="12"
                  aria-hidden="true"
                >
                  <path
                    d="M8 3v10M3 8h10"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="1.8"
                    stroke-linecap="round"
                  />
                </svg>
              </button>
            {/if}
            <button
              type="button"
              class="number"
              aria-label={t.calendar.goToDay(day.date)}
              onclick={() => onShowDay(day.date)}
            >
              {dayNumber(day.date)}
            </button>
          </div>
          {#each day.shown as entry (entry.key)}
            {#if entry.occurrence}
              {@const occurrence = entry.occurrence}
              <CalendarItem
                kind="event"
                id={occurrence.eventId}
                title={occurrence.title}
                time={timeRangeOf(occurrence)
                  ? (occurrence.startTime ?? "")
                  : ""}
                tag={tagOf?.(occurrence)}
                onOpen={() => onOpenEvent?.(occurrence.eventId)}
              />
            {:else if entry.task}
              {@const task = entry.task}
              <CalendarItem
                kind="task"
                id={task.id}
                title={task.title}
                time={task.dueTime ?? ""}
                tag={tagOf?.(task)}
                moreTags={moreTags?.(task)}
                done={task.isCompleted}
                priority={task.priority}
                onToggle={onToggleTask ? () => onToggleTask(task) : undefined}
                onPress={(event) => dragTask?.(event, task)}
                onOpen={() => onOpenTask(task)}
              />
            {/if}
          {/each}
          {#if day.hidden > 0}
            <button
              type="button"
              class="more"
              onclick={() => onShowDay(day.date)}
            >
              {t.calendar.more(day.hidden)}
            </button>
          {/if}
          {#if day.focus > 0}
            <button
              type="button"
              class="focus-total"
              data-focus-total
              onclick={() => onShowDay(day.date)}
            >
              {t.calendar.focusDay(spentLabel(day.focus))}
            </button>
          {/if}
        </div>
      {/each}
    </div>
  {/each}
</div>

<style>
  .month {
    display: grid;
    /* Plain 1fr rows grow to their content (the cell's own min-height sets the floor), so a
       full day never spills over the week below; a short window scrolls the month instead. */
    grid-template-rows: auto repeat(var(--rows), 1fr);
    height: 100%;
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
    --tag-fallback: var(--text-secondary);
  }

  .row {
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
  }

  .weekday {
    min-width: 0;
    padding: var(--space-2) var(--space-1);
    overflow: hidden;
    color: var(--text-secondary);
    font-size: var(--text-micro);
    font-weight: 600;
    letter-spacing: 0.04em;
    text-align: center;
    text-overflow: ellipsis;
    text-transform: uppercase;
    white-space: nowrap;
  }

  .cell {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    min-height: 96px;
    box-sizing: border-box;
    padding: var(--space-1);
    border-top: 1px solid var(--separator);
    border-left: 1px solid var(--separator);
  }

  .cell:first-child {
    border-left: 0;
  }

  .cell.outside {
    opacity: 0.62;
  }

  .cell-head {
    display: flex;
    flex: none;
    align-items: center;
  }

  /* Out of the way until the day is pointed at or reached with the keyboard. */
  .add {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    padding: 0;
    border: 0;
    border-radius: var(--radius-chip);
    background: none;
    color: var(--text-secondary);
    cursor: pointer;
    opacity: 0;
    transition: opacity var(--motion-instant) linear;
  }

  .cell:hover .add,
  .add:focus-visible {
    opacity: 1;
  }

  .add:hover {
    background: var(--bg-control-hover);
    color: var(--text-primary);
  }

  .number {
    display: grid;
    place-items: center;
    margin-left: auto;
    min-width: 24px;
    height: 24px;
    padding: 0 6px;
    border: 0;
    border-radius: var(--radius-chip);
    background: transparent;
    color: var(--text-primary);
    font: inherit;
    font-size: var(--text-caption);
    font-variant-numeric: tabular-nums;
    cursor: pointer;
    transition:
      background-color var(--motion-instant) linear,
      transform var(--motion-instant) var(--ease-out);
  }

  .number:hover {
    background: var(--bg-control-hover);
  }

  .number:active {
    transform: scale(0.9);
  }

  .cell.today .number {
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 600;
  }

  .more {
    align-self: flex-start;
    padding: 0 6px;
    border: 0;
    border-radius: var(--radius-small);
    background: transparent;
    color: var(--text-secondary);
    font: inherit;
    font-size: var(--text-micro);
    font-variant-numeric: tabular-nums;
    cursor: pointer;
    transition: background-color var(--motion-instant) linear;
  }

  .more:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .focus-total {
    flex: none;
    align-self: flex-start;
    max-width: 100%;
    margin-top: auto;
    padding: 0 6px;
    overflow: hidden;
    border: 1px solid color-mix(in srgb, var(--tag-fallback) 45%, transparent);
    border-radius: var(--radius-small);
    background: repeating-linear-gradient(
      135deg,
      color-mix(in srgb, var(--tag-fallback) 24%, var(--bg-card)) 0 4px,
      color-mix(in srgb, var(--tag-fallback) 5%, var(--bg-card)) 4px 10px
    );
    color: var(--text-primary);
    font: inherit;
    font-size: var(--text-micro);
    font-variant-numeric: tabular-nums;
    text-overflow: ellipsis;
    white-space: nowrap;
    cursor: pointer;
  }

  .number:focus-visible,
  .focus-total:focus-visible,
  .add:focus-visible,
  .more:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
</style>

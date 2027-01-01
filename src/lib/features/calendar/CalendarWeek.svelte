<script lang="ts">
  import { onMount, tick } from "svelte";

  import { t } from "../../i18n";
  import { findShortcut } from "../../keymap";
  import { timeRange } from "../../schedule";
  import type { EventOccurrence, Tag, Task } from "../../types";
  import { blockOf, isTimedBlock, timeRangeOf } from "../events/occurrences";
  import { columnDateAt, EventDrag } from "./eventDrag.svelte";
  import { focusDetail, type FocusSlot } from "./focusSlots";
  import CalendarItem from "./CalendarItem.svelte";
  import {
    addDays,
    foldLanes,
    HOUR_PX,
    layoutBlocks,
    type Block,
    MINUTES_PER_DAY,
    minutesToTime,
    SNAP_MINUTES,
    spanOf,
    timeToMinutes,
  } from "./grid";
  import { dayNumber, weekdayName } from "./labels";
  import { WeekCompose } from "./weekCompose.svelte";
  import type { Capture } from "../../naturalInput";
  import { captureOptions } from "../capture/capture.svelte";
  import CapturePreview from "../capture/CapturePreview.svelte";

  const FIRST_VISIBLE_HOUR = 7;
  /** Minutes a very short session is laid out with, so two of them do not pile up. */
  const MIN_FOCUS_MINUTES = 18;
  /** Pixels a block steps in from each side so the focus time behind it stays visible. */
  const FOCUS_INSET = 8;
  /** Width a block needs for its title; the ones that would be narrower are folded. */
  const MIN_LANE_PX = 46;
  /** Width of the button that gathers the folded ones. */
  const FOLD_PX = 30;

  interface Props {
    /** The columns: seven dates for a week, one for a day. */
    dates: string[];
    today: string;
    /** Minutes since midnight of the current time, for the "now" line. */
    nowMinutes: number;
    tasksByDate: Map<string, Task[]>;
    /** The events of each day: timed ones are blocks of the grid, the rest sit in the all-day row. */
    eventsByDate?: Map<string, EventOccurrence[]>;
    /** The focus time of each day, drawn behind tasks and events (D-102). */
    focusByDate?: Map<string, FocusSlot[]>;
    label: string;
    /** `duration` is only given when the span was dragged out (D-33). */
    onCreate: (
      title: string,
      date: string,
      time: string,
      duration?: number,
      capture?: Capture,
    ) => Promise<boolean>;
    onOpenTask: (task: Task) => void;
    /** The circle of a task was pressed. */
    onToggleTask?: (task: Task) => void;
    /** Opens a day on its own; without it the headings are plain text. */
    onShowDay?: (date: string) => void;
    onOpenEvent?: (eventId: string) => void;
    /** An event was dragged to `date` at `start` (minutes since midnight). */
    onMoveEvent?: (
      occurrence: EventOccurrence,
      date: string,
      start: number,
    ) => void;
    /** The lower edge of an event was dragged to `end`. */
    onResizeEvent?: (occurrence: EventOccurrence, end: number) => void;
    /** A timed task was dragged to `date` at `start` (minutes since midnight). */
    onMoveTask?: (task: Task, date: string, start: number) => void;
    /** The lower edge of a timed task was dragged to `end`. */
    onResizeTask?: (task: Task, end: number) => void;
    /** The tag of the task or event, which gives its colour and the small name on it. */
    tagOf?: (item: Pick<Task, "tagIds">) => Tag | undefined;
    /** How many more tags the task has besides the one shown. */
    moreTags?: (task: Task) => number;
    /** Pressed on an event: the parent starts dragging it towards a sidebar tag. */
    dragTask?: (event: PointerEvent, task: Task) => void;
  }

  let {
    dates,
    today,
    nowMinutes,
    tasksByDate,
    eventsByDate,
    focusByDate,
    label,
    tagOf,
    moreTags,
    dragTask,
    onCreate,
    onOpenTask,
    onToggleTask,
    onShowDay,
    onOpenEvent,
    onMoveEvent,
    onResizeEvent,
    onMoveTask,
    onResizeTask,
  }: Props = $props();

  type Item =
    | { kind: "task"; task: Task }
    | { kind: "event"; occurrence: EventOccurrence };

  let scroller: HTMLElement | undefined = $state();
  // The body scrolls and its scrollbar narrows the columns; the fixed rows above get the same
  // width taken away so every column line stays on the same x.
  let scrollbarWidth = $state(0);
  let columnWidth = $state(0);

  function measure() {
    if (!scroller) return;
    scrollbarWidth = Math.max(0, scroller.offsetWidth - scroller.clientWidth);
    columnWidth = Math.max(0, scroller.clientWidth - 52) / dates.length;
  }
  // Before the first measure nothing is folded.
  const maxLanes = $derived(
    columnWidth > 0
      ? Math.max(2, Math.floor((columnWidth - 2) / MIN_LANE_PX))
      : Infinity,
  );
  const week = new WeekCompose({
    hourPx: HOUR_PX,
    today: () => today,
    nowMinutes: () => nowMinutes,
    capture: (date) => captureOptions(today, date),
    onCreate: (...args) => onCreate(...args),
  });

  const eventDrag = new EventDrag<EventOccurrence>({
    hourPx: HOUR_PX,
    dateAt: columnDateAt,
    onMove: (...args) => onMoveEvent?.(...args),
    onResize: (...args) => onResizeEvent?.(...args),
  });

  const taskDrag = new EventDrag<Task>({
    hourPx: HOUR_PX,
    dateAt: columnDateAt,
    onMove: (...args) => onMoveTask?.(...args),
    onResize: (...args) => onResizeTask?.(...args),
  });

  // A press on a task block may become a move in the grid or, once the pointer reaches the
  // sidebar, a drag towards a tag; the tag drag only starts there so the two never overlap.
  let tagPress: { event: PointerEvent; task: Task } | null = null;

  function followPointer(event: PointerEvent) {
    if (!tagPress) return;
    const target = document.elementFromPoint?.(event.clientX, event.clientY);
    if (!target?.closest("[data-tag-drop]")) return;
    const { event: press, task } = tagPress;
    tagPress = null;
    taskDrag.cancel();
    dragTask?.(press, task);
  }

  function placeBlocks(
    blocks: Block<Item>[],
    overFocus: (start: number, span: number) => boolean,
  ) {
    const { shown, folded } = foldLanes(blocks, maxLanes);
    return {
      folded,
      placed: shown.map((block) => {
        const inset = overFocus(block.start, block.span) ? FOCUS_INSET : 0;
        const room = block.folded ? `(100% - ${FOLD_PX}px)` : "100%";
        const lane = `${room} / ${block.lanes}`;
        return {
          ...block,
          left: `calc(${lane} * ${block.lane} + ${1 + inset}px)`,
          width: `calc(${lane} - ${2 + inset * 2}px)`,
        };
      }),
    };
  }

  // Moving with the keyboard what the mouse drags. A block that changes day is drawn again in
  // another column, so the focus has to follow it.
  let announcement = $state("");
  let refocus: string | null = null;

  function onBlockKeydown(
    event: KeyboardEvent,
    block: Block<Item>,
    date: string,
  ) {
    const shortcut = findShortcut(event, "block");
    if (!shortcut?.startsWith("block")) return;
    event.preventDefault();
    event.stopPropagation();
    const { item, start, span } = block;
    if (item.kind === "task" && item.task.isCompleted) return;

    if (shortcut === "blockShorter" || shortcut === "blockLonger") {
      const step = shortcut === "blockLonger" ? SNAP_MINUTES : -SNAP_MINUTES;
      const end = start + span + step;
      if (end < start + SNAP_MINUTES || end > MINUTES_PER_DAY) return;
      if (item.kind === "task") onResizeTask?.(item.task, end);
      else onResizeEvent?.(item.occurrence, end);
      announcement = t.calendar.span(minutesToTime(start), minutesToTime(end));
      return;
    }

    const days =
      shortcut === "blockPreviousDay"
        ? -1
        : shortcut === "blockNextDay"
          ? 1
          : 0;
    const shift =
      shortcut === "blockEarlier"
        ? -SNAP_MINUTES
        : shortcut === "blockLater"
          ? SNAP_MINUTES
          : 0;
    const target = addDays(date, days);
    const next = start + shift;
    if (next < 0 || next + span > MINUTES_PER_DAY) return;
    // Out of the days on screen it would vanish from under the user.
    if (!dates.includes(target)) return;
    if (item.kind === "task") {
      refocus = `[data-task-id="${item.task.id}"] .open`;
      onMoveTask?.(item.task, target, next);
    } else {
      refocus = `[data-event-id="${item.occurrence.eventId}"] .open`;
      onMoveEvent?.(item.occurrence, target, next);
    }
    announcement = t.calendar.movedTo(
      `${weekdayName(target)} ${dayNumber(target)}`,
      minutesToTime(next),
    );
  }

  $effect(() => {
    void columns;
    if (refocus === null) return;
    void tick().then(() => {
      if (refocus === null) return;
      const moved = scroller?.querySelector<HTMLElement>(refocus);
      const lost =
        document.activeElement === null ||
        document.activeElement === document.body;
      if (moved && lost) moved.focus({ preventScroll: true });
      if (moved) refocus = null;
    });
  });

  const showNow = $derived(dates.includes(today));
  const columns = $derived(
    dates.map((date) => {
      const tasks = tasksByDate.get(date) ?? [];
      const occurrences = eventsByDate?.get(date) ?? [];
      const focus = layoutBlocks<FocusSlot>(
        (focusByDate?.get(date) ?? []).map((slot) => ({
          item: slot,
          key: slot.entry.id,
          start: slot.start,
          span: Math.max(slot.span, MIN_FOCUS_MINUTES),
        })),
      );
      const overFocus = (start: number, span: number) =>
        focus.some(
          (slot) => slot.start < start + span && start < slot.start + slot.span,
        );
      return {
        date,
        isToday: date === today,
        // The line starts on today's column and runs to the end of the week; the days
        // before it only get a faint trace.
        nowLine: today < date ? "full" : date === today ? "start" : "faint",
        allDay: tasks.filter((task) => task.dueTime === null),
        allDayEvents: occurrences.filter((item) => !isTimedBlock(item)),
        focus,
        ...placeBlocks(
          layoutBlocks<Item>([
            ...tasks
              .filter((task) => task.dueTime !== null)
              .map((task) => ({
                item: { kind: "task" as const, task },
                key: task.id,
                start: timeToMinutes(task.dueTime ?? "00:00"),
                span: spanOf(task),
              })),
            ...occurrences.filter(isTimedBlock).map((occurrence) => ({
              item: { kind: "event" as const, occurrence },
              key: occurrence.eventId,
              ...blockOf(occurrence),
            })),
          ]),
          overFocus,
        ),
      };
    }),
  );

  onMount(() => {
    if (!scroller) return;
    // A little above the line, or the label centred on it would be cut in half.
    const morning = FIRST_VISIBLE_HOUR * HOUR_PX - 12;
    // Late in the day the morning would leave the current hour out of sight.
    const now = (nowMinutes / 60) * HOUR_PX;
    const hidden = now > morning + scroller.clientHeight - HOUR_PX;
    scroller.scrollTop =
      showNow && hidden ? now - scroller.clientHeight / 2 : morning;
    measure();
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(measure);
    observer.observe(scroller);
    return () => observer.disconnect();
  });

  const top = (minutes: number) => (minutes / 60) * HOUR_PX;

  function focusOnMount(node: HTMLElement) {
    node.focus();
  }

  const hours = Array.from({ length: 24 }, (_, hour) => hour);
</script>

<svelte:window
  onpointermove={(event) => {
    week.pointerMove(event);
    eventDrag.pointerMove(event);
    taskDrag.pointerMove(event);
    followPointer(event);
  }}
  onpointerup={(event) => {
    week.pointerUp(event);
    eventDrag.pointerUp(event);
    taskDrag.pointerUp(event);
    tagPress = null;
  }}
  onkeydown={(event) => {
    if (event.key === "Escape") {
      eventDrag.cancel();
      taskDrag.cancel();
    }
  }}
/>

{#snippet dayName(date: string)}
  <span class="weekday">{weekdayName(date)}</span>
  <span class="number">{dayNumber(date)}</span>
{/snippet}

<p class="announcement" role="status">{announcement}</p>

<div
  class="grid"
  role="grid"
  aria-label={label}
  class:single={dates.length === 1}
  style:--columns={dates.length}
  style:--scrollbar-gap="{scrollbarWidth}px"
>
  <div class="row head" role="row">
    <div class="gutter"></div>
    {#each columns as column (column.date)}
      <div class="head-cell" class:today={column.isToday} role="columnheader">
        {#if onShowDay}
          <button
            type="button"
            class="day"
            aria-label={t.calendar.goToDay(column.date)}
            title={t.calendar.goToDay(column.date)}
            onclick={() => onShowDay(column.date)}
          >
            {@render dayName(column.date)}
          </button>
        {:else}
          {@render dayName(column.date)}
        {/if}
      </div>
    {/each}
  </div>

  <div class="row allday" role="row">
    <div class="gutter">{t.calendar.allDay}</div>
    {#each columns as column (column.date)}
      <div class="allday-cell" role="gridcell">
        {#each column.allDayEvents as occurrence (occurrence.eventId + occurrence.startDate)}
          <CalendarItem
            kind="event"
            id={occurrence.eventId}
            title={occurrence.title}
            tag={tagOf?.(occurrence)}
            onOpen={() => onOpenEvent?.(occurrence.eventId)}
          />
        {/each}
        {#each column.allDay as task (task.id)}
          <CalendarItem
            kind="task"
            id={task.id}
            title={task.title}
            tag={tagOf?.(task)}
            moreTags={moreTags?.(task)}
            done={task.isCompleted}
            priority={task.priority}
            onToggle={onToggleTask ? () => onToggleTask(task) : undefined}
            onPress={(event) => dragTask?.(event, task)}
            onOpen={() => onOpenTask(task)}
          />
        {/each}
      </div>
    {/each}
  </div>

  <div class="scroller" bind:this={scroller}>
    <div class="body" style:height="{24 * HOUR_PX}px">
      <div class="gutter hours">
        {#each hours as hour (hour)}
          <span style:top="{top(hour * 60)}px">{minutesToTime(hour * 60)}</span>
        {/each}
      </div>
      {#each columns as column (column.date)}
        <div
          class="column"
          class:today={column.isToday}
          role="gridcell"
          tabindex="0"
          aria-label={t.calendar.createAt(column.date)}
          data-date={column.date}
          data-slot-drop={column.date}
          style:--hour-px="{HOUR_PX}px"
          onpointerdown={(event) => week.pointerDown(event, column.date)}
          onkeydown={(event) => week.columnKeydown(event, column.date)}
        >
          {#each column.focus as slot (slot.item.entry.id)}
            {@const session = slot.item}
            {@const tag = tagOf?.(session.task)}
            {@const name = session.task.title || t.calendar.untitled}
            {@const detail = focusDetail(session)}
            <button
              type="button"
              class="focus-slot"
              class:running={session.running}
              style:--tag={tag?.colorHex}
              data-block
              data-focus-id={session.entry.id}
              style:top="{top(session.start)}px"
              style:height="{top(session.span) - 2}px"
              style:left="{(slot.lane / slot.lanes) * 100}%"
              style:width="calc({100 / slot.lanes}% - 2px)"
              title={t.calendar.openFocus(name, detail)}
              onclick={() => onOpenTask(session.task)}
            >
              <span class="title">{t.calendar.focusSlot(name)}</span>
              <span class="time">{detail}</span>
            </button>
          {/each}
          {#each column.placed as block (block.item.kind === "task" ? `t:${block.item.task.id}` : `e:${block.item.occurrence.eventId}:${block.item.occurrence.startDate}`)}
            {#if block.item.kind === "task"}
              {@const task = block.item.task}
              <CalendarItem
                kind="task"
                layout="block"
                id={task.id}
                title={task.title}
                time={timeRange(task.dueTime ?? "", task.durationMinutes)}
                tag={tagOf?.(task)}
                moreTags={moreTags?.(task)}
                done={task.isCompleted}
                priority={task.priority}
                dragging={taskDrag.preview?.subject === task}
                top={top(block.start)}
                height={top(block.span) - 2}
                left={block.left}
                width={block.width}
                resizeLabel={t.calendar.resizeTask(
                  task.title || t.calendar.untitled,
                )}
                onToggle={onToggleTask ? () => onToggleTask(task) : undefined}
                onPress={(event) => {
                  tagPress = { event, task };
                  taskDrag.begin(
                    event,
                    task,
                    "move",
                    column.date,
                    block.start,
                    block.span,
                  );
                }}
                onResizePress={(event) =>
                  taskDrag.begin(
                    event,
                    task,
                    "resize",
                    column.date,
                    block.start,
                    block.span,
                  )}
                onkeydown={(event) => onBlockKeydown(event, block, column.date)}
                onOpen={() => {
                  if (!taskDrag.consumeClick()) onOpenTask(task);
                }}
              />
            {:else}
              {@const occurrence = block.item.occurrence}
              <CalendarItem
                kind="event"
                layout="block"
                id={occurrence.eventId}
                title={occurrence.title}
                time={timeRangeOf(occurrence) ?? ""}
                tag={tagOf?.(occurrence)}
                dragging={eventDrag.preview?.subject === occurrence}
                top={top(block.start)}
                height={top(block.span) - 2}
                left={block.left}
                width={block.width}
                resizeLabel={t.events.resizeHandle(
                  occurrence.title || t.calendar.untitled,
                )}
                onPress={(event) =>
                  eventDrag.begin(
                    event,
                    occurrence,
                    "move",
                    column.date,
                    block.start,
                    block.span,
                  )}
                onResizePress={(event) =>
                  eventDrag.begin(
                    event,
                    occurrence,
                    "resize",
                    column.date,
                    block.start,
                    block.span,
                  )}
                onkeydown={(event) => onBlockKeydown(event, block, column.date)}
                onOpen={() => {
                  if (!eventDrag.consumeClick())
                    onOpenEvent?.(occurrence.eventId);
                }}
              />
            {/if}
          {/each}

          {#each column.folded as group (group.start)}
            <button
              type="button"
              class="folded"
              data-block
              style:top="{top(group.start)}px"
              style:height="{top(group.span) - 2}px"
              style:width="{FOLD_PX - 2}px"
              aria-label={t.calendar.foldedLabel(group.count)}
              title={t.calendar.foldedLabel(group.count)}
              onclick={() => onShowDay?.(column.date)}
            >
              +{group.count}
            </button>
          {/each}

          {#if eventDrag.preview && eventDrag.preview.date === column.date}
            {@const preview = eventDrag.preview}
            <div
              class="ghost"
              data-drag-preview
              style:top="{top(preview.start)}px"
              style:height="{top(preview.end - preview.start) - 2}px"
            >
              <span class="time">
                {t.calendar.span(
                  minutesToTime(preview.start),
                  minutesToTime(preview.end),
                )}
              </span>
              {preview.subject.title || t.calendar.untitled}
            </div>
          {/if}

          {#if taskDrag.preview && taskDrag.preview.date === column.date}
            {@const preview = taskDrag.preview}
            <div
              class="ghost"
              data-drag-preview
              style:top="{top(preview.start)}px"
              style:height="{top(preview.end - preview.start) - 2}px"
            >
              <span class="time">
                {t.calendar.span(
                  minutesToTime(preview.start),
                  minutesToTime(preview.end),
                )}
              </span>
              {preview.subject.title || t.calendar.untitled}
            </div>
          {/if}

          {#if showNow}
            <div
              class="now {column.nowLine}"
              data-now-line={column.nowLine}
              style:top="{top(nowMinutes)}px"
            ></div>
          {/if}

          {#if week.selection && week.selection.date === column.date}
            <div
              class="selection"
              data-selection
              style:top="{top(week.selection.start)}px"
              style:height="{top(week.selection.end - week.selection.start)}px"
            >
              <span class="span-label">
                {t.calendar.span(
                  minutesToTime(week.selection.start),
                  minutesToTime(week.selection.end),
                )}
              </span>
              {#if week.compose && !week.drag}
                <input
                  class="quick"
                  data-quick-create
                  type="text"
                  autocomplete="off"
                  aria-label={t.calendar.quickTitleLabel}
                  placeholder={t.calendar.quickTitlePlaceholder}
                  bind:value={week.title}
                  use:focusOnMount
                  onkeydown={(event) => week.quickKeydown(event)}
                  onblur={() => void week.commit()}
                />
                <CapturePreview capture={week.capture} {today} floating />
              {/if}
            </div>
          {/if}
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .grid {
    display: flex;
    flex-direction: column;
    min-height: 0;
    height: 100%;
    user-select: none;
    /* Untagged items stay neutral: the accent is kept for what is "now" (D-101). */
    --tag-fallback: var(--text-secondary);
  }

  .row {
    display: grid;
    grid-template-columns: 52px repeat(var(--columns, 1), minmax(0, 1fr));
    padding-right: var(--scrollbar-gap, 0px);
    flex: none;
  }

  .gutter {
    color: var(--text-secondary);
    font-size: var(--text-caption);
    font-weight: 500;
    padding: 4px 6px 0 0;
    line-height: 1.25;
    text-align: right;
  }

  .head-cell {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-1);
    min-width: 0;
    height: 40px;
    padding: 0 2px;
    overflow: hidden;
    border-left: 1px solid var(--separator);
    color: var(--text-secondary);
    font-size: var(--text-micro);
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }

  .day {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    min-width: 0;
    padding: 3px 6px;
    border: 0;
    border-radius: var(--radius-control);
    background: none;
    color: inherit;
    font: inherit;
    letter-spacing: inherit;
    text-transform: inherit;
    cursor: pointer;
  }

  .day:hover {
    background: var(--bg-control-hover);
  }

  .day:focus-visible,
  .folded:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }

  .head-cell .weekday {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .head-cell .number {
    display: inline-grid;
    flex: none;
    place-items: center;
    min-width: 26px;
    height: 26px;
    font-size: var(--text-headline);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    letter-spacing: 0;
    color: var(--text-primary);
  }

  .head-cell.today .number {
    padding: 0 6px;
    border-radius: var(--radius-chip);
    background: var(--accent);
    color: var(--on-accent);
  }

  .allday {
    border-top: 1px solid var(--separator);
    border-bottom: 1px solid var(--separator);
    min-height: 28px;
  }

  /* A day with many all-day items scrolls on its own, so the hour grid below keeps its room
     in a short window. */
  .allday-cell {
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-height: 110px;
    padding: 3px 2px;
    overflow-y: auto;
    border-left: 1px solid var(--separator);
    min-width: 0;
  }

  .scroller {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
  }

  .body {
    position: relative;
    display: grid;
    grid-template-columns: 52px repeat(var(--columns, 1), minmax(0, 1fr));
  }

  .hours {
    position: relative;
    padding: 0;
    font-variant-numeric: tabular-nums;
  }

  .hours span {
    position: absolute;
    right: 6px;
    transform: translateY(-50%);
  }

  .hours span:first-child {
    transform: none;
  }

  .column {
    position: relative;
    border-left: 1px solid var(--separator);
    background-image: repeating-linear-gradient(
      to bottom,
      var(--separator) 0,
      var(--separator) 1px,
      transparent 1px,
      transparent var(--hour-px)
    );
    cursor: crosshair;
  }

  /* On its own the day needs no mark: the tint only tells it from its neighbours. */
  .grid:not(.single) .column.today {
    background-color: color-mix(in srgb, var(--accent) 5%, transparent);
  }

  /* Focus time is a hatched backdrop, unlike the solid blocks of tasks and events. */
  .focus-slot {
    position: absolute;
    display: flex;
    flex-direction: column;
    justify-content: safe flex-end;
    min-height: 14px;
    padding: 1px 6px;
    overflow: hidden;
    border: 1px solid
      color-mix(in srgb, var(--tag, var(--tag-fallback)) 45%, transparent);
    border-radius: var(--radius-small);
    background: repeating-linear-gradient(
      135deg,
      color-mix(in srgb, var(--tag, var(--tag-fallback)) 24%, var(--bg-card)) 0
        4px,
      color-mix(in srgb, var(--tag, var(--tag-fallback)) 5%, var(--bg-card)) 4px
        10px
    );
    color: var(--text-primary);
    font: inherit;
    font-size: var(--text-micro);
    line-height: 1.2;
    text-align: left;
    cursor: pointer;
  }

  .focus-slot.running {
    border-style: dashed;
  }

  .focus-slot:hover {
    border-color: var(--tag, var(--tag-fallback));
  }

  .focus-slot:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }

  .focus-slot span {
    flex: none;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .focus-slot .title {
    font-weight: 600;
  }

  .focus-slot .time {
    font-variant-numeric: tabular-nums;
  }

  .folded {
    position: absolute;
    right: 1px;
    min-height: 18px;
    padding: 3px 0;
    border: 0;
    border-radius: var(--radius-small);
    background: var(--bg-control);
    color: var(--text-primary);
    font: inherit;
    font-size: var(--text-micro);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    cursor: pointer;
  }

  .folded:hover {
    background: var(--bg-control-hover);
  }

  .ghost {
    position: absolute;
    right: 2px;
    left: 0;
    z-index: 2;
    box-sizing: border-box;
    min-height: 18px;
    padding: 3px 6px;
    overflow: hidden;
    border-radius: var(--radius-small);
    background: var(--ink);
    box-shadow: var(--shadow-raised);
    color: var(--on-ink);
    font-size: var(--text-caption);
    font-weight: 600;
    line-height: 15px;
    pointer-events: none;
  }

  .ghost .time {
    display: block;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .announcement {
    position: absolute;
    width: 1px;
    height: 1px;
    margin: 0;
    overflow: hidden;
    clip-path: inset(50%);
  }

  .now {
    position: absolute;
    inset-inline: 0;
    z-index: 3;
    height: 1px;
    margin-top: -0.5px;
    background: var(--accent);
    pointer-events: none;
  }

  .now.faint {
    opacity: 0.3;
  }

  .now.start::before {
    content: "";
    position: absolute;
    left: -4px;
    top: -3.5px;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 0 2px var(--bg-window-solid);
  }

  .selection {
    position: absolute;
    inset-inline: 2px;
    z-index: 2;
    padding: 2px 6px;
    border-radius: var(--radius-small);
    background: color-mix(in srgb, var(--ink) 14%, transparent);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--ink) 55%, transparent);
    font-size: var(--text-micro);
    pointer-events: none;
  }

  .selection .span-label {
    color: var(--text-primary);
    font-variant-numeric: tabular-nums;
  }

  .quick {
    display: block;
    width: 100%;
    margin-top: 2px;
    padding: 2px 6px;
    border: 0;
    border-radius: var(--radius-small);
    background: var(--bg-popover);
    color: var(--text-primary);
    font: inherit;
    font-size: var(--text-caption);
    pointer-events: auto;
    user-select: text;
  }

  .quick:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 0;
  }
</style>

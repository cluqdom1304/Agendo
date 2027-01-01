<script lang="ts">
  import { t } from "../../i18n";
  import type { Tag } from "../../types";
  import Checkbox from "../todo/Checkbox.svelte";

  // A task or an event in the calendar. They differ in shape and not only in colour: a task is
  // an outlined card with the circle that completes it; an event is filled with its colour.
  // `line` is the one of the month and the all-day row; `block` takes a stretch of the hours.
  interface Props {
    kind: "task" | "event";
    id: string;
    title: string;
    layout?: "line" | "block";
    time?: string;
    tag?: Tag;
    /** How many more tags there are besides the one shown. */
    moreTags?: number;
    done?: boolean;
    priority?: number;
    /** Height of a block, which decides how many lines of title fit whole. */
    height?: number;
    top?: number;
    left?: string;
    width?: string;
    dragging?: boolean;
    resizeLabel?: string;
    onOpen: () => void;
    onToggle?: () => void;
    onPress?: (event: PointerEvent) => void;
    onResizePress?: (event: PointerEvent) => void;
    onkeydown?: (event: KeyboardEvent) => void;
  }

  let {
    kind,
    id,
    title,
    layout = "line",
    time = "",
    tag,
    moreTags = 0,
    done = false,
    priority = 0,
    height = 0,
    top,
    left,
    width,
    dragging = false,
    resizeLabel,
    onOpen,
    onToggle,
    onPress,
    onResizePress,
    onkeydown,
  }: Props = $props();

  const LINE_PX = 15;
  const PADDING_PX = 6;
  /** From this height a block also has room for the name of its tag. */
  const TAG_HEIGHT_PX = 72;

  const name = $derived(title || t.calendar.untitled);
  const isBlock = $derived(layout === "block");
  const tagName = $derived(
    tag ? tag.name + (moreTags > 0 ? ` +${moreTags}` : "") : "",
  );
  const showTag = $derived(
    tagName !== "" && (!isBlock || height >= TAG_HEIGHT_PX),
  );
  const details = $derived([time, tagName].filter((part) => part !== ""));
  const linesIn = (pixels: number) =>
    Math.max(1, Math.floor((pixels - PADDING_PX) / LINE_PX));
</script>

<!-- The whole card opens with the mouse; the keyboard has the button inside. -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div
  class="item {layout} {kind}"
  class:short={isBlock && height < 2 * LINE_PX + PADDING_PX}
  class:done
  class:dragging
  data-block={isBlock ? "" : undefined}
  data-task-id={kind === "task" ? id : undefined}
  data-event-id={kind === "event" ? id : undefined}
  style:--tag={tag?.colorHex}
  style:--lines={linesIn(height - LINE_PX * (showTag ? 2 : 1))}
  style:--lines-narrow={isBlock ? linesIn(height) : 2}
  style:top={top === undefined ? undefined : `${top}px`}
  style:height={isBlock ? `${height}px` : undefined}
  style:left
  style:width
  title={[name, ...details].join("\n")}
  onpointerdown={onPress}
  onclick={onOpen}
>
  {#if onToggle}
    <!-- Its own press and click: completing must neither drag nor open the task. -->
    <span
      class="check"
      onpointerdown={(event) => event.stopPropagation()}
      onclick={(event) => event.stopPropagation()}
    >
      <Checkbox
        checked={done}
        {priority}
        compact
        label={(done ? t.today.markOpen(name) : t.today.markDone(name)) +
          t.priority.suffix(priority)}
        {onToggle}
      />
    </span>
  {/if}
  <button
    type="button"
    class="open"
    aria-label={t.calendar.itemLabel(kind, name, details)}
    {onkeydown}
  >
    <span class="title">{name}</span>
    {#if time}<span class="time">{time}</span>{/if}
    {#if showTag}<span class="tag-name">{tagName}</span>{/if}
  </button>
  {#if onResizePress}
    <span
      class="handle"
      data-resize
      title={resizeLabel}
      onpointerdown={(event) => {
        event.stopPropagation();
        onResizePress(event);
      }}
      onclick={(event) => event.stopPropagation()}
    ></span>
  {/if}
</div>

<style>
  .item {
    --colour: var(--tag, var(--text-secondary));
    container-type: inline-size;
    position: relative;
    display: flex;
    flex: none;
    align-items: flex-start;
    gap: 5px;
    box-sizing: border-box;
    min-width: 0;
    padding: 3px 6px;
    overflow: hidden;
    border-radius: var(--radius-small);
    color: var(--text-primary);
    font-size: var(--text-caption);
    line-height: 15px;
    cursor: pointer;
    transition: background-color var(--motion-instant) linear;
  }

  .task {
    background: color-mix(in srgb, var(--colour) 12%, var(--bg-card));
    box-shadow: inset 0 0 0 1px var(--border-subtle);
  }

  .task:hover {
    background: color-mix(in srgb, var(--colour) 22%, var(--bg-card));
  }

  .event {
    background: color-mix(in srgb, var(--colour) 36%, var(--bg-card));
  }

  .event:hover {
    background: color-mix(in srgb, var(--colour) 46%, var(--bg-card));
  }

  .block {
    position: absolute;
    min-height: 18px;
    touch-action: none;
    cursor: grab;
  }

  .block.short {
    padding-block: 1px;
    align-items: center;
  }

  /* Inset so the ring is not cut by the scrolling cell or hour grid. */
  .item:has(.open:focus-visible) {
    z-index: 1;
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }

  .dragging {
    opacity: 0.35;
  }

  .check {
    display: grid;
    flex: none;
  }

  .open {
    display: flex;
    flex: 1;
    min-width: 0;
    padding: 0;
    border: 0;
    outline: none;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: inherit;
  }

  .line .open,
  .short .open {
    align-items: baseline;
    gap: 6px;
  }

  .block:not(.short) .open {
    flex-direction: column;
  }

  .title {
    min-width: 0;
    max-width: 100%;
    overflow: hidden;
    font-weight: 500;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .line .title,
  .short .title {
    flex: 1;
  }

  .event .title {
    font-weight: 600;
  }

  .block:not(.short) .title {
    display: -webkit-box;
    overflow-wrap: break-word;
    white-space: normal;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: var(--lines);
    line-clamp: var(--lines);
  }

  .done .title {
    color: var(--text-secondary);
    text-decoration: line-through;
  }

  .time,
  .tag-name {
    flex: none;
    max-width: 100%;
    overflow: hidden;
    color: color-mix(in srgb, var(--text-primary) 86%, transparent);
    font-size: var(--text-micro);
    font-variant-numeric: tabular-nums;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .line .tag-name {
    flex: 0 1 auto;
    min-width: 0;
  }

  /* In a narrow card the title comes first: the hour is in the grid, and everything is in the
     tooltip and in the name that screen readers say. */
  @container (max-width: 210px) {
    .line .tag-name {
      display: none;
    }
  }

  @container (max-width: 130px) {
    .line .time,
    .short .time {
      display: none;
    }
  }

  @container (max-width: 92px) {
    .time,
    .tag-name {
      display: none;
    }

    .block:not(.short) .title,
    .line .title {
      display: -webkit-box;
      overflow-wrap: break-word;
      white-space: normal;
      -webkit-box-orient: vertical;
      -webkit-line-clamp: var(--lines-narrow);
      line-clamp: var(--lines-narrow);
    }
  }

  @container (max-width: 64px) {
    /* Here almost any word has to be cut. */
    .title {
      hyphens: auto;
    }

    .check {
      display: none;
    }
  }

  .handle {
    position: absolute;
    right: 0;
    bottom: 0;
    left: 0;
    height: 7px;
    cursor: ns-resize;
  }

  .short .handle {
    height: 4px;
  }

  .handle::after {
    content: "";
    position: absolute;
    bottom: 2px;
    left: 50%;
    width: 18px;
    height: 2px;
    margin-left: -9px;
    border-radius: 1px;
    background: currentColor;
    opacity: 0;
    transition: opacity var(--motion-instant) linear;
  }

  .item:hover .handle::after {
    opacity: 0.5;
  }
</style>

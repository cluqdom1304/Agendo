// Calendar arithmetic on local calendar dates (`YYYY-MM-DD`). Days are counted in UTC so a
// daylight-saving change can never move a date: the zone only matters for "today", which the
// caller reads once with `toLocalIsoDate`.
import type { Task } from "../../types";

/** 0 = Sunday … 6 = Saturday, like `Date.getDay`. */
export type WeekDay = 0 | 1 | 2 | 3 | 4 | 5 | 6;

const DAY_MS = 86_400_000;
const pad = (value: number, width = 2) => String(value).padStart(width, "0");

function toUtc(iso: string): number {
  const [year, month, day] = iso.split("-").map(Number);
  return Date.UTC(year, month - 1, day);
}

function fromUtc(ms: number): string {
  const date = new Date(ms);
  return `${pad(date.getUTCFullYear(), 4)}-${pad(date.getUTCMonth() + 1)}-${pad(date.getUTCDate())}`;
}

export function addDays(iso: string, days: number): string {
  return fromUtc(toUtc(iso) + days * DAY_MS);
}

/** Whole days from `from` to `to` (negative when `to` is earlier). */
export function daysBetween(from: string, to: string): number {
  return Math.round((toUtc(to) - toUtc(from)) / DAY_MS);
}

/** Same day of another month, or the last day when that month is shorter (31 Jan + 1 → 28 Feb). */
export function addMonths(iso: string, months: number): string {
  const [year, month, day] = iso.split("-").map(Number);
  const index = year * 12 + (month - 1) + months;
  const targetYear = Math.floor(index / 12);
  const targetMonth = index % 12;
  const lastDay = new Date(
    Date.UTC(targetYear, targetMonth + 1, 0),
  ).getUTCDate();
  return `${pad(targetYear, 4)}-${pad(targetMonth + 1)}-${pad(Math.min(day, lastDay))}`;
}

export function weekdayOf(iso: string): WeekDay {
  return new Date(toUtc(iso)).getUTCDay() as WeekDay;
}

export function startOfWeek(iso: string, firstDay: WeekDay): string {
  return addDays(iso, -((weekdayOf(iso) - firstDay + 7) % 7));
}

/** The seven dates of the week containing `iso`. */
export function weekDates(iso: string, firstDay: WeekDay): string[] {
  const start = startOfWeek(iso, firstDay);
  return Array.from({ length: 7 }, (_, index) => addDays(start, index));
}

/** Whole weeks covering the month of `iso` (4 to 6 rows), including days of the neighbours. */
export function monthGrid(iso: string, firstDay: WeekDay): string[][] {
  const first = `${iso.slice(0, 7)}-01`;
  const last = addDays(addMonths(first, 1), -1);
  const weeks: string[][] = [];
  for (
    let start = startOfWeek(first, firstDay);
    start <= last;
    start = addDays(start, 7)
  ) {
    weeks.push(weekDates(start, firstDay));
  }
  return weeks;
}

export function isSameMonth(a: string, b: string): boolean {
  return a.slice(0, 7) === b.slice(0, 7);
}

interface WeekInfo {
  firstDay: number;
}

/** The week starts where the system says (Windows setting through `Intl`); Monday if unknown. */
export function systemFirstDay(
  locale: string = typeof navigator === "undefined" ? "es" : navigator.language,
): WeekDay {
  try {
    const intlLocale = new Intl.Locale(locale) as Intl.Locale & {
      getWeekInfo?: () => WeekInfo;
      weekInfo?: WeekInfo;
    };
    const info = intlLocale.getWeekInfo?.() ?? intlLocale.weekInfo;
    if (info && info.firstDay >= 1 && info.firstDay <= 7) {
      return (info.firstDay % 7) as WeekDay;
    }
  } catch {
    // An invalid locale tag falls through to the default.
  }
  return 1;
}

// ---- time of day ----------------------------------------------------------------------

export const MINUTES_PER_DAY = 24 * 60;
/** Pixels per hour of the time grid. The whole day is 24 of them; the grid scrolls. */
export const HOUR_PX = 60;
/** Dragging snaps to this many minutes. */
export const SNAP_MINUTES = 15;

export function timeToMinutes(time: string): number {
  const [hours, minutes] = time.split(":").map(Number);
  return hours * 60 + minutes;
}

export function minutesToTime(minutes: number): string {
  const clamped = Math.min(
    Math.max(Math.round(minutes), 0),
    MINUTES_PER_DAY - 1,
  );
  return `${pad(Math.floor(clamped / 60))}:${pad(clamped % 60)}`;
}

/** The quarter hour a pointer position falls in, as its start minute. */
export function quarterOf(minutes: number): number {
  const start = Math.floor(minutes / SNAP_MINUTES) * SNAP_MINUTES;
  return Math.min(Math.max(start, 0), MINUTES_PER_DAY - SNAP_MINUTES);
}

/** The span between two pointer positions, ordered (dragging upwards works too). */
export function snapSpan(
  fromMinutes: number,
  toMinutes: number,
): { start: number; end: number } {
  const a = quarterOf(fromMinutes);
  const b = quarterOf(toMinutes);
  return { start: Math.min(a, b), end: Math.max(a, b) + SNAP_MINUTES };
}

// ---- layout of one day's timed tasks ---------------------------------------------------

/** Minutes a timed task without a duration occupies on the grid. */
export const BLOCK_MINUTES = 30;

/** Minutes a task occupies on the grid: its duration, or [`BLOCK_MINUTES`] if it has none. */
export function spanOf(task: Task): number {
  return task.durationMinutes ?? BLOCK_MINUTES;
}

export interface PlacedTask {
  task: Task;
  start: number;
  /** Minutes the block lasts. */
  span: number;
  lane: number;
  lanes: number;
}

/** Something that takes a stretch of the day on the grid: a timed task or event. */
export interface Block<T> {
  item: T;
  start: number;
  /** Minutes the block lasts. */
  span: number;
  lane: number;
  lanes: number;
}

/** Blocks side by side when they would overlap; `key` breaks ties between equal starts. */
export function layoutBlocks<T>(
  entries: readonly { item: T; key: string; start: number; span: number }[],
): Block<T>[] {
  const sorted = entries.toSorted(
    (a, b) => a.start - b.start || (a.key < b.key ? -1 : a.key > b.key ? 1 : 0),
  );
  const placed: Block<T>[] = [];
  let cluster: Block<T>[] = [];
  let clusterEnd = -1;
  const laneEnds: number[] = [];

  const closeCluster = () => {
    for (const block of cluster) block.lanes = laneEnds.length;
    cluster = [];
    laneEnds.length = 0;
  };

  for (const { item, start, span } of sorted) {
    if (start >= clusterEnd) closeCluster();
    let lane = laneEnds.findIndex((end) => end <= start);
    if (lane < 0) lane = laneEnds.length;
    laneEnds[lane] = start + span;
    clusterEnd = Math.max(clusterEnd, start + span);
    const block: Block<T> = { item, start, span, lane, lanes: 1 };
    cluster.push(block);
    placed.push(block);
  }
  closeCluster();
  return placed;
}

/** Blocks that did not fit side by side, gathered in one button over the time they take. */
export interface FoldedBlocks {
  start: number;
  span: number;
  count: number;
}

/**
 * Keeps at most `max` blocks side by side so their titles can be read, and folds the rest of
 * each group of overlapping blocks. `blocks` come from [`layoutBlocks`], in order of start.
 */
export function foldLanes<T>(
  blocks: readonly Block<T>[],
  max: number,
): { shown: (Block<T> & { folded: boolean })[]; folded: FoldedBlocks[] } {
  const shown: (Block<T> & { folded: boolean })[] = [];
  const folded: FoldedBlocks[] = [];
  let clusterEnd = -1;
  let hidden: FoldedBlocks | null = null;
  for (const block of blocks) {
    const end = block.start + block.span;
    if (block.start >= clusterEnd) hidden = null;
    clusterEnd = Math.max(clusterEnd, end);
    if (block.lanes <= max) {
      shown.push({ ...block, folded: false });
    } else if (block.lane < max - 1) {
      shown.push({ ...block, lanes: max - 1, folded: true });
    } else if (hidden) {
      hidden.span = Math.max(hidden.start + hidden.span, end) - hidden.start;
      hidden.count += 1;
    } else {
      hidden = { start: block.start, span: block.span, count: 1 };
      folded.push(hidden);
    }
  }
  return { shown, folded };
}

/** Tasks with a time, side by side when their blocks would overlap. */
export function layoutDay(tasks: readonly Task[]): PlacedTask[] {
  return layoutBlocks(
    tasks
      .filter((task) => task.dueTime !== null)
      .map((task) => ({
        item: task,
        key: task.id,
        start: timeToMinutes(task.dueTime ?? "00:00"),
        span: spanOf(task),
      })),
  ).map(({ item, ...rest }) => ({ task: item, ...rest }));
}

/** Dated tasks by day, in the order given. */
export function tasksByDate(tasks: readonly Task[]): Map<string, Task[]> {
  const days = new Map<string, Task[]>();
  for (const task of tasks) {
    if (task.dueDate === null) continue;
    const day = days.get(task.dueDate);
    if (day) day.push(task);
    else days.set(task.dueDate, [task]);
  }
  return days;
}

/** The day column of the time grid under a point and the quarter hour it falls on (F24-01). */
export function slotAt(
  x: number,
  y: number,
): { date: string; minutes: number } | null {
  if (typeof document.elementFromPoint !== "function") return null;
  const column = document
    .elementFromPoint(x, y)
    ?.closest<HTMLElement>("[data-slot-drop]");
  const date = column?.dataset.slotDrop;
  if (!column || !date) return null;
  // The column's box moves with the scroll, so the distance from its top is the time.
  const offset = y - column.getBoundingClientRect().top;
  return { date, minutes: quarterOf((offset / HOUR_PX) * 60) };
}

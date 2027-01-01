// Single table of keyboard shortcuts (SPEC §9). Components ask `findShortcut`; no key is
// hard-coded anywhere else.

export type ShortcutId =
  | "openSearch"
  | "quickOpen"
  | "newTask"
  | "newTaskToday"
  | "confirmTitle"
  | "cancelTitle"
  | "toggleComplete"
  | "deleteTask"
  | "undo"
  | "selectPrevious"
  | "selectNext"
  | "viewList"
  | "viewDay"
  | "viewWeek"
  | "viewMonth"
  | "goAgenda"
  | "goNotes"
  | "goToday"
  | "blockEarlier"
  | "blockLater"
  | "blockPreviousDay"
  | "blockNextDay"
  | "blockShorter"
  | "blockLonger";

/** Where the keyboard focus is: a title input, the list itself (body or a row), a task or event
 * of the calendar, or elsewhere. */
export type FocusContext = "title" | "list" | "block" | "other";

export interface Binding {
  id: ShortcutId;
  /** `KeyboardEvent.key`, compared case-insensitively. */
  key: string;
  /** Physical key (`KeyboardEvent.code`); when set it is compared instead of `key`, which
   * Shift changes (Shift+1 is `!`). */
  code?: string;
  ctrl?: boolean;
  shift?: boolean;
  alt?: boolean;
  /** `anywhere` also fires while typing; the others only in their focus context. */
  scope: FocusContext | "anywhere";
}

export const BINDINGS: readonly Binding[] = [
  { id: "openSearch", key: "k", ctrl: true, scope: "anywhere" },
  { id: "quickOpen", key: "p", ctrl: true, scope: "anywhere" },
  { id: "newTask", key: "n", ctrl: true, scope: "anywhere" },
  { id: "newTaskToday", key: "n", ctrl: true, shift: true, scope: "anywhere" },
  { id: "confirmTitle", key: "Enter", scope: "title" },
  { id: "cancelTitle", key: "Escape", scope: "title" },
  { id: "toggleComplete", key: " ", scope: "list" },
  { id: "deleteTask", key: "Delete", scope: "list" },
  { id: "undo", key: "z", ctrl: true, scope: "list" },
  { id: "selectPrevious", key: "ArrowUp", scope: "list" },
  { id: "selectNext", key: "ArrowDown", scope: "list" },
  { id: "viewList", key: "1", ctrl: true, scope: "anywhere" },
  { id: "viewDay", key: "2", ctrl: true, scope: "anywhere" },
  { id: "viewWeek", key: "3", ctrl: true, scope: "anywhere" },
  { id: "viewMonth", key: "4", ctrl: true, scope: "anywhere" },
  {
    id: "goAgenda",
    key: "1",
    code: "Digit1",
    ctrl: true,
    shift: true,
    scope: "anywhere",
  },
  {
    id: "goNotes",
    key: "2",
    code: "Digit2",
    ctrl: true,
    shift: true,
    scope: "anywhere",
  },
  {
    id: "goToday",
    key: "3",
    code: "Digit3",
    ctrl: true,
    shift: true,
    scope: "anywhere",
  },
  { id: "blockEarlier", key: "ArrowUp", alt: true, scope: "block" },
  { id: "blockLater", key: "ArrowDown", alt: true, scope: "block" },
  { id: "blockPreviousDay", key: "ArrowLeft", alt: true, scope: "block" },
  { id: "blockNextDay", key: "ArrowRight", alt: true, scope: "block" },
  {
    id: "blockShorter",
    key: "ArrowUp",
    alt: true,
    shift: true,
    scope: "block",
  },
  {
    id: "blockLonger",
    key: "ArrowDown",
    alt: true,
    shift: true,
    scope: "block",
  },
];

const KEY_NAMES: Record<string, string> = {
  " ": "Espacio",
  Enter: "Intro",
  Escape: "Esc",
  Delete: "Supr",
  ArrowUp: "↑",
  ArrowDown: "↓",
  ArrowLeft: "←",
  ArrowRight: "→",
};

/** The keys of a shortcut as they are written on the keyboard, to show them. */
export function keysOf(binding: Binding): string[] {
  return [
    ...(binding.ctrl ? ["Ctrl"] : []),
    ...(binding.alt ? ["Alt"] : []),
    ...(binding.shift ? ["Mayús"] : []),
    KEY_NAMES[binding.key] ?? binding.key.toUpperCase(),
  ];
}

export const ROW_ATTRIBUTE = "data-task-row";
export const TITLE_ATTRIBUTE = "data-title-input";

export function focusContextOf(target: EventTarget | null): FocusContext {
  if (!(target instanceof Element)) return "list";
  if (target.hasAttribute(TITLE_ATTRIBUTE)) return "title";
  if (target.hasAttribute(ROW_ATTRIBUTE)) return "list";
  if (target === document.body || target === document.documentElement) {
    return "list";
  }
  return "other";
}

export function findShortcut(
  event: KeyboardEvent,
  context: FocusContext,
): ShortcutId | null {
  const ctrl = event.ctrlKey || event.metaKey;
  const binding = BINDINGS.find(
    (candidate) =>
      (candidate.code
        ? candidate.code === event.code
        : candidate.key.toLowerCase() === event.key.toLowerCase()) &&
      Boolean(candidate.ctrl) === ctrl &&
      Boolean(candidate.shift) === event.shiftKey &&
      Boolean(candidate.alt) === event.altKey &&
      (candidate.scope === "anywhere" || candidate.scope === context),
  );
  return binding?.id ?? null;
}

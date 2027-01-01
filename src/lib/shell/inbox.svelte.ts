/** Below this window width the inbox panel hides so the content keeps its room (F20-04). */
export const INBOX_HIDE_WIDTH = 1100;
/** Below this one it starts folded in the calendar, whose days need the room for the titles. */
export const INBOX_CALENDAR_WIDTH = 1360;

/**
 * Whether the inbox panel shows. The user's choice survives a narrow spell: the panel hides
 * while the window is narrow and comes back when it widens, unless the user folded it.
 */
export class InboxState {
  #wanted = $state(true);
  #narrow = $state(false);
  #tight = $state(false);
  /** The choice made in a tight calendar, apart from the one of the other sections. */
  #wantedTight = $state(false);

  constructor(width: number) {
    this.setWidth(width);
  }

  /** The window is wide enough to offer the panel at all. */
  get available(): boolean {
    return !this.#narrow;
  }

  get open(): boolean {
    return this.#wanted && !this.#narrow;
  }

  /** Whether it shows beside the calendar. */
  get openInCalendar(): boolean {
    return !this.#narrow && (this.#tight ? this.#wantedTight : this.#wanted);
  }

  toggle(inCalendar = false): void {
    if (this.#narrow) return;
    if (inCalendar && this.#tight) this.#wantedTight = !this.#wantedTight;
    else this.#wanted = !this.#wanted;
  }

  setWidth(width: number): void {
    this.#tight = width < INBOX_CALENDAR_WIDTH;
    this.#narrow = width < INBOX_HIDE_WIDTH;
  }
}

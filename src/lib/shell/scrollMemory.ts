/** How long the content of a view may take to grow back to where it was left. */
const SETTLE_MS = 1500;

/** What the user does to scroll by hand: from then on the saved position no longer applies. */
const USER_INPUT = ["wheel", "pointerdown", "keydown", "touchstart"] as const;

/**
 * Where each section was left, for as long as the app runs. Changing section destroys its view,
 * so without this every visit would start at the top.
 */
export class ScrollMemory {
  readonly #positions = new Map<string, number>();

  positionOf(key: string): number {
    return this.#positions.get(key) ?? 0;
  }

  /** Attachment for the scroller of a section: restores its position and keeps it up to date. */
  attach(key: string): (node: HTMLElement) => () => void {
    return (node) => {
      const target = this.positionOf(key);
      let expected = 0;
      let observer: ResizeObserver | undefined;
      let timer: ReturnType<typeof setTimeout> | undefined;

      const settle = () => {
        observer?.disconnect();
        observer = undefined;
        clearTimeout(timer);
        for (const name of USER_INPUT) node.removeEventListener(name, settle);
      };
      const restore = () => {
        // Something else moved it (a task being revealed): that position wins.
        if (Math.abs(node.scrollTop - expected) > 1) return settle();
        node.scrollTop = target;
        expected = node.scrollTop;
        if (Math.abs(expected - target) <= 1) settle();
      };
      const remember = () => {
        // While the content is still growing the position is clamped, not chosen.
        if (!observer) this.#positions.set(key, node.scrollTop);
      };

      if (target > 0) {
        if (typeof ResizeObserver !== "undefined") {
          observer = new ResizeObserver(restore);
          for (const child of node.children) observer.observe(child);
          timer = setTimeout(settle, SETTLE_MS);
          for (const name of USER_INPUT) {
            node.addEventListener(name, settle, { passive: true });
          }
        }
        restore();
      }
      node.addEventListener("scroll", remember, { passive: true });
      return () => {
        settle();
        node.removeEventListener("scroll", remember);
      };
    };
  }
}

export const scrollMemory = new ScrollMemory();

<script lang="ts">
  import { onMount, type Snippet } from "svelte";

  interface Props {
    label: string;
    closeLabel: string;
    onClose: () => void;
    /** Room for two columns (a list next to its preview). */
    wide?: boolean;
    /** Docked to the right edge as a card, the way the reference shows a task (F26.1). */
    side?: boolean;
    /** Of a fixed size and with no padding: the content lays out its own panes. */
    paned?: boolean;
    children: Snippet;
  }

  let {
    label,
    closeLabel,
    onClose,
    wide = false,
    side = false,
    paned = false,
    children,
  }: Props = $props();

  let dialog = $state<HTMLDivElement>();
  // A text selection that starts in a field and ends outside also clicks the backdrop: only a
  // press that began there closes, or the drag would throw away what was typed.
  let pressedBackdrop = false;

  const FOCUSABLE =
    'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

  /** What Tab really stops at: the other tabs or options of a group are out of its way. */
  const stops = () =>
    [...(dialog?.querySelectorAll<HTMLElement>(FOCUSABLE) ?? [])].filter(
      (element) => element.tabIndex >= 0,
    );

  onMount(() => {
    const opener = document.activeElement;
    // The field that wants the focus, else the first control that is not the close button.
    const target =
      dialog?.querySelector<HTMLElement>("[data-autofocus]") ??
      stops().find((element) => !element.classList.contains("close"));
    (target ?? dialog)?.focus();
    return () => {
      if (opener instanceof HTMLElement) opener.focus();
    };
  });

  function onkeydown(event: KeyboardEvent) {
    // The dialog owns the keyboard while it is open: nothing reaches the document shortcuts.
    event.stopPropagation();
    if (event.key === "Escape") {
      event.preventDefault();
      onClose();
      return;
    }
    if (event.key !== "Tab" || !dialog) return;
    const items = stops();
    if (items.length === 0) {
      event.preventDefault();
      return;
    }
    const first = items[0];
    const last = items[items.length - 1];
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus();
    }
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div
  class="backdrop"
  class:side
  class:paned
  onmousedown={(event) =>
    (pressedBackdrop = event.target === event.currentTarget)}
  onclick={() => {
    if (pressedBackdrop) onClose();
  }}
>
  <div
    bind:this={dialog}
    class="dialog ui-form"
    class:wide
    class:side
    class:paned
    role="dialog"
    aria-modal="true"
    aria-label={label}
    tabindex="-1"
    {onkeydown}
    onclick={(event) => event.stopPropagation()}
  >
    <button
      type="button"
      class="close"
      aria-label={closeLabel}
      onclick={onClose}
    >
      <svg viewBox="0 0 10 10" width="10" height="10" aria-hidden="true">
        <path
          d="M1.5 1.5l7 7M8.5 1.5l-7 7"
          fill="none"
          stroke="currentColor"
          stroke-width="1.6"
          stroke-linecap="round"
        />
      </svg>
    </button>
    {@render children()}
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: var(--z-modal);
    display: flex;
    justify-content: center;
    align-items: flex-start;
    padding-top: 8vh;
    background: var(--backdrop);
    animation: fade-in var(--motion-base) var(--ease-out);
  }

  .dialog {
    position: relative;
    box-sizing: border-box;
    width: min(520px, calc(100vw - 2 * var(--space-6)));
    max-height: 84vh;
    --dialog-surface: var(--bg-popover);
    padding: 22px var(--space-6) var(--space-6);
    overflow-x: hidden;
    overflow-y: auto;
    overscroll-behavior: contain;
    border-radius: var(--radius-sheet);
    background: var(--dialog-surface);
    box-shadow: var(--shadow-modal);
    outline: none;
    animation: sheet-in var(--motion-spring) var(--ease-spring);
  }

  .dialog.wide {
    width: min(760px, calc(100vw - 2 * var(--space-6)));
  }

  /* Clear of the top bar: in a small window its buttons would sit on the corner of the dialog. */
  .backdrop.paned {
    align-items: center;
    padding: var(--top-bar-height) 0 var(--panel-gap);
  }

  /* The same size in every section, so nothing jumps when changing from one to another. */
  .dialog.paned {
    width: min(840px, calc(100vw - 2 * var(--space-4)));
    height: min(620px, 100%);
    max-height: none;
    padding: 0;
    overflow: hidden;
  }

  .dialog.paned .close {
    position: absolute;
    top: 14px;
    right: 14px;
    margin: 0;
  }

  /* The side card sits over the content, under the top bar, with the same gap as the panels. */
  .backdrop.side {
    justify-content: flex-end;
    align-items: stretch;
    padding: var(--top-bar-height) var(--panel-gap) var(--panel-gap);
    background: color-mix(in srgb, var(--backdrop) 45%, transparent);
  }

  .dialog.side {
    width: min(400px, calc(100vw - 2 * var(--space-4)));
    max-height: none;
    border-radius: var(--radius-panel);
    --dialog-surface: var(--bg-panel);
    animation: slide-in-right var(--motion-spring) var(--ease-spring);
  }

  /* Stays in the corner while a long dialog scrolls. Its margins add up to no height, so the
     title starts where it would without it. */
  .close {
    position: sticky;
    /* Measured from inside the padding of the dialog (22 px): 12 px from its edge. */
    top: -10px;
    z-index: 2;
    margin: -10px -12px -16px auto;
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    padding: 0;
    border: 0;
    border-radius: var(--radius-chip);
    background: color-mix(
      in srgb,
      var(--text-primary) 9%,
      var(--dialog-surface)
    );
    color: var(--text-secondary);
    cursor: pointer;
    transition:
      background-color var(--motion-instant) linear,
      color var(--motion-instant) linear,
      transform var(--motion-instant) var(--ease-out);
  }

  .close:hover {
    background: color-mix(
      in srgb,
      var(--text-primary) 16%,
      var(--dialog-surface)
    );
    color: var(--text-primary);
  }

  .close:active {
    transform: scale(0.9);
  }

  .close:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
</style>

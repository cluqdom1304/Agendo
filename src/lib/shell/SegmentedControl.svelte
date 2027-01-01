<script lang="ts" generics="T extends string">
  interface Option {
    value: T;
    label: string;
  }

  interface Props {
    options: readonly Option[];
    value: T;
    label: string;
    onChange: (value: T) => void;
  }

  let { options, value, label, onChange }: Props = $props();

  const index = $derived(
    Math.max(
      0,
      options.findIndex((option) => option.value === value),
    ),
  );

  // The keys of a group of options: Tab reaches the chosen one and the arrows change it.
  function onkeydown(event: KeyboardEvent & { currentTarget: HTMLElement }) {
    const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[
      event.key
    ];
    if (step === undefined) return;
    event.preventDefault();
    const next = (index + step + options.length) % options.length;
    const buttons = event.currentTarget.querySelectorAll("button");
    onChange(options[next].value);
    buttons[next]?.focus();
  }
</script>

<div
  class="segmented"
  role="radiogroup"
  tabindex="-1"
  {onkeydown}
  aria-label={label}
  style:--count={options.length}
  style:--index={index}
>
  {#each options as option, at (option.value)}
    <button
      type="button"
      role="radio"
      tabindex={at === index ? 0 : -1}
      aria-checked={option.value === value}
      class:active={option.value === value}
      onclick={() => onChange(option.value)}
    >
      {option.label}
    </button>
  {/each}
</div>

<style>
  .segmented {
    position: relative;
    display: inline-grid;
    grid-auto-columns: 1fr;
    grid-auto-flow: column;
    padding: 2px;
    border-radius: var(--radius-chip);
    background: var(--bg-control);
  }

  /* One thumb that slides between equal columns: only its transform changes. */
  .segmented::before {
    content: "";
    position: absolute;
    top: 2px;
    bottom: 2px;
    left: 2px;
    width: calc((100% - 4px) / var(--count));
    border-radius: var(--radius-chip);
    background: var(--ink);
    box-shadow: var(--shadow-raised);
    transform: translateX(calc(var(--index) * 100%));
    transition: transform var(--motion-spring) var(--ease-spring);
  }

  button {
    position: relative;
    min-height: 24px;
    padding: 0 14px;
    border: 0;
    border-radius: var(--radius-chip);
    background: transparent;
    color: var(--text-secondary);
    font: inherit;
    font-size: var(--text-caption);
    font-weight: 500;
    white-space: nowrap;
    cursor: pointer;
    transition:
      color var(--motion-base) var(--ease-out),
      transform var(--motion-fast) var(--ease-spring);
  }

  button:hover {
    color: var(--text-primary);
  }

  /* The label over the dark thumb turns light with it. */
  button.active {
    color: var(--on-ink);
    font-weight: 600;
  }

  button:active {
    transform: scale(0.96);
  }

  button:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
</style>

<script lang="ts">
  import { t } from "../../i18n";
  import { BINDINGS, keysOf, type ShortcutId } from "../../keymap";

  const l = t.settings.shortcuts;

  const GROUPS: { heading: string; ids: ShortcutId[] }[] = [
    {
      heading: l.groups.anywhere,
      ids: ["openSearch", "quickOpen", "newTask", "newTaskToday"],
    },
    {
      heading: l.groups.views,
      ids: ["goToday", "goAgenda", "goNotes"],
    },
    {
      heading: l.groups.agenda,
      ids: ["viewList", "viewDay", "viewWeek", "viewMonth"],
    },
    {
      heading: l.groups.list,
      ids: [
        "selectPrevious",
        "selectNext",
        "toggleComplete",
        "deleteTask",
        "undo",
        "confirmTitle",
        "cancelTitle",
      ],
    },
    {
      heading: l.groups.calendar,
      ids: [
        "blockEarlier",
        "blockLater",
        "blockPreviousDay",
        "blockNextDay",
        "blockShorter",
        "blockLonger",
      ],
    },
  ];

  const keys = (id: ShortcutId) => {
    const binding = BINDINGS.find((known) => known.id === id);
    return binding ? keysOf(binding) : [];
  };
</script>

{#each GROUPS as group, index (group.heading)}
  <section aria-labelledby="settings-keys-{index}">
    <h4 id="settings-keys-{index}">{group.heading}</h4>
    <dl class="card">
      {#each group.ids as id (id)}
        <div class="key-row">
          <dt>{l.names[id]}</dt>
          <dd>
            {#each keys(id) as key (key)}<kbd>{key}</kbd>{/each}
          </dd>
        </div>
      {/each}
    </dl>
  </section>
{/each}

<style>
  dl {
    margin: 0;
  }

  .key-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    min-height: 38px;
    box-sizing: border-box;
    padding: 6px 14px;
    font-size: var(--text-callout);
  }

  dd {
    display: flex;
    flex: none;
    gap: 4px;
    margin: 0;
  }

  kbd {
    min-width: 22px;
    box-sizing: border-box;
    padding: 2px 7px;
    border-radius: var(--radius-small);
    background: var(--bg-control);
    box-shadow: inset 0 0 0 1px var(--border-subtle);
    color: var(--text-primary);
    font: inherit;
    font-size: var(--text-caption);
    font-weight: 600;
    text-align: center;
  }
</style>

<script lang="ts">
  import { t } from "../../i18n";
  import SettingRow from "./SettingRow.svelte";

  interface Props {
    busy: boolean;
    onExportNotes: (format: "markdown" | "html") => void;
    onExportJson: () => void;
    onImportMarkdown: () => void;
    onImportEnex: () => void;
  }

  let {
    busy,
    onExportNotes,
    onExportJson,
    onImportMarkdown,
    onImportEnex,
  }: Props = $props();
  const l = t.settings;

  // Each button says «Exportar…» or «Importar…»; its full name is for screen readers.
  const GROUPS = [
    {
      id: "settings-import",
      heading: l.importHeading,
      action: l.importAction,
      rows: [
        {
          ...l.importMarkdown,
          run: () => onImportMarkdown(),
        },
        { ...l.importEnex, run: () => onImportEnex() },
      ],
    },
    {
      id: "settings-export",
      heading: l.exportHeading,
      action: l.exportAction,
      rows: [
        { ...l.exportMarkdown, run: () => onExportNotes("markdown") },
        { ...l.exportHtml, run: () => onExportNotes("html") },
        { ...l.exportJson, run: () => onExportJson() },
      ],
    },
  ];
</script>

{#each GROUPS as group (group.id)}
  <section aria-labelledby={group.id}>
    <h4 id={group.id}>{group.heading}</h4>
    <div class="card">
      {#each group.rows as row (row.name)}
        <SettingRow title={row.title} hint={row.hint}>
          {#snippet control({ describedby })}
            <button
              type="button"
              class="btn"
              aria-label={row.name}
              aria-describedby={describedby}
              disabled={busy}
              onclick={row.run}
            >
              {group.action}
            </button>
          {/snippet}
        </SettingRow>
      {/each}
    </div>
  </section>
{/each}

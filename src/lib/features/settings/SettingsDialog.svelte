<script lang="ts">
  import { onMount, tick } from "svelte";
  import { open, save } from "@tauri-apps/plugin-dialog";
  import { appInfo } from "../../api";

  import { toLocalIsoDate } from "../../dates";
  import { t } from "../../i18n";
  import Modal from "../../shell/Modal.svelte";
  import type { SettingsStore } from "../../stores/settings.svelte";
  import type { AppInfo, ExportFormat } from "../../types";
  import SettingsAbout from "./SettingsAbout.svelte";
  import SettingsAppearance from "./SettingsAppearance.svelte";
  import SettingsBackups from "./SettingsBackups.svelte";
  import SettingsExchange from "./SettingsExchange.svelte";
  import SettingsGeneral from "./SettingsGeneral.svelte";
  import SettingsShortcuts from "./SettingsShortcuts.svelte";

  interface Props {
    store: SettingsStore;
    onClose: () => void;
    /** The data was replaced: views must load it again. */
    onRestored: () => void;
    pickSavePath?: (defaultName: string) => Promise<string | null>;
    pickOpenPath?: () => Promise<string | null>;
    /** Folder to write exported notes into, or to read Markdown files from. */
    pickFolder?: () => Promise<string | null>;
    pickJsonPath?: (defaultName: string) => Promise<string | null>;
    pickEnexPaths?: () => Promise<string[]>;
    now?: () => Date;
    loadInfo?: () => Promise<AppInfo>;
  }

  const filters = [
    { name: t.settings.backupFilter, extensions: ["agendo"] },
    { name: t.settings.backupFilterLegacy, extensions: ["sqlite"] },
  ];

  let {
    store,
    onClose,
    onRestored,
    pickSavePath = (defaultName) => save({ defaultPath: defaultName, filters }),
    pickOpenPath = async () => {
      const chosen = await open({ multiple: false, directory: false, filters });
      return typeof chosen === "string" ? chosen : null;
    },
    pickFolder = async () => {
      const chosen = await open({ directory: true, multiple: false });
      return typeof chosen === "string" ? chosen : null;
    },
    pickJsonPath = (defaultName) =>
      save({
        defaultPath: defaultName,
        filters: [{ name: t.settings.jsonFilter, extensions: ["json"] }],
      }),
    pickEnexPaths = async () => {
      const chosen = await open({
        multiple: true,
        directory: false,
        filters: [{ name: t.settings.enexFilter, extensions: ["enex"] }],
      });
      return Array.isArray(chosen) ? chosen : [];
    },
    now = () => new Date(),
    loadInfo = appInfo,
  }: Props = $props();

  const TABS = [
    {
      id: "general",
      ...t.settings.tabs.general,
      icon: "M2.5 5h6M12 5h1.5M2.5 11H4M7.5 11h6M10.2 3.3a1.7 1.7 0 110 3.4 1.7 1.7 0 010-3.4zM5.8 9.3a1.7 1.7 0 110 3.4 1.7 1.7 0 010-3.4z",
    },
    {
      id: "appearance",
      ...t.settings.tabs.appearance,
      icon: "M8 2.2a5.8 5.8 0 100 11.6zM8 2.2a5.8 5.8 0 010 11.6",
    },
    {
      id: "backups",
      ...t.settings.tabs.backups,
      icon: "M8 1.8l5 1.9v3.9c0 3-2.1 5.3-5 6.6-2.9-1.3-5-3.6-5-6.6V3.7zM5.8 8l1.6 1.6 2.9-3.1",
    },
    {
      id: "exchange",
      ...t.settings.tabs.exchange,
      icon: "M5 13V3M2.5 5.5L5 3l2.5 2.5M11 3v10M8.5 10.5L11 13l2.5-2.5",
    },
    {
      id: "shortcuts",
      ...t.settings.tabs.shortcuts,
      icon: "M2.5 4h11a1 1 0 011 1v6a1 1 0 01-1 1h-11a1 1 0 01-1-1V5a1 1 0 011-1zM4 6.7h.1M6.7 6.7h.1M9.3 6.7h.1M12 6.7h.1M5 9.5h6",
    },
    {
      id: "about",
      ...t.settings.tabs.about,
      icon: "M8 2.2a5.8 5.8 0 110 11.6A5.8 5.8 0 018 2.2zM8 7.3v3.4M8 5.1v.1",
    },
  ] as const;
  type TabId = (typeof TABS)[number]["id"];

  let current = $state<TabId>("general");
  let tablist = $state<HTMLElement>();
  let panel = $state<HTMLElement>();
  const tab = $derived(TABS.find((known) => known.id === current) ?? TABS[0]);

  function show(id: TabId) {
    if (id === current) return;
    current = id;
    // What was said about another section would be out of place here.
    if (!store.busy) store.notice = null;
    if (panel) panel.scrollTop = 0;
  }

  async function onTabKeydown(event: KeyboardEvent) {
    const at = TABS.findIndex((known) => known.id === current);
    const next = {
      ArrowDown: (at + 1) % TABS.length,
      ArrowUp: (at - 1 + TABS.length) % TABS.length,
      Home: 0,
      End: TABS.length - 1,
    }[event.key];
    if (next === undefined) return;
    event.preventDefault();
    show(TABS[next].id);
    await tick();
    tablist?.querySelector<HTMLElement>("[aria-selected='true']")?.focus();
  }

  onMount(() => {
    void store.loadAutostart();
    void store.refreshAutoBackupLast();
    store.notice = null;
  });

  async function createBackup() {
    const path = await pickSavePath(
      t.settings.backupFileName(toLocalIsoDate(now())),
    );
    if (path) await store.createBackup(path);
  }

  async function exportNotes(format: ExportFormat) {
    const path = await pickFolder();
    if (path) await store.exportNotes(format, path);
  }

  async function exportJson() {
    const path = await pickJsonPath(
      t.settings.jsonFileName(toLocalIsoDate(now())),
    );
    if (path) await store.exportJson(path);
  }

  async function importMarkdown() {
    const path = await pickFolder();
    if (path && (await store.importMarkdown(path))) onRestored();
  }

  async function importEnex() {
    const paths = await pickEnexPaths();
    if (paths.length > 0 && (await store.importEnex(paths))) onRestored();
  }

  async function restoreBackup(): Promise<boolean> {
    const path = await pickOpenPath();
    if (!path) return false;
    if (await store.restoreBackup(path)) onRestored();
    return true;
  }
</script>

<Modal label={t.settings.title} closeLabel={t.settings.close} paned {onClose}>
  <div class="settings">
    <div class="side">
      <h2>{t.settings.title}</h2>
      <div
        bind:this={tablist}
        class="tabs"
        role="tablist"
        aria-orientation="vertical"
        aria-label={t.settings.sections}
      >
        {#each TABS as item (item.id)}
          <button
            type="button"
            role="tab"
            id="settings-tab-{item.id}"
            class="tab"
            aria-selected={item.id === current}
            aria-controls="settings-panel"
            tabindex={item.id === current ? 0 : -1}
            data-autofocus={item.id === current ? "" : undefined}
            onclick={() => show(item.id)}
            onkeydown={onTabKeydown}
          >
            <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
              <path
                d={item.icon}
                fill="none"
                stroke="currentColor"
                stroke-width="1.4"
                stroke-linecap="round"
                stroke-linejoin="round"
              />
            </svg>
            {item.label}
          </button>
        {/each}
      </div>
    </div>

    <div class="main">
      <!-- Focusable so a section with nothing to press can still be scrolled with the keys. -->
      <div
        bind:this={panel}
        class="panel"
        role="tabpanel"
        id="settings-panel"
        aria-labelledby="settings-tab-{current}"
        tabindex="0"
      >
        <header>
          <h3>{tab.label}</h3>
          <p>{tab.description}</p>
        </header>
        {#if current === "general"}
          <SettingsGeneral {store} />
        {:else if current === "appearance"}
          <SettingsAppearance {store} />
        {:else if current === "backups"}
          <SettingsBackups
            {store}
            onCreate={createBackup}
            onRestore={restoreBackup}
          />
        {:else if current === "exchange"}
          <SettingsExchange
            busy={store.busy}
            onExportNotes={(format) => void exportNotes(format)}
            onExportJson={() => void exportJson()}
            onImportMarkdown={() => void importMarkdown()}
            onImportEnex={() => void importEnex()}
          />
        {:else if current === "shortcuts"}
          <SettingsShortcuts />
        {:else}
          <SettingsAbout {loadInfo} />
        {/if}
      </div>

      <!-- Always in view, whatever the section has scrolled. -->
      {#if store.busy}
        <p class="notice" role="status">{t.settings.working}</p>
      {:else if store.notice}
        <p
          class="notice"
          class:error={store.notice.kind === "error"}
          role={store.notice.kind === "error" ? "alert" : "status"}
        >
          {store.notice.text}
        </p>
      {/if}
    </div>
  </div>
</Modal>

<style>
  .settings {
    display: grid;
    grid-template-columns: 212px minmax(0, 1fr);
    height: 100%;
    min-height: 0;
  }

  .side {
    display: flex;
    flex-direction: column;
    min-height: 0;
    padding: 20px 10px;
    overflow-y: auto;
    border-right: 1px solid var(--separator);
    background: color-mix(in srgb, var(--text-primary) 3%, transparent);
  }

  h2 {
    margin: 0 0 14px;
    padding: 0 12px;
  }

  .tabs {
    display: grid;
    gap: 2px;
  }

  .tab {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 36px;
    padding: 6px 12px;
    border: 0;
    border-radius: var(--radius-control);
    background: none;
    color: var(--text-secondary);
    font: inherit;
    font-size: var(--text-callout);
    font-weight: 500;
    text-align: left;
    cursor: pointer;
    transition: background-color var(--motion-instant) linear;
  }

  .tab svg {
    flex: none;
  }

  .tab:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .tab[aria-selected="true"] {
    background: var(--bg-active);
    color: var(--text-primary);
    font-weight: 600;
  }

  .tab:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }

  .main {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }

  .panel {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 22px;
    min-height: 0;
    padding: 20px var(--space-6) var(--space-6);
    overflow: hidden auto;
    overscroll-behavior: contain;
    scrollbar-gutter: stable;
    outline: none;
  }

  .panel:focus-visible {
    box-shadow: inset 0 0 0 2px var(--accent);
    border-radius: var(--radius-sheet);
  }

  .panel > :global(*) {
    flex: none;
  }

  header {
    padding-right: 36px;
  }

  h3 {
    margin: 0;
    color: var(--text-primary);
    font-family: var(--font-display);
    font-size: var(--text-heading);
    line-height: 1.25;
  }

  header p {
    margin: 4px 0 0;
    color: var(--text-secondary);
    font-size: var(--text-callout);
    line-height: 1.4;
  }

  /* Shared by every section: a heading and a card of rows parted by a hairline. */
  .panel :global(h4) {
    margin: 0 0 8px;
    font-size: var(--text-callout);
    font-weight: 600;
  }

  .panel :global(.card) {
    overflow: hidden;
    border-radius: var(--radius-card);
    background: var(--bg-card);
  }

  .panel :global(.card > * + *) {
    border-top: 1px solid var(--separator);
  }

  .panel :global(.note) {
    margin: 8px 0 0;
    padding: 0 14px;
    color: var(--text-secondary);
    font-size: var(--text-caption);
    line-height: 1.4;
  }

  .notice {
    flex: none;
    margin: 0;
    padding: 12px var(--space-6);
    border-top: 1px solid var(--separator);
    font-size: var(--text-callout);
    font-weight: 500;
    line-height: 1.4;
  }

  .notice.error {
    background: color-mix(in srgb, var(--danger) 12%, transparent);
  }
</style>

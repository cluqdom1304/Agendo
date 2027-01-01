<script lang="ts">
  import { onMount } from "svelte";

  import { t } from "../../i18n";
  import type { AppInfo } from "../../types";

  interface Props {
    loadInfo: () => Promise<AppInfo>;
  }

  let { loadInfo }: Props = $props();

  let info = $state.raw<AppInfo | null>(null);
  let failed = $state(false);
  let technicalOpen = $state(false);

  onMount(async () => {
    try {
      info = await loadInfo();
    } catch {
      failed = true;
    }
  });

  function formatBytes(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    const units = ["KB", "MB", "GB"];
    let value = bytes / 1024;
    let unit = 0;
    while (value >= 1024 && unit < units.length - 1) {
      value /= 1024;
      unit += 1;
    }
    return `${value.toLocaleString("es-ES", { maximumFractionDigits: 1 })} ${units[unit]}`;
  }

  const l = t.settings.aboutRows;
  const contents = $derived(
    info
      ? [
          [l.tasks, String(info.tasks)],
          [l.notes, String(info.notes)],
          [l.tags, String(info.tags)],
          [l.attachments, String(info.attachments)],
          [l.size, formatBytes(info.databaseBytes)],
          [l.dataDir, info.dataDir],
        ]
      : [],
  );
  const technical = $derived(
    info
      ? [
          [l.build, t.settings.aboutBuild[info.build]],
          [l.os, `${info.os} (${info.arch})`],
          [l.webview, info.webviewVersion ?? t.settings.aboutUnknown],
          [l.tauri, info.tauriVersion],
          [l.sqlite, info.sqliteVersion],
          [l.schema, String(info.schemaVersion)],
        ]
      : [],
  );
</script>

<section class="identity" aria-label={t.settings.about}>
  <p class="app">
    Agendo
    {#if info}<span>{l.version} <b>{info.version}</b></span>{/if}
  </p>
  <p class="privacy">{t.settings.aboutPrivacy}</p>
</section>

{#if failed}
  <p class="failed" role="alert">{t.settings.aboutFailed}</p>
{:else if !info}
  <p class="privacy" role="status">{t.settings.aboutLoading}</p>
{:else}
  <section aria-labelledby="settings-data">
    <h4 id="settings-data">{t.settings.aboutData}</h4>
    {@render list(contents)}
  </section>
  <section>
    <button
      type="button"
      class="btn"
      aria-expanded={technicalOpen}
      onclick={() => (technicalOpen = !technicalOpen)}
    >
      {technicalOpen ? t.settings.technicalHide : t.settings.technicalShow}
    </button>
    {#if technicalOpen}
      <div class="technical">{@render list(technical)}</div>
    {/if}
  </section>
{/if}

{#snippet list(rows: string[][])}
  <dl class="card">
    {#each rows as [label, value] (label)}
      <div class="fact">
        <dt>{label}</dt>
        <dd>{value}</dd>
      </div>
    {/each}
  </dl>
{/snippet}

<style>
  .identity {
    display: grid;
    gap: 6px;
    padding: 14px;
    border-radius: var(--radius-card);
    background: var(--bg-card);
  }

  .app {
    display: flex;
    align-items: baseline;
    gap: 10px;
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--text-heading);
    font-weight: 700;
  }

  .app span {
    color: var(--text-secondary);
    font-family: var(--font-ui);
    font-size: var(--text-callout);
    font-weight: 500;
  }

  .app b {
    font-weight: 600;
  }

  .privacy {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-callout);
    line-height: 1.45;
  }

  .failed {
    margin: 0;
    color: var(--danger);
    font-size: var(--text-callout);
  }

  dl {
    margin: 0;
  }

  .fact {
    display: flex;
    justify-content: space-between;
    gap: var(--space-4);
    padding: 9px 14px;
    font-size: var(--text-callout);
  }

  dt {
    flex: none;
    color: var(--text-secondary);
  }

  dd {
    margin: 0;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    overflow-wrap: anywhere;
    text-align: right;
    user-select: text;
  }

  .technical {
    margin-top: var(--space-3);
  }
</style>

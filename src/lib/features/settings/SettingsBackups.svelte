<script lang="ts">
  import { t } from "../../i18n";
  import {
    AUTO_BACKUP_KEEP_CHOICES,
    AUTO_BACKUP_MODES,
    type AutoBackupMode,
    type SettingsStore,
  } from "../../stores/settings.svelte";
  import SettingRow from "./SettingRow.svelte";

  interface Props {
    store: SettingsStore;
    onCreate: () => Promise<void>;
    /** Asks for the file; resolves once it was chosen or given up. */
    onRestore: () => Promise<boolean>;
  }

  let { store, onCreate, onRestore }: Props = $props();
  const l = t.settings;

  let confirming = $state(false);

  const off = $derived(store.autoBackup === "off");
  const last = $derived(
    store.autoBackupLast
      ? l.autoBackupLast(
          new Date(store.autoBackupLast).toLocaleString("es-ES", {
            dateStyle: "long",
            timeStyle: "short",
          }),
        )
      : l.autoBackupNever,
  );
</script>

<p class="state" class:off class:done={!off && store.autoBackupLast !== null}>
  <svg viewBox="0 0 16 16" width="18" height="18" aria-hidden="true">
    <path
      d={off
        ? "M8 2.2l6 10.8H2zM8 6.5v3M8 11.4v.1"
        : store.autoBackupLast
          ? "M8 1.8l5 1.9v3.9c0 3-2.1 5.3-5 6.6-2.9-1.3-5-3.6-5-6.6V3.7zM5.8 8l1.6 1.6 2.9-3.1"
          : "M8 2.2a5.8 5.8 0 110 11.6A5.8 5.8 0 018 2.2zM8 4.8V8l2.2 1.4"}
      fill="none"
      stroke="currentColor"
      stroke-width="1.4"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
  </svg>
  <span>{off ? l.autoBackupOff : last}</span>
</p>

<section aria-labelledby="settings-auto">
  <h4 id="settings-auto">{l.autoBackup}</h4>
  <div class="card">
    <SettingRow title={l.autoBackupMode} hint={l.autoBackupHint} labels>
      {#snippet control({ id, describedby })}
        <select
          {id}
          aria-describedby={describedby}
          value={store.autoBackup}
          onchange={(event) =>
            void store.setAutoBackup(
              event.currentTarget.value as AutoBackupMode,
            )}
        >
          {#each AUTO_BACKUP_MODES as mode (mode)}
            <option value={mode}>{l.autoBackupModes[mode]}</option>
          {/each}
        </select>
      {/snippet}
    </SettingRow>
    {#if !off}
      <SettingRow title={l.autoBackupKeep} hint={l.autoBackupKeepHint} labels>
        {#snippet control({ id, describedby })}
          <select
            {id}
            aria-describedby={describedby}
            value={String(store.autoBackupKeep)}
            onchange={(event) =>
              void store.setAutoBackupKeep(Number(event.currentTarget.value))}
          >
            {#each AUTO_BACKUP_KEEP_CHOICES as count (count)}
              <option value={String(count)}>{count}</option>
            {/each}
          </select>
        {/snippet}
      </SettingRow>
    {/if}
  </div>
</section>

<section aria-labelledby="settings-manual">
  <h4 id="settings-manual">{l.manualBackup}</h4>
  <div class="card">
    <SettingRow title={l.backupCreateTitle} hint={l.backupHint}>
      {#snippet control({ describedby })}
        <button
          type="button"
          class="btn"
          aria-describedby={describedby}
          disabled={store.busy}
          onclick={() => void onCreate()}
        >
          {l.backupCreate}
        </button>
      {/snippet}
    </SettingRow>
    <SettingRow title={l.backupRestoreTitle} hint={l.backupRestoreHint}>
      {#snippet control({ describedby })}
        <button
          type="button"
          class="btn"
          aria-describedby={describedby}
          aria-expanded={confirming}
          disabled={store.busy}
          onclick={() => (confirming = !confirming)}
        >
          {l.backupRestore}
        </button>
      {/snippet}
    </SettingRow>
    {#if confirming}
      <div class="confirm" role="group" aria-label={l.backupRestoreTitle}>
        <p>{l.restoreWarning}</p>
        <div class="actions">
          <button
            type="button"
            class="btn"
            onclick={() => (confirming = false)}
          >
            {l.restoreCancel}
          </button>
          <button
            type="button"
            class="btn danger"
            disabled={store.busy}
            onclick={async () => {
              if (await onRestore()) confirming = false;
            }}
          >
            {l.restoreChoose}
          </button>
        </div>
      </div>
    {/if}
  </div>
</section>

<style>
  .state {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 0;
    padding: 12px 14px;
    border-radius: var(--radius-card);
    background: var(--bg-card);
    font-size: var(--text-callout);
    font-weight: 500;
  }

  .state svg {
    flex: none;
    color: var(--text-secondary);
  }

  .state.done {
    background: color-mix(in srgb, var(--success) 12%, transparent);
  }

  .state.done svg {
    color: var(--success);
  }

  .state.off {
    background: color-mix(in srgb, var(--danger) 12%, transparent);
  }

  .state.off svg {
    color: var(--danger);
  }

  .confirm {
    padding: 12px 14px 14px;
    background: color-mix(in srgb, var(--danger) 9%, transparent);
    font-size: var(--text-callout);
    line-height: 1.45;
    animation: rise-in var(--motion-base) var(--ease-out);
  }

  .confirm p {
    margin: 0;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
    margin-top: var(--space-3);
  }
</style>

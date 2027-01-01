<script lang="ts">
  import { t } from "../../i18n";
  import type { SettingsStore } from "../../stores/settings.svelte";
  import SettingRow from "./SettingRow.svelte";

  let { store }: { store: SettingsStore } = $props();
  const l = t.settings;
</script>

<section aria-labelledby="settings-window">
  <h4 id="settings-window">{l.startAndClose}</h4>
  <div class="card">
    <SettingRow title={l.autostart} hint={l.autostartHint} labels>
      {#snippet control({ id, describedby })}
        <input
          {id}
          aria-describedby={describedby}
          type="checkbox"
          role="switch"
          checked={store.autostart}
          onchange={(event) =>
            void store.setAutostart(event.currentTarget.checked)}
        />
      {/snippet}
    </SettingRow>
    <SettingRow title={l.closeToTray} hint={l.closeToTrayHint} labels>
      {#snippet control({ id, describedby })}
        <input
          {id}
          aria-describedby={describedby}
          type="checkbox"
          role="switch"
          checked={store.closeToTray}
          onchange={(event) =>
            void store.setCloseToTray(event.currentTarget.checked)}
        />
      {/snippet}
    </SettingRow>
  </div>
</section>

<section aria-labelledby="settings-reminders">
  <h4 id="settings-reminders">{l.reminders}</h4>
  <div class="card">
    <SettingRow title={l.notifyTime} hint={l.notifyTimeHint} labels>
      {#snippet control({ id, describedby })}
        <input
          {id}
          aria-describedby={describedby}
          type="time"
          required
          value={store.notifyTime}
          onchange={(event) => {
            if (event.currentTarget.value)
              void store.setNotifyTime(event.currentTarget.value);
          }}
        />
      {/snippet}
    </SettingRow>
  </div>
</section>

<style>
  input[role="switch"] {
    position: relative;
    display: block;
    appearance: none;
    width: 40px;
    height: 24px;
    margin: 0;
    border-radius: var(--radius-chip);
    background: var(--bg-control-hover);
    box-shadow: inset 0 0 0 1px
      color-mix(in srgb, var(--text-secondary) 70%, transparent);
    cursor: pointer;
    transition: background-color var(--motion-base) var(--ease-out);
  }

  input[role="switch"]::before {
    content: "";
    position: absolute;
    top: 4px;
    left: 4px;
    width: 16px;
    height: 16px;
    border-radius: var(--radius-chip);
    background: var(--text-secondary);
    transition: transform var(--motion-spring) var(--ease-spring);
  }

  /* On is filled ink, as everything chosen in the app: it also reads without colour. */
  input[role="switch"]:checked {
    background: var(--ink);
    box-shadow: none;
  }

  input[role="switch"]:checked::before {
    background: var(--on-ink);
    transform: translateX(16px);
  }

  input[role="switch"]:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
</style>

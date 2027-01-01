<script lang="ts">
  import { t } from "../../i18n";
  import SegmentedControl from "../../shell/SegmentedControl.svelte";
  import type { SettingsStore } from "../../stores/settings.svelte";
  import type { EffectMode, ThemeMode } from "../../types";
  import SettingRow from "./SettingRow.svelte";

  let { store }: { store: SettingsStore } = $props();
  const l = t.settings;

  const THEMES: { value: ThemeMode; label: string; hint: string }[] = [
    { value: "system", label: l.themeSystem, hint: l.themeSystemHint },
    { value: "light", label: l.themeLight, hint: l.themeLightHint },
    { value: "dark", label: l.themeDark, hint: l.themeDarkHint },
  ];
  const EFFECT_NAMES: Record<EffectMode, string> = {
    mica: l.effectMica,
    acrylic: l.effectAcrylic,
    none: l.effectNone,
  };
  const EFFECTS = (["mica", "acrylic", "none"] as const).map((value) => ({
    value,
    label: EFFECT_NAMES[value],
  }));

  const fallbackNote = $derived(
    store.opaque
      ? l.effectOpaqueInLight
      : store.appliedEffect === store.effect
        ? null
        : l.effectFallback(EFFECT_NAMES[store.appliedEffect]),
  );
</script>

<section aria-labelledby="settings-theme">
  <h4 id="settings-theme">{l.theme}</h4>
  <div class="themes" role="radiogroup" aria-labelledby="settings-theme">
    {#each THEMES as theme (theme.value)}
      <label class="theme" class:chosen={store.theme === theme.value}>
        <input
          type="radio"
          name="settings-theme"
          value={theme.value}
          aria-label={theme.label}
          aria-describedby="settings-theme-{theme.value}"
          checked={store.theme === theme.value}
          onchange={() => void store.setTheme(theme.value)}
        />
        <!-- A drawing of the window in each theme. -->
        <span class="preview {theme.value}" aria-hidden="true">
          <span class="side"></span>
          <span class="sheet"><i></i><i></i><i></i></span>
        </span>
        <span class="name">{theme.label}</span>
        <span class="hint" id="settings-theme-{theme.value}">{theme.hint}</span>
      </label>
    {/each}
  </div>
</section>

<section aria-labelledby="settings-effect">
  <h4 id="settings-effect">{l.window}</h4>
  <div class="card">
    <SettingRow title={l.windowEffect} hint={l.windowEffectHint}>
      {#snippet control()}
        <SegmentedControl
          label={l.windowEffect}
          options={EFFECTS}
          value={store.effect}
          onChange={(effect) => void store.setEffect(effect)}
        />
      {/snippet}
    </SettingRow>
  </div>
  {#if fallbackNote}<p class="note" role="status">{fallbackNote}</p>{/if}
</section>

<style>
  .themes {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--space-3);
  }

  .theme {
    position: relative;
    display: grid;
    align-content: start;
    gap: 2px;
    padding: 10px;
    border-radius: var(--radius-card);
    background: var(--bg-card);
    cursor: pointer;
    transition: background-color var(--motion-instant) linear;
  }

  .theme:hover {
    background: var(--bg-card-hover);
  }

  .theme.chosen {
    box-shadow: inset 0 0 0 2px var(--ink);
  }

  .theme:has(:focus-visible) {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }

  .theme input {
    position: absolute;
    inset: 0;
    margin: 0;
    opacity: 0;
    cursor: pointer;
  }

  .name {
    margin-top: 6px;
    font-size: var(--text-callout);
    font-weight: 600;
  }

  .hint {
    color: var(--text-secondary);
    font-size: var(--text-caption);
    line-height: 1.35;
  }

  /* The colours are those of each theme, whichever one is on. */
  .preview {
    --side: #26262a;
    --sheet: #fcfbf9;
    --line: #c9c8c4;
    display: grid;
    grid-template-columns: 28% 1fr;
    gap: 4px;
    height: 72px;
    box-sizing: border-box;
    padding: 5px;
    border-radius: var(--radius-control);
    background: var(--side);
    box-shadow: 0 0 0 1px var(--border-subtle);
  }

  .preview.dark {
    --side: #0e0e10;
    --sheet: #1e1e22;
    --line: #55555c;
  }

  .preview .side {
    border-radius: 3px;
    background: rgba(255, 255, 255, 0.08);
  }

  .preview .sheet {
    display: grid;
    align-content: center;
    gap: 6px;
    padding: 0 8px;
    border-radius: 4px;
    background: var(--sheet);
  }

  .preview.system .sheet {
    background: linear-gradient(105deg, #fcfbf9 50%, #1e1e22 50%);
  }

  .preview i {
    height: 4px;
    border-radius: 2px;
    background: var(--line);
  }

  .preview i:last-child {
    width: 60%;
  }

  .preview.system i {
    background: #8e8e93;
  }
</style>

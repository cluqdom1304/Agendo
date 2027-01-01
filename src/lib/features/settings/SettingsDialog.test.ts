// @vitest-environment jsdom
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";

import {
  SettingsStore,
  type EffectRequester,
  type SettingsApi,
} from "../../stores/settings.svelte";
import SettingsDialog from "./SettingsDialog.svelte";

const info = {
  version: "2.0.2",
  tauriVersion: "2.9.0",
  webviewVersion: null,
  sqliteVersion: "3.50.0",
  schemaVersion: 11,
  os: "windows",
  arch: "x86_64",
  build: "release" as const,
  dataDir: "C:/Datos/agendo",
  databaseBytes: 2048,
  tasks: 12,
  notes: 3,
  tags: 4,
  attachments: 0,
};

function mount(
  options: {
    open?: string | null;
    save?: string | null;
    folder?: string | null;
    enex?: string[];
    loadInfo?: () => Promise<typeof info>;
  } = {},
) {
  const api = {
    settingsGet: vi.fn(async () => null),
    settingsSet: vi.fn(async () => undefined),
    autostartGet: vi.fn(async () => false),
    autostartSet: vi.fn(async () => undefined),
    backupCreate: vi.fn(async () => undefined),
    backupRestore: vi.fn(async () => undefined),
    exportNotes: vi.fn(async () => ({ notes: 0, files: 0 })),
    exportJson: vi.fn(async () => ({ notes: 0, files: 0 })),
    importMarkdown: vi.fn(async () => ({
      notes: 0,
      folders: 0,
      tags: 0,
      skipped: 0,
      duplicates: 0,
    })),
    importEnex: vi.fn(async () => ({
      notes: 0,
      folders: 0,
      tags: 0,
      skipped: 0,
      duplicates: 0,
    })),
  } satisfies SettingsApi;
  const effects: EffectRequester = {
    applied: "mica",
    request: vi.fn(async () => undefined),
  };
  const store = new SettingsStore({ api, effects, apply: () => undefined });
  const onClose = vi.fn();
  const onRestored = vi.fn();
  const pickSavePath = vi.fn(async () => options.save ?? null);
  const pickOpenPath = vi.fn(async () => options.open ?? null);
  const pickFolder = vi.fn(async () => options.folder ?? null);
  const pickJsonPath = vi.fn(async () => options.save ?? null);
  const pickEnexPaths = vi.fn(async () => options.enex ?? []);
  render(SettingsDialog, {
    store,
    onClose,
    onRestored,
    pickSavePath,
    pickOpenPath,
    pickFolder,
    pickJsonPath,
    pickEnexPaths,
    now: () => new Date(2026, 2, 9, 12, 0),
    ...(options.loadInfo ? { loadInfo: options.loadInfo } : {}),
  });
  return {
    api,
    store,
    onClose,
    onRestored,
    pickSavePath,
    pickOpenPath,
    pickFolder,
    pickJsonPath,
    pickEnexPaths,
  };
}

const go = (section: string) =>
  fireEvent.click(screen.getByRole("tab", { name: section }));

describe("SettingsDialog", () => {
  it("is a labelled modal dialog with focus inside", () => {
    mount();
    const dialog = screen.getByRole("dialog", { name: "Ajustes" });
    expect(dialog.getAttribute("aria-modal")).toBe("true");
    expect(dialog.contains(document.activeElement)).toBe(true);
  });

  it("closes with Escape and with the close button", async () => {
    const { onClose } = mount();
    await fireEvent.keyDown(screen.getByRole("dialog"), { key: "Escape" });
    await fireEvent.click(
      screen.getByRole("button", { name: "Cerrar ajustes" }),
    );
    expect(onClose).toHaveBeenCalledTimes(2);
  });

  it("changes section with the arrows, moving the focus with it", async () => {
    mount();
    const general = screen.getByRole("tab", { name: "General" });
    expect(document.activeElement).toBe(general);
    await fireEvent.keyDown(general, { key: "ArrowDown" });
    const appearance = screen.getByRole("tab", { name: "Apariencia" });
    await waitFor(() => expect(document.activeElement).toBe(appearance));
    expect(screen.getByRole("tabpanel", { name: "Apariencia" })).toBeTruthy();
    await fireEvent.keyDown(appearance, { key: "End" });
    expect(screen.getByRole("tabpanel", { name: "Acerca de" })).toBeTruthy();
  });

  it("lists the keyboard shortcuts with their keys", async () => {
    mount();
    await go("Atajos de teclado");
    const row = screen.getByText("Nueva tarea para hoy").parentElement;
    expect(
      [...(row?.querySelectorAll("kbd") ?? [])].map((key) => key.textContent),
    ).toEqual(["Ctrl", "Mayús", "N"]);
  });

  it("warns when the automatic copies are off", async () => {
    const { store } = mount();
    store.autoBackup = "off";
    await go("Copias de seguridad");
    expect(
      screen.getByText(/Las copias automáticas están desactivadas/),
    ).toBeTruthy();
  });

  it("clears the last message when changing section", async () => {
    const { store } = mount();
    store.notice = { kind: "error", text: "Algo falló." };
    expect(await screen.findByRole("alert")).toBeTruthy();
    await go("Apariencia");
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("keeps Tab inside the dialog", async () => {
    mount();
    const dialog = screen.getByRole("dialog");
    const items = dialog.querySelectorAll<HTMLElement>(
      "button:not([disabled]), input:not([disabled])",
    );
    const reachable = [...items].filter((item) => item.tabIndex >= 0);
    const last = reachable[reachable.length - 1];
    last.focus();
    await fireEvent.keyDown(dialog, { key: "Tab" });
    expect(document.activeElement).toBe(items[0]);
    await fireEvent.keyDown(dialog, { key: "Tab", shiftKey: true });
    expect(document.activeElement).toBe(last);
  });

  it("changes the theme and the window effect", async () => {
    const { api } = mount();
    await go("Apariencia");
    await fireEvent.click(screen.getByRole("radio", { name: "Oscuro" }));
    await fireEvent.click(screen.getByRole("radio", { name: "Acrílico" }));
    await waitFor(() => {
      expect(api.settingsSet).toHaveBeenCalledWith("theme", "dark");
      expect(api.settingsSet).toHaveBeenCalledWith("window_effect", "acrylic");
    });
  });

  it("shows start with Windows as off by default and turns it on", async () => {
    const { api } = mount();
    const toggle = screen.getByRole("switch", {
      name: /Abrir al iniciar Windows/,
    });
    expect((toggle as HTMLInputElement).checked).toBe(false);
    await fireEvent.click(toggle);
    await waitFor(() => expect(api.autostartSet).toHaveBeenCalledWith(true));
  });

  it("stays open after closing the window unless it is turned off (D-105)", async () => {
    const { api } = mount();
    const toggle = screen.getByRole("switch", {
      name: /Seguir en segundo plano/,
    });
    expect((toggle as HTMLInputElement).checked).toBe(true);
    await fireEvent.click(toggle);
    await waitFor(() =>
      expect(api.settingsSet).toHaveBeenCalledWith("close_to_tray", "off"),
    );
  });

  it("schedules automatic copies and shows when the last one was made (F17-09)", async () => {
    const { api } = mount();
    await go("Copias de seguridad");
    const mode = screen.getByRole("combobox", { name: "Frecuencia" });
    expect((mode as HTMLSelectElement).value).toBe("weekly");
    await fireEvent.change(mode, { target: { value: "off" } });
    await waitFor(() =>
      expect(screen.queryByText(/Copias que se guardan/)).toBeNull(),
    );

    await fireEvent.change(mode, { target: { value: "daily" } });
    await waitFor(() =>
      expect(api.settingsSet).toHaveBeenCalledWith("auto_backup", "daily"),
    );
    expect(screen.getByText(/Copias que se guardan/)).toBeTruthy();
    expect(
      screen.getByText("Todavía no hay ninguna copia automática."),
    ).toBeTruthy();

    await fireEvent.change(
      screen.getByRole("combobox", { name: /Copias que se guardan/ }),
      { target: { value: "14" } },
    );
    await waitFor(() =>
      expect(api.settingsSet).toHaveBeenCalledWith("auto_backup_keep", "14"),
    );
  });

  it("does nothing when the save dialog is cancelled", async () => {
    const { api, pickSavePath } = mount({ save: null });
    await go("Copias de seguridad");
    await fireEvent.click(
      screen.getByRole("button", { name: "Guardar copia…" }),
    );
    await waitFor(() => expect(pickSavePath).toHaveBeenCalled());
    expect(api.backupCreate).not.toHaveBeenCalled();
  });

  it("passes the chosen path to backup_create, offering a dated name", async () => {
    const { api, pickSavePath } = mount({ save: "C:/copias/a.sqlite" });
    await go("Copias de seguridad");
    await fireEvent.click(
      screen.getByRole("button", { name: "Guardar copia…" }),
    );
    await waitFor(() =>
      expect(api.backupCreate).toHaveBeenCalledWith("C:/copias/a.sqlite"),
    );
    expect(pickSavePath).toHaveBeenCalledWith("Agendo-2026-03-09.agendo");
    expect((await screen.findByRole("status")).textContent).toContain(
      "Copia de seguridad guardada",
    );
  });

  it("exports all the notes to the chosen folder in either format", async () => {
    const { api } = mount({ folder: "C:/salida" });
    await go("Importar y exportar");
    await fireEvent.click(
      screen.getByRole("button", { name: "Exportar notas a Markdown…" }),
    );
    await waitFor(() =>
      expect(api.exportNotes).toHaveBeenCalledWith(
        "markdown",
        "all",
        null,
        "C:/salida",
      ),
    );
    await fireEvent.click(
      screen.getByRole("button", { name: "Exportar notas a HTML…" }),
    );
    await waitFor(() =>
      expect(api.exportNotes).toHaveBeenLastCalledWith(
        "html",
        "all",
        null,
        "C:/salida",
      ),
    );
  });

  it("does nothing for the JSON export when the dialog is cancelled", async () => {
    const cancelled = mount({ save: null });
    await go("Importar y exportar");
    await fireEvent.click(
      screen.getByRole("button", { name: "Exportar todo a JSON…" }),
    );
    await waitFor(() =>
      expect(cancelled.pickJsonPath).toHaveBeenCalledWith(
        "Agendo-2026-03-09.json",
      ),
    );
    expect(cancelled.api.exportJson).not.toHaveBeenCalled();
  });

  it("imports a folder and Evernote files and reloads the views", async () => {
    const { api, onRestored, pickFolder, pickEnexPaths } = mount({
      folder: "C:/notas",
      enex: ["C:/a.enex", "C:/b.enex"],
    });
    await go("Importar y exportar");
    await fireEvent.click(
      screen.getByRole("button", {
        name: "Importar carpeta de Markdown o texto…",
      }),
    );
    await waitFor(() =>
      expect(api.importMarkdown).toHaveBeenCalledWith("C:/notas"),
    );
    await waitFor(() => expect(onRestored).toHaveBeenCalledTimes(1));
    expect(pickFolder).toHaveBeenCalled();

    await fireEvent.click(
      screen.getByRole("button", { name: "Importar desde Evernote…" }),
    );
    await waitFor(() =>
      expect(api.importEnex).toHaveBeenCalledWith(["C:/a.enex", "C:/b.enex"]),
    );
    await waitFor(() => expect(onRestored).toHaveBeenCalledTimes(2));
    expect(pickEnexPaths).toHaveBeenCalled();
  });

  it("does not reload the views when an import fails", async () => {
    const { api, onRestored } = mount({ enex: ["C:/mal.enex"] });
    await go("Importar y exportar");
    api.importEnex.mockRejectedValue("VALIDATION: no es un .enex");
    await fireEvent.click(
      screen.getByRole("button", { name: "Importar desde Evernote…" }),
    );
    expect((await screen.findByRole("alert")).textContent).toContain(
      "no es un .enex",
    );
    expect(onRestored).not.toHaveBeenCalled();
  });

  it("asks for confirmation before choosing the file to restore", async () => {
    const { api, pickOpenPath, onRestored } = mount({
      open: "C:/copias/a.sqlite",
    });
    await go("Copias de seguridad");
    await fireEvent.click(screen.getByRole("button", { name: "Recuperar…" }));
    expect(pickOpenPath).not.toHaveBeenCalled();
    expect(
      screen.getByRole("group", { name: "Recuperar una copia" }).textContent,
    ).toContain("se sustituirá por lo que haya en la copia");

    await fireEvent.click(
      screen.getByRole("button", { name: "Elegir archivo…" }),
    );
    await waitFor(() =>
      expect(api.backupRestore).toHaveBeenCalledWith("C:/copias/a.sqlite"),
    );
    await waitFor(() => expect(onRestored).toHaveBeenCalled());
  });

  it("shows why a restore was rejected and does not reload the views", async () => {
    const { api, onRestored } = mount({ open: "C:/mala.sqlite" });
    await go("Copias de seguridad");
    api.backupRestore.mockRejectedValue(
      "VALIDATION: el archivo no es una copia válida: está dañado",
    );
    await fireEvent.click(screen.getByRole("button", { name: "Recuperar…" }));
    await fireEvent.click(
      screen.getByRole("button", { name: "Elegir archivo…" }),
    );
    expect((await screen.findByRole("alert")).textContent).toContain(
      "está dañado",
    );
    expect(onRestored).not.toHaveBeenCalled();
  });
});

describe("application info", () => {
  it("shows the version at once and the technical details on demand", async () => {
    const loadInfo = vi.fn(async () => info);
    mount({ loadInfo });
    expect(loadInfo).not.toHaveBeenCalled();
    await go("Acerca de");
    expect(await screen.findByText("2.0.2")).toBeTruthy();
    expect(screen.getByText("2 KB")).toBeTruthy();
    expect(screen.getByText("C:/Datos/agendo")).toBeTruthy();
    expect(screen.queryByText("No disponible")).toBeNull();
    await fireEvent.click(
      screen.getByRole("button", { name: "Ver detalles técnicos" }),
    );
    expect(screen.getByText("No disponible")).toBeTruthy();
    expect(loadInfo).toHaveBeenCalledTimes(1);
  });

  it("says so when the information cannot be read", async () => {
    mount({
      loadInfo: async () => {
        throw new Error("IO: sin acceso");
      },
    });
    await go("Acerca de");
    expect((await screen.findByRole("alert")).textContent).toContain(
      "No se pudo leer",
    );
  });
});

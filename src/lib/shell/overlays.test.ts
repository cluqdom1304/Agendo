// @vitest-environment jsdom
import { fireEvent, render, screen } from "@testing-library/svelte";
import { createRawSnippet } from "svelte";
import { describe, expect, it, vi } from "vitest";

import Modal from "./Modal.svelte";
import Toast from "./Toast.svelte";

describe("Modal", () => {
  function open() {
    const onClose = vi.fn();
    const children = createRawSnippet(() => ({
      render: () => `<input aria-label="campo" />`,
    }));
    render(Modal, { label: "Prueba", closeLabel: "Cerrar", onClose, children });
    const backdrop = screen.getByRole("dialog").parentElement!;
    return { onClose, backdrop };
  }

  it("closes with a click that starts and ends on the backdrop", async () => {
    const { onClose, backdrop } = open();
    await fireEvent.mouseDown(backdrop);
    await fireEvent.click(backdrop);
    expect(onClose).toHaveBeenCalledOnce();
  });

  it("stays open when a text selection ends outside the dialog", async () => {
    const { onClose, backdrop } = open();
    await fireEvent.mouseDown(screen.getByLabelText("campo"));
    // The browser sends the click to the common ancestor of the press and the release.
    await fireEvent.click(backdrop);
    expect(onClose).not.toHaveBeenCalled();
  });
});

describe("Toast", () => {
  it("stacks the notices of different views and cleans up after them", () => {
    const props = { closeLabel: "Cerrar", onClose: () => undefined };
    const first = render(Toast, { ...props, message: "uno" });
    const second = render(Toast, { ...props, message: "dos", kind: "error" });
    const stacks = document.querySelectorAll(".toast-stack");
    expect(stacks).toHaveLength(1);
    expect(stacks[0].children).toHaveLength(2);
    expect(screen.getByRole("alert").textContent).toContain("dos");
    first.unmount();
    expect(screen.queryByText("uno")).toBeNull();
    second.unmount();
    expect(document.querySelector(".toast-stack")).toBeNull();
  });
});

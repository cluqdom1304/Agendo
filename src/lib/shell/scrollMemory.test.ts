// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from "vitest";

import { ScrollMemory } from "./scrollMemory";

/** A scroller that clamps like a real one; `grow` changes its content. */
function scroller(max: number) {
  const node = document.createElement("div");
  node.append(document.createElement("div"));
  let limit = max;
  let top = 0;
  Object.defineProperty(node, "scrollTop", {
    get: () => top,
    set: (value: number) => (top = Math.max(0, Math.min(value, limit))),
  });
  return { node, grow: (value: number) => (limit = value) };
}

function scrollTo(node: HTMLElement, top: number) {
  node.scrollTop = top;
  node.dispatchEvent(new Event("scroll"));
}

describe("ScrollMemory", () => {
  let resized: () => void = () => undefined;

  function stubObserver() {
    vi.stubGlobal(
      "ResizeObserver",
      class {
        constructor(callback: () => void) {
          resized = callback;
        }
        observe() {}
        disconnect() {
          resized = () => undefined;
        }
      },
    );
  }

  afterEach(() => vi.unstubAllGlobals());

  it("returns each section to where it was left", () => {
    const memory = new ScrollMemory();
    const first = scroller(500);
    const leave = memory.attach("today")(first.node);
    scrollTo(first.node, 320);
    leave();

    const again = scroller(500);
    memory.attach("today")(again.node);
    expect(again.node.scrollTop).toBe(320);
    const other = scroller(500);
    memory.attach("tasks")(other.node);
    expect(other.node.scrollTop).toBe(0);
  });

  it("waits for the content to grow back", () => {
    stubObserver();
    const memory = new ScrollMemory();
    const first = scroller(500);
    const leave = memory.attach("today")(first.node);
    scrollTo(first.node, 320);
    leave();

    const again = scroller(0);
    memory.attach("today")(again.node);
    again.node.dispatchEvent(new Event("scroll"));
    expect(memory.positionOf("today")).toBe(320);
    again.grow(500);
    resized();
    expect(again.node.scrollTop).toBe(320);
  });

  it("gives way to the user and to a revealed row", () => {
    stubObserver();
    const memory = new ScrollMemory();
    const first = scroller(500);
    const leave = memory.attach("today")(first.node);
    scrollTo(first.node, 320);
    leave();

    const wheel = scroller(0);
    memory.attach("today")(wheel.node);
    wheel.node.dispatchEvent(new Event("wheel"));
    wheel.grow(500);
    resized();
    expect(wheel.node.scrollTop).toBe(0);

    const revealed = scroller(100);
    memory.attach("today")(revealed.node);
    revealed.grow(500);
    revealed.node.scrollTop = 40;
    resized();
    expect(revealed.node.scrollTop).toBe(40);
  });
});

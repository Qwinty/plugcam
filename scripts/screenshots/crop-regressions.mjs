// Component-level CDP regression check for CropOverlay:
//   1. Dragging an edge handle inward past the 64 px hide threshold keeps pointer capture,
//      finishes cleanly on pointerup outside the frame, and leaves hover inert.
//   2. ArrowRight / ArrowLeft on the focused Match frame / Free radio group switches mode
//      and moves focus without moving the crop draft.
//   3. Pressing Enter on "Whole picture" disables the button while keeping focus inside the
//      crop pane (not <body>) so Tab and keyboard shortcuts continue working.
//   4. Opening crop from the scrolled sidebar button and leaving restores sidebar scroll
//      position and keeps the focused button visible inside the sidebar.
//   5. With CHECK_MIRROR_BARS=1: mirrored R2 crop shows 194 x 108 + warn, and switching
//      Free -> Match frame snaps to 192 x 108 and clears the bars warning.
//
// Zero npm dependencies: reuses the repo's CDP transport in ./cdp.mjs against CDP_PORT (default 9222).
import assert from "node:assert/strict";
import { connectCdp } from "./cdp.mjs";

const cdp = await connectCdp();
const mouse = (type, x, y, extra = {}) =>
  cdp.send("Input.dispatchMouseEvent", { type, x, y, button: extra.button ?? "left", buttons: extra.buttons ?? 0, ...extra });
const VK = { Enter: 13, " ": 32, Tab: 9, Escape: 27, ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40 };
const key = async (k, code) => {
  const vk = VK[k];
  const extra = vk ? { windowsVirtualKeyCode: vk, nativeVirtualKeyCode: vk } : {};
  const text = k === "Enter" ? "\r" : k === " " ? " " : undefined;
  await cdp.send("Input.dispatchKeyEvent", { type: "keyDown", key: k, code, ...extra, ...(text ? { text } : {}) });
  await cdp.send("Input.dispatchKeyEvent", { type: "keyUp", key: k, code, ...extra });
};
const frameRect = () =>
  cdp.evalJs(`(() => {
    const f = document.querySelector(".crop-overlay .frame");
    if (!f) return null;
    const r = f.getBoundingClientRect();
    return { left: r.left, top: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height };
  })()`);

try {
  const open = await cdp.evalJs(`!!document.querySelector(".crop-overlay")`);
  assert.equal(open, true, "crop overlay must be open before running crop-regressions.mjs");

  if (process.env.CHECK_MIRROR_BARS === "1") {
    const before = await cdp.evalJs(`({
      text: document.querySelector('[data-testid="crop-pane"] [data-testid="crop-readout"]')?.textContent?.trim(),
      warn: !!document.querySelector('[data-testid="crop-pane"] .warn'),
    })`);
    assert.ok(before.text?.includes("194") && before.text?.includes("108"), `expected 194 x 108 readout, got ${before.text}`);
    assert.equal(before.warn, true, `expected warn class on mirrored 194x108 bars, got ${JSON.stringify(before)}`);

    // Switch Free -> Match frame: must snap to even source pixels so the warning clears.
    await cdp.evalJs(`document.querySelector('[data-testid="crop-pane"] [role="radiogroup"] [role="radio"]:first-child')?.click()`);
    const after = await cdp.evalJs(`({
      text: document.querySelector('[data-testid="crop-pane"] [data-testid="crop-readout"]')?.textContent?.trim(),
      warn: !!document.querySelector('[data-testid="crop-pane"] .warn'),
      frameWarn: document.querySelector(".crop-overlay .frame")?.classList.contains("warn"),
    })`);
    assert.equal(after.warn, false, `Match frame must clear .warn on crop pane, got ${JSON.stringify(after)}`);
    assert.equal(after.frameWarn, false, `Match frame must clear .warn on frame, got ${JSON.stringify(after)}`);
    assert.ok(after.text?.includes("192") && after.text?.includes("108"), `expected 192 x 108 after Match frame, got ${after.text}`);
    console.log("crop-regressions (mirror 194x108 -> Match frame 192x108): PASS");
  } else {
    // --- 1. Edge drag under 64 px keeps capture and releases cleanly ---
    const east = await cdp.evalJs(`(() => {
      const h = document.querySelector(".crop-overlay .edge.e");
      if (!h) return null;
      const r = h.getBoundingClientRect();
      return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
    })()`);
    assert.ok(east, "east edge handle must be visible at start");
    const startFrame = await frameRect();
    const targetX = startFrame.left + 20;

    await mouse("mousePressed", east.x, east.y, { button: "left", buttons: 1, clickCount: 1 });
    await mouse("mouseMoved", targetX, east.y, { button: "left", buttons: 1 });

    const midDrag = await cdp.evalJs(`({
      eastConnected: !!document.querySelector(".crop-overlay .edge.e"),
      frameHeight: document.querySelector(".crop-overlay .frame").getBoundingClientRect().height,
    })`);
    assert.equal(midDrag.eastConnected, true, "dragged edge handle must stay mounted below 64 px");
    assert.ok(midDrag.frameHeight < 64, `expected shrunk height < 64 px, got ${midDrag.frameHeight}`);

    await mouse("mouseReleased", startFrame.right + 40, east.y, { button: "left", buttons: 0, clickCount: 1 });
    const afterUp = await frameRect();
    await mouse("mouseMoved", afterUp.left + afterUp.width / 2, afterUp.top + afterUp.height / 2, { button: "none", buttons: 0 });
    await mouse("mouseMoved", afterUp.left + afterUp.width / 2 + 30, afterUp.top + afterUp.height / 2, { button: "none", buttons: 0 });
    const afterHover = await frameRect();

    assert.ok(
      Math.abs(afterHover.width - afterUp.width) < 0.5 && Math.abs(afterHover.left - afterUp.left) < 0.5,
      `hovering after pointerup must not change crop (up=${afterUp.width}, hover=${afterHover.width})`,
    );
    const idleEast = await cdp.evalJs(`!!document.querySelector(".crop-overlay .edge.e")`);
    assert.equal(idleEast, false, "idle edge handle must hide once released below 64 px");

    // --- 2. Arrow keys on focused mode radio group switch mode without moving crop ---
    const beforeRadio = await frameRect();
    const focusedMode = await cdp.evalJs(`(() => {
      const r = document.querySelector('[data-testid="crop-pane"] [role="radiogroup"] [role="radio"][aria-checked="true"]');
      r.focus();
      return r.textContent.trim();
    })()`);
    await key("ArrowRight", "ArrowRight");
    const afterRadio = await cdp.evalJs(`({
      checked: document.querySelector('[data-testid="crop-pane"] [role="radiogroup"] [role="radio"][aria-checked="true"]').textContent.trim(),
      activeRole: document.activeElement?.getAttribute("role"),
      activeText: document.activeElement?.textContent?.trim(),
    })`);
    const afterRadioRect = await frameRect();
    assert.notEqual(afterRadio.checked, focusedMode, "ArrowRight on focused mode radio must switch mode");
    assert.equal(afterRadio.activeRole, "radio", "focus must stay on the radio group");
    assert.equal(afterRadio.activeText, afterRadio.checked, "focus must move to the newly checked radio");
    assert.ok(
      Math.abs(afterRadioRect.left - beforeRadio.left) < 0.5 && Math.abs(afterRadioRect.top - beforeRadio.top) < 0.5,
      `ArrowRight on mode radio must not move crop (before=${beforeRadio.left}, after=${afterRadioRect.left})`,
    );

    await key("ArrowLeft", "ArrowLeft");
    const backRadio = await cdp.evalJs(
      `document.querySelector('[data-testid="crop-pane"] [role="radiogroup"] [role="radio"][aria-checked="true"]').textContent.trim()`,
    );
    assert.equal(backRadio, focusedMode, "ArrowLeft must restore the previous radio mode");

    // --- 3. "Whole picture" disables itself without dropping focus to <body> ---
    await cdp.evalJs(`document.querySelector('[data-testid="crop-pane"] .reset-btn')?.focus()`);
    await key("Enter", "Enter");
    const afterReset = await cdp.evalJs(`(() => {
      const pane = document.querySelector('[data-testid="crop-pane"]');
      const btn = pane?.querySelector('.reset-btn');
      return {
        paneOpen: !!pane,
        btnDisabled: !!btn?.disabled,
        activeTag: document.activeElement?.tagName,
        insidePane: !!pane && pane.contains(document.activeElement),
      };
    })()`);
    assert.equal(afterReset.paneOpen, true, "Enter on Whole picture must keep crop pane open");
    assert.equal(afterReset.btnDisabled, true, "Whole picture must disable itself once reset");
    assert.equal(afterReset.insidePane, true, `focus must stay inside crop-pane after reset, got ${afterReset.activeTag}`);

    await key("Tab", "Tab");
    const tabInsidePane = await cdp.evalJs(`(() => {
      const pane = document.querySelector('[data-testid="crop-pane"]');
      return !!pane && pane.contains(document.activeElement);
    })()`);
    assert.equal(tabInsidePane, true, "Tab after Whole picture reset must stay inside crop-pane");

    // --- 4. Sidebar-opened crop restores scroll position and keeps focused button in view ---
    await key("Escape", "Escape");
    const sidebarPrep = await cdp.evalJs(`(async () => {
      await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
      const aside = document.querySelector("aside");
      const btn = document.querySelector('[data-testid="sidebar-crop-btn"]');
      if (!aside || !btn || btn.disabled) return null;
      const scrollable = getComputedStyle(aside).overflowY !== "visible" && aside.scrollHeight > aside.clientHeight;
      btn.scrollIntoView({ block: "center" });
      const beforeScroll = aside.scrollTop;
      btn.click();
      await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
      return { scrollable, beforeScroll, paneOpen: !!document.querySelector('[data-testid="crop-pane"]') };
    })()`);
    assert.ok(sidebarPrep?.paneOpen, "sidebar crop button must open crop-pane");

    await key("Escape", "Escape");
    const afterSidebarExit = await cdp.evalJs(`(async () => {
      await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
      const aside = document.querySelector("aside");
      const sticky = aside?.querySelector(".sticky-top");
      const btn = document.querySelector('[data-testid="sidebar-crop-btn"]');
      const ar = aside.getBoundingClientRect();
      const sr = sticky?.getBoundingClientRect();
      const br = btn.getBoundingClientRect();
      const visibleTop = sr ? Math.max(ar.top, sr.bottom) : ar.top;
      return {
        scrollTop: aside.scrollTop,
        activeIsBtn: document.activeElement === btn,
        inView: br.top >= visibleTop - 1 && br.bottom <= ar.bottom + 1,
      };
    })()`);
    assert.equal(afterSidebarExit.activeIsBtn, true, "focus must return to remounted sidebar-crop-btn");
    if (sidebarPrep.scrollable && sidebarPrep.beforeScroll > 0) {
      assert.ok(afterSidebarExit.scrollTop > 0, `aside.scrollTop must be restored (> 0), got ${afterSidebarExit.scrollTop}`);
    }
    assert.equal(afterSidebarExit.inView, true, `sidebar-crop-btn must be visible inside aside (${JSON.stringify(afterSidebarExit)})`);

    console.log("crop-regressions: PASS");
  }
} finally {
  cdp.close();
}

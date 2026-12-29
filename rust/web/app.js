// Runs the window on the canvas and lays the frame with a mail over it.
import init, { back, start } from "./mail.js";
import { graphicsLost } from "./model.js";

const canvas = document.querySelector("canvas");
let frame = document.querySelector("iframe");

// The other side is `Host` in crates/mail-app/src/browser.rs.
const host = {
  loadMail(page) {
    returnKeyboard();
    // A new `srcdoc` in the same frame would be a step in the history of the
    // tab, and Back would bring the mail before it into the frame.
    const next = frame.cloneNode();
    next.srcdoc = page;
    frame.replaceWith(next);
    frame = next;
  },
  placeMail(left, top, width, height) {
    Object.assign(frame.style, {
      left: `${left}px`,
      top: `${top}px`,
      width: `${width}px`,
      height: `${height}px`,
      visibility: "visible",
    });
  },
  hideMail() {
    returnKeyboard();
    // Not `display`, which may forget how far the mail was scrolled.
    frame.style.visibility = "hidden";
  },
  focusMail() {
    frame.focus({ preventScroll: true });
  },
  // Which way Tab has led out of the mail since the last call: 1 is forward and
  // -1 back.
  takeExit() {
    const way = exit;
    exit = 0;
    return way;
  },
  setCanGoBack(can) {
    canGoBack = can;
    followHistory();
  },
};

// A frame that goes away would keep the keys to itself.
function returnKeyboard() {
  if (document.activeElement === frame) canvas.focus({ preventScroll: true });
}

// Tab leads out of a mail to one of these. Without them it would go on to the
// buttons of the browser, and Shift+Tab to a place where egui does not hear it.
let exit = 0;
for (const [i, edge] of document.querySelectorAll("span").entries()) {
  edge.addEventListener("focus", () => {
    // From the browser's own buttons Tab leads here without a mail as well.
    if (frame.style.visibility === "visible") exit = i === 0 ? -1 : 1;
    canvas.focus({ preventScroll: true });
  });
}

// A drag that starts in egui ends in egui: over the mail the frame would take
// the moves and the release, and the button would stay pressed.
canvas.addEventListener("pointerdown", () => {
  frame.style.pointerEvents = "none";
}, { capture: true });
for (const type of ["pointermove", "pointerup", "pointercancel"]) {
  window.addEventListener(type, (event) => {
    if (event.buttons === 0) frame.style.pointerEvents = "";
  }, { capture: true });
}

// eframe has no way to paint again after the browser took the graphics away,
// as it does when its GPU process dies or when a phone needs the memory.
canvas.addEventListener("webglcontextlost", () => {
  graphicsLost();
  location.reload();
});

// The browser's Back closes an open mail before it leaves the app. For that an
// open mail has an entry of its own in the history.
let canGoBack = false;
let isLeavingEntry = false;

// Called in every frame.
function followHistory() {
  const hasEntry = history.state?.isOpen === true;
  if (isLeavingEntry || canGoBack === hasEntry) return;
  if (canGoBack) {
    history.pushState({ isOpen: true }, "");
  } else {
    isLeavingEntry = true;
    history.back();
  }
}

window.addEventListener("popstate", () => {
  if (isLeavingEntry) isLeavingEntry = false;
  else if (canGoBack) back();
});

try {
  await init();
  await start(canvas, host, "shadowRootMode" in HTMLTemplateElement.prototype);
  navigator.serviceWorker?.register("./sw.js").catch((error) => {
    console.warn("Mail will not start without a network:", error);
  });
} catch (error) {
  console.error(error);
  document.querySelector("p").hidden = false;
}

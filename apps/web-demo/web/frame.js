// Runs the demo in its own page and tells the page around it how it goes.

import init from "./demo.js";

/** Two presses of Esc within this time leave the demo. One belongs to its window. */
const TWICE_MS = 600;
/** How long a note stays. */
const NOTE_MS = 6000;

const note = document.getElementById("note");
let hideNote = 0;
let hasFailed = false;

/** Only a page of the same website hears it. */
function tell(state, why = "") {
  if (window.parent !== window) {
    window.parent.postMessage({ type: "tasklumen-demo", state, why }, location.origin);
  }
}

function fail(why) {
  if (!hasFailed) {
    hasFailed = true;
    tell("failed", String(why));
  }
}

/** What `src/demo.rs` calls. */
globalThis.demoPage = {
  languages() {
    const wanted = new URLSearchParams(location.hash.slice(1)).get("language");
    return wanted ? [wanted] : [...navigator.languages];
  },
  wordsForWindows(text, language, rtl) {
    note.dataset.text = text;
    note.dir = rtl ? "rtl" : "ltr";
    document.documentElement.lang = language;
  },
  opensWindows() {
    note.textContent = note.dataset.text;
    note.hidden = false;
    clearTimeout(hideNote);
    hideNote = setTimeout(() => {
      note.hidden = true;
    }, NOTE_MS);
  },
  ready() {
    // The keys go to the demo at once, because the visitor asked for it with a click.
    window.focus();
    tell("ready");
  },
  failed: fail,
};

// The links of the window lead to Windows Settings, which a browser does not have.
window.open = () => {
  globalThis.demoPage.opensWindows();
  return null;
};

// Without graphics the library only writes a paragraph into the page.
new MutationObserver((changes) => {
  for (const change of changes) {
    for (const added of change.addedNodes) {
      if (added.nodeName === "P") {
        added.remove();
        fail(added.textContent);
      }
    }
  }
}).observe(document.body, { childList: true });

// A panic ends the program inside; what is on the screen then does not react any more.
const isTheEnd = (error) => error instanceof WebAssembly.RuntimeError;
window.addEventListener("error", (event) => {
  if (isTheEnd(event.error)) {
    fail(event.message);
  }
});
window.addEventListener("unhandledrejection", (event) => {
  if (isTheEnd(event.reason)) {
    fail(event.reason);
  }
});

let lastEsc = -Infinity;
window.addEventListener(
  "keydown",
  (event) => {
    if (event.key !== "Escape" || event.repeat) {
      lastEsc = event.repeat ? lastEsc : -Infinity;
      return;
    }
    if (event.timeStamp - lastEsc < TWICE_MS) {
      lastEsc = -Infinity;
      tell("leave");
    } else {
      lastEsc = event.timeStamp;
    }
  },
  { capture: true },
);

init().catch(fail);

// What a website uses to show the demo of Tasklumen: see README.md of apps/web-demo.
// Loading this file loads nothing else. The demo itself comes with `start`.

/** The smallest window of Tasklumen. A narrower place shows it smaller. */
const MIN_WIDTH = 720;

/**
 * Whether this browser can probably run the demo. It is cheap, and loads nothing. A graphics driver
 * can still refuse; then `onFailed` of `start` is called.
 *
 * @returns {boolean}
 */
export function canRun() {
  if (typeof WebAssembly !== "object") {
    return false;
  }
  if (navigator.gpu) {
    return true;
  }
  const graphics = document.createElement("canvas").getContext("webgl2");
  graphics?.getExtension("WEBGL_lose_context")?.loseContext();
  return graphics !== null;
}

/**
 * Loads the demo into `container` and starts it. Call it after a click of the visitor. The
 * container needs a size of its own; what is in it stays, below the demo.
 *
 * @param {HTMLElement} container
 * @param {object} [options]
 * @param {string} [options.language] "en", "he", …; without it, the language of the browser
 * @param {string} [options.title] the name of the frame, for screen readers
 * @param {() => void} [options.onReady] its first picture is on the screen
 * @param {(why: string) => void} [options.onFailed] it cannot run, or it ended. It is gone already
 * @param {() => void} [options.onLeave] Esc was pressed twice: put the focus back into the page
 * @returns {{ stop: () => void }} `stop` removes the demo and frees its memory
 */
export function start(container, options = {}) {
  const { language, title = "Tasklumen, demo with an invented PC" } = options;
  const address = new URL("frame.html", import.meta.url);
  if (language) {
    // Behind the "#", so it is not sent to the server.
    address.hash = new URLSearchParams({ language }).toString();
  }

  const frame = document.createElement("iframe");
  frame.title = title;
  Object.assign(frame.style, {
    position: "absolute",
    top: "0",
    left: "0",
    border: "0",
    transformOrigin: "0 0",
    // Until the first picture, the container shows what it showed before.
    visibility: "hidden",
  });
  frame.src = address.href;

  const fit = () => {
    const { clientWidth: width, clientHeight: height } = container;
    const scale = Math.min(1, width / MIN_WIDTH) || 1;
    frame.style.width = `${width / scale}px`;
    frame.style.height = `${height / scale}px`;
    frame.style.transform = scale < 1 ? `scale(${scale})` : "none";
  };
  const sizes = new ResizeObserver(fit);

  const stop = () => {
    window.removeEventListener("message", listen);
    sizes.disconnect();
    frame.remove();
  };
  const listen = (event) => {
    if (event.source !== frame.contentWindow || event.data?.type !== "tasklumen-demo") {
      return;
    }
    switch (event.data.state) {
      case "ready":
        frame.style.visibility = "visible";
        frame.focus();
        options.onReady?.();
        break;
      case "failed":
        stop();
        options.onFailed?.(event.data.why);
        break;
      case "leave":
        frame.blur();
        options.onLeave?.();
        break;
    }
  };

  if (getComputedStyle(container).position === "static") {
    container.style.position = "relative";
  }
  window.addEventListener("message", listen);
  fit();
  sizes.observe(container);
  container.append(frame);
  return { stop };
}

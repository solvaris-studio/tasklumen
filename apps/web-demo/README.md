# The demo in a browser

The window of Tasklumen, with the same views as in the app (`crates/ui`), and an invented PC whose memory
is nearly full (`crates/core`, the simulated PC). It runs as WebAssembly inside a page.

- It reads nothing from the PC of the visitor and loads nothing but its own files.
- Ending an app, efficiency mode and startup apps change only the invented PC.
- Where the app would open another window, a short note says so. It saves no files.

## Build it

```
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo xtask web-demo
```

The result is a new folder of static files, `target\web-demo` or what `--out` names, and a list of how large
each file is. The version of `wasm-bindgen` has to be the one in `Cargo.lock`; the command says so if it is
not. Without `--quick` it also needs `cargo-about`, which writes the licenses of the crates. `--quick` is for
trying something out: the result is much larger.

To look at it, serve the folder on this PC and open `frame.html`:

```
python -m http.server 8080 --bind 127.0.0.1 --directory target\web-demo
```

## Show it on a website

Copy the whole folder to one place of the website, for example `/demo/`. The page then needs an element with
a size of its own, a picture in it for everybody who does not start the demo, and a button:

```html
<div id="demo" style="position: relative; aspect-ratio: 1120 / 760">
  <img src="now.webp" alt="Tasklumen says that memory is nearly full, and which app uses the most">
</div>
<button id="try">Try it here</button>
<p id="demo-says" role="status"></p>

<script type="module">
  import { canRun, start } from "/demo/tasklumen-demo.js";

  const button = document.getElementById("try");
  const says = document.getElementById("demo-says");
  if (!canRun()) {
    button.hidden = true;
    says.textContent = "Your browser cannot run the demo.";
  }
  button.addEventListener("click", () => {
    button.disabled = true;
    says.textContent = "Loading the demo…";
    start(document.getElementById("demo"), {
      language: "en",
      onReady: () => { says.textContent = "Press Esc twice to leave the demo with the keyboard."; },
      onFailed: () => { says.textContent = "Your browser cannot run the demo."; },
      onLeave: () => { button.disabled = false; button.focus(); },
    });
  });
</script>
```

| | |
|---|---|
| `canRun()` | whether the browser has WebAssembly and WebGL 2. It loads nothing |
| `start(container, options)` | loads the demo into the container. Nothing is loaded before this call |
| `language` | `de`, `en`, `es`, `fr`, `he`, `ja`, `pt`, `ru` or `zh`. Without it: the language of the browser |
| `title` | the name of the frame for screen readers, in the language of the page |
| `onReady()` | the first picture is there. Until then the container shows what it showed before |
| `onFailed(why)` | it cannot run here, or it ended. It is removed already, so the picture is back. `why` is for the console, not for people |
| `onLeave()` | Esc was pressed twice. The page has to put the focus back into itself |
| `stop()` of the result | removes the demo and frees its memory |

What the page has to say, because the demo cannot:

- **How to leave it with the keyboard.** The Tab key moves inside the demo, as in the app. Esc twice leaves it.
- **What it shows, in words.** The window is drawn into a canvas, so a screen reader finds nothing in it. This is
  so only in the browser, not in the app.

In a place narrower than 720 pixels, the smallest window of Tasklumen, the demo is drawn smaller. The wheel
scrolls the demo while the pointer is over it, not the page.

## Headers

No special header is needed. The demo runs on one thread, so the page does not have to be isolated with
`Cross-Origin-Opener-Policy` and `Cross-Origin-Embedder-Policy`.

- `demo_bg.wasm` should come as `application/wasm`; with another type it still runs, but starts later.
- It should come compressed, with Brotli, Zstandard or gzip.
- A website that sends `X-Frame-Options` or `frame-ancestors` has to allow itself for `frame.html`:
  `SAMEORIGIN` or `'self'`.
- A website with a `Content-Security-Policy` needs `script-src 'self'` and `frame-src 'self'` on the page with the
  button. `frame.html` brings its own, strict policy. If the website sends one for `frame.html` too, it has to allow
  `script-src 'self' 'wasm-unsafe-eval'`, `connect-src 'self'` and `style-src 'self'`.

**Cloudflare Pages** can do all of this. It compresses `application/wasm`
([documentation](https://developers.cloudflare.com/speed/optimization/content/compression/)), and a file may have
up to 25 MiB ([limits](https://developers.cloudflare.com/pages/platform/limits/)). Headers are set in a file
`_headers` ([documentation](https://developers.cloudflare.com/pages/configuration/headers/)). It sends visitors from
`frame.html` to `frame`; the demo works with both names. The names of the files do not change with a new
version, so they should not be kept without asking: the `max-age=0, must-revalidate` of Pages is right.

## Fonts

A browser does not have the fonts of Windows, and the demo may not bring them. It draws every text in Open Sans,
and Hebrew in Noto Sans Hebrew. Chinese and Japanese come from the fonts of the visitor.

| File in `fonts` | Where it is from |
|---|---|
| `OpenSans-*.ttf` | Open Sans 17, Apache License 2.0: the files of `mdbook-html` 0.5.4, only unpacked from WOFF2 |
| `NotoSansHebrew.ttf` | Noto Sans Hebrew, SIL Open Font License 1.1: the file of `cosmic-text` 0.19.0, unchanged |
| `TasklumenSigns.ttf` | the signs ↑ ↓ ⌄ ▸ ▾ ◂ and the letter m of Hack 3, MIT license, without hints and under a name of its own |

## Graphics

The demo draws with WebGL 2, also where the browser has WebGPU. With WebGPU, `gpui-fast` 0.1.23 leaves out
everything inside boxes with round corners, so the page would be empty. `src/demo.rs` says why. Try WebGPU
again when the library gets a new version.

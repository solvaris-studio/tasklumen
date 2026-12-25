//! The demo in a browser: the window of Tasklumen with an invented PC whose memory is nearly full.
//!
//! It runs only as WebAssembly inside a page. `cargo xtask web-demo` builds both; README.md says how
//! a website shows it.

#[cfg(target_family = "wasm")]
mod demo;
#[cfg(any(target_family = "wasm", test))]
mod story;

#[cfg(target_family = "wasm")]
fn main() {
    demo::start();
}

#[cfg(not(target_family = "wasm"))]
fn main() {
    eprintln!("The demo runs in a browser. `cargo xtask web-demo` builds it.");
    std::process::exit(2);
}

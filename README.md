# Learning about engines

Small, quirky tech demos for learning the fundamentals behind game engines: graphics, physics, and portable systems. The knowledge is the goal, not a general-purpose engine.

## Run a demo

You need Rust 1.95 or newer (`rustup update stable`).

```sh
cargo run -p clear-window
```

A dark purple window should open, and the terminal should name your graphics card. The first build takes the longest, because it compiles every library.

| Demo | What it shows |
| --- | --- |
| [`clear-window`](demos/clear-window) | The setup works: a window opens and the GPU fills it with one color. |

## How the code is organized

The repository is one Cargo workspace, and each demo is its own crate in `demos/`. A new folder there joins the workspace by itself. Library versions are listed once, in the root `Cargo.toml`.

When a second demo needs the same code, that code moves into a small shared crate. There is no shared crate yet, because there is only one demo.

### Inside `clear-window`

```mermaid
classDiagram
    class ApplicationHandler {
        <<trait from winit>>
        resumed()
        window_event()
    }
    class App {
        gpu: Option~Gpu~
    }
    class Gpu {
        window: Arc~Window~
        surface: Surface
        config: SurfaceConfiguration
        device: Device
        queue: Queue
        new(window, event_loop)
        resize(size)
        draw()
    }
    ApplicationHandler <|.. App : implements
    App *-- Gpu : owns, once the window exists
```

- `App` listens to the window and decides what to do.
- `Gpu` owns everything that is needed to draw into that window.

## Checks

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo check --target wasm32-unknown-unknown   # keeps the browser possible
```

The last command needs `rustup target add wasm32-unknown-unknown` once. It only shows that the code compiles for the web. The demos do not run in a browser yet.

# Retroban

A desktop Kanban board for one person, dressed as the desktops of the nineties (and one
from 2003). Written in Rust with [egui](https://github.com/emilk/egui).

![The board in the QNX Photon theme](docs/screenshots/qnx-photon-light.png)

## Features

- Three columns, To Do, Doing and Done, with drag and drop between them
- Cards with a description, a priority and a due date
- Search, and a filter by priority
- Undo and redo
- Projects kept as plain JSON files wherever you like, saved automatically
- Nine themes, each in light and dark

![The card editor](docs/screenshots/editor.png)

## Themes

| | |
|---|---|
| **IRIX** ![IRIX, light](docs/screenshots/irix-light.png) | **CDE** ![CDE, light](docs/screenshots/cde-light.png) |
| **NeXTSTEP** (dark) ![NeXTSTEP, dark](docs/screenshots/nextstep-dark.png) | **OS/2 Warp** ![OS/2 Warp, light](docs/screenshots/os-2-warp-light.png) |
| **Windows 3.1** ![Windows 3.1, light](docs/screenshots/windows-3.1-light.png) | **Windows Longhorn** (dark) ![Windows Longhorn, dark](docs/screenshots/windows-longhorn-dark.png) |
| **Rhapsody** (dark) ![Rhapsody, dark](docs/screenshots/rhapsody-dark.png) | **System 7** ![System 7, light](docs/screenshots/system-7-light.png) |

The themes use fonts that are installed on your computer. On Linux they look best with
Nimbus Sans, which is in the URW base 35 fonts (`fonts-urw-base35` on Debian and Ubuntu).

## Download

The [releases](https://github.com/hyphyphyph/retroban/releases) have builds for each system.

- **Linux** (x86_64): unpack `kanban-board-linux-x86_64.tar.gz` and run `bin/kanban-board`.
  To install it, copy `bin` and `share` into `~/.local`; `~/.local/bin` must be on your `PATH`.
- **Windows** (x86_64): unpack `kanban-board-windows-x86_64.zip` and run `kanban-board.exe`.
- **macOS** 11 or later (Apple Silicon and Intel): unpack `kanban-board-macos-universal.zip`
  and open `Kanban Board.app`.

The builds are not signed with a paid certificate, so Windows and macOS may warn about them
the first time. On macOS, allow the app under System Settings → Privacy & Security.

## Keyboard shortcuts

| Keys | Action |
|---|---|
| Ctrl+N | New card |
| Ctrl+F | Search |
| Ctrl+Z | Undo |
| Ctrl+Shift+Z | Redo |
| Ctrl+Enter | Save the open card |
| Escape | Close the card without saving, or cancel a drag |

## Building

With a current stable [Rust](https://rustup.rs):

```sh
cargo run --release     # build and start it
cargo test --workspace  # run the tests
cargo xtask install     # Linux: install it for the current user
```

## License

[MIT](LICENSE). The copy of [winit](https://github.com/rust-windowing/winit) in
`vendor/winit` has one change and keeps its own [Apache 2.0 license](vendor/winit/LICENSE).

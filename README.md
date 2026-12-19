# Retroban

A desktop Kanban board for one person, dressed as the desktops of the eighties, the
nineties and the early 2000s. Written in Rust with [egui](https://github.com/emilk/egui).

![The board in the QNX Photon theme](docs/screenshots/qnx-photon-light.png)

## Features

- Three columns, To Do, Doing and Done, with drag and drop between them
- Cards with a description, a priority and a due date
- Search, and a filter by priority
- Undo and redo
- Projects kept as plain JSON files wherever you like, saved automatically
- Eighteen themes, each in light and dark

![The card editor](docs/screenshots/editor.png)

## Themes

| | |
|---|---|
| **IRIX** ![IRIX, light](docs/screenshots/irix-light.png) | **CDE** ![CDE, light](docs/screenshots/cde-light.png) |
| **NeXTSTEP** (dark) ![NeXTSTEP, dark](docs/screenshots/nextstep-dark.png) | **OS/2 Warp** ![OS/2 Warp, light](docs/screenshots/os-2-warp-light.png) |
| **Windows 3.1** ![Windows 3.1, light](docs/screenshots/windows-3.1-light.png) | **Windows Longhorn** (dark) ![Windows Longhorn, dark](docs/screenshots/windows-longhorn-dark.png) |
| **Rhapsody** (dark) ![Rhapsody, dark](docs/screenshots/rhapsody-dark.png) | **System 7** ![System 7, light](docs/screenshots/system-7-light.png) |
| **BeOS** ![BeOS, light](docs/screenshots/beos-light.png) | **System 1** ![System 1, light](docs/screenshots/system-1-light.png) |
| **Windows 2000** ![Windows 2000, light](docs/screenshots/windows-2000-light.png) | **Platinum** ![Platinum, light](docs/screenshots/platinum-light.png) |
| **Workbench 1.3** ![Workbench 1.3, light](docs/screenshots/workbench-1.3-light.png) | **KDE 2** ![KDE 2, light](docs/screenshots/kde-2-light.png) |
| **GNOME Bluecurve** (dark) ![GNOME Bluecurve, dark](docs/screenshots/gnome-bluecurve-dark.png) | **Windows XP** ![Windows XP, light](docs/screenshots/windows-xp-light.png) |
| **OS/2 PM** ![OS/2 PM, light](docs/screenshots/os-2-pm-light.png) |  |

The themes use fonts that are installed on your computer. On Linux they look best with
Nimbus Sans, which is in the URW base 35 fonts (`fonts-urw-base35` on Debian and Ubuntu).

## Download

The [releases](https://github.com/hyphyphyph/retroban/releases) have builds for each system.

- **Linux** (x86_64): unpack `retroban-linux-x86_64.tar.gz` and run `bin/retroban`.
  To install it, copy `bin` and `share` into `~/.local`; `~/.local/bin` must be on your `PATH`.
- **Windows** (x86_64): unpack `retroban-windows-x86_64.zip` and run `retroban.exe`.
- **macOS** 11 or later (Apple Silicon and Intel): unpack `retroban-macos-universal.zip`
  and open `Retroban.app`.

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

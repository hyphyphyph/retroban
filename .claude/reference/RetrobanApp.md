# Retroban App

## Description

A desktop Kanban board for one person. Cards are created, edited, deleted and dragged between three fixed columns; cards can be searched and filtered by priority; changes can be undone and redone; and the work is kept in projects, each a JSON file on the computer. The last project opens at the next start, and recent projects are a pick away in the toolbar.

## Objective

Clean and deliberate, in the active theme and appearance chosen through [ThemeMode](./interface/ThemeMode.md#theme-mode). The board looks designed rather than like a default egui demo, stays fully usable in a 900x600 window, and keeps its board logic separate from the interface and covered by tests.

## Scope

A local Kanban board for one user on one computer, holding several projects, each a JSON file the user chooses, with cards, drag-and-drop moving, search and priority filtering, undo and redo, recent projects and automatic saving. Accounts, sharing, sync, custom columns and themes of the user's own are outside it.

## Technology

```
language: Rust
gui: eframe with egui, in one native window
storage: JSON files on the local computer, one file per project
```

## Window

- The application opens one native window titled Retroban at 900x600, with the title bar of the active theme and appearance of [ThemeMode](./interface/ThemeMode.md#theme-mode). The window can be resized, and every control remains reachable and usable at 900x600.
- The window is minimised, maximised, restored and closed with the buttons of the title bar, as far as the active theme has them, and always with the window menu. Closing it there follows the same rules as closing the window in any other way.
- Closing the window quits the application.
- When the most recent save failed, closing the window asks once whether to quit and lose the unsaved change.
- Closing the window while the card editor is open discards the unfinished edit and quits.

## Quality

- The project builds with no warnings and all tests pass.
- The board logic of [BoardLogic](./board/BoardLogic.md#board-logic) is separate from the interface code of [BoardView](./interface/BoardView.md#board-view), and it is tested on its own without opening a window.
- The recent projects, their record and opening a project are covered by tests without opening a window.

## Areas

```
board: The board model, cards, priorities, filtering, history and file, in [Board](./board/Board.md#board), [Card](./board/Card.md#card), [Priority](./board/Priority.md#priority), [CardFilter](./board/CardFilter.md#card-filter), [UndoHistory](./board/UndoHistory.md#undo-history), [BoardFile](./board/BoardFile.md#board-file) and [BoardLogic](./board/BoardLogic.md#board-logic).
projects: The projects, their files and the recent list, in [Project](./board/Project.md#project), [RecentProjects](./board/RecentProjects.md#recent-projects) and [AppFiles](./AppFiles.md#app-files).
interface: The window, card editor, shortcuts and the choice of theme and appearance, in [BoardView](./interface/BoardView.md#board-view), [CardEditor](./interface/CardEditor.md#card-editor), [Shortcuts](./interface/Shortcuts.md#shortcuts), [ThemeMode](./interface/ThemeMode.md#theme-mode), [QnxPhotonTheme](./interface/QnxPhotonTheme.md#qnx-photon-theme), [IrixTheme](./interface/IrixTheme.md#irix-theme), [CdeTheme](./interface/CdeTheme.md#cde-theme), [NextStepTheme](./interface/NextStepTheme.md#next-step-theme), [Os2WarpTheme](./interface/Os2WarpTheme.md#os-2-warp-theme), [Windows3Theme](./interface/Windows3Theme.md#windows-3-theme), [WindowsLonghornTheme](./interface/WindowsLonghornTheme.md#windows-longhorn-theme), [RhapsodyTheme](./interface/RhapsodyTheme.md#rhapsody-theme), [System7Theme](./interface/System7Theme.md#system-7-theme), [BeOsTheme](./interface/BeOsTheme.md#be-os-theme), [MacSystem1Theme](./interface/MacSystem1Theme.md#mac-system-1-theme), [Windows2000Theme](./interface/Windows2000Theme.md#windows-2000-theme), [MacPlatinumTheme](./interface/MacPlatinumTheme.md#mac-platinum-theme), [AmigaWorkbench1Theme](./interface/AmigaWorkbench1Theme.md#amiga-workbench-1-theme), [Kde2Theme](./interface/Kde2Theme.md#kde-2-theme), [GnomeBluecurveTheme](./interface/GnomeBluecurveTheme.md#gnome-bluecurve-theme), [WindowsXpTheme](./interface/WindowsXpTheme.md#windows-xp-theme) and [Os2PresentationManagerTheme](./interface/Os2PresentationManagerTheme.md#os-2-presentation-manager-theme).
installation: The installer, the desktop entry and the icon, in [Installation](./Installation.md#installation).
```

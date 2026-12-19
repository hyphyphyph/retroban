# Installation

## Description

How the application gets onto a Linux computer and shows up there: its installer, its entry in the applications menu and its icon.

## Installer

- The command cargo xtask install builds the release version and installs it for the current user below ~/.local, without administrator rights. The option --prefix installs below another directory, and --no-build installs the release build that is already there.
- It installs the program as kanban-board, the desktop entry and the icon in all its sizes. Running it again updates them, also while the application is open.
- The command cargo xtask uninstall removes what was installed, and takes --prefix as well. The projects and the files of the application stay as they are.
- The commands are in a package of their own, xtask, with no dependencies and with tests, and cargo xtask help explains them.

## Desktop Entry

- The entry is kanban-board.desktop, named Kanban Board, in the office category. It starts the program by its full path.
- The window has the application id kanban-board, so the desktop shows it with the name and the icon of the entry.

## Icon

- A window with an indigo title bar and three sunken columns, with yellow cards in the first, a coral one in the second and green ones in the third. A white card with a coral edge is on its way across them, tilted and casting a shadow.
- At 32 pixels and smaller the icon is a simpler drawing on whole pixels, without the moving card.
- The icon is the same in every theme and appearance. The window carries it too, for desktops that do not take it from the desktop entry.

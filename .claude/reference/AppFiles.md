# App Files

## Description

The directory where the application keeps its own files, apart from the project files the user places elsewhere.

## Directory

- On Linux the directory is $XDG_DATA_HOME/retroban/, which is ~/.local/share/retroban/ when XDG_DATA_HOME is not set.
- The directory is created when it does not exist.
- The application was called Kanban Board at first. When there is only a directory with its old name, kanban-board, that one is moved to the new name at the start, and the recent projects in it are followed there.

## Holds

- board.json, the default project file, opened when there is no project to reopen.
- projects.json, the record of the recent projects.
- theme.json, the stored choice of theme and appearance.

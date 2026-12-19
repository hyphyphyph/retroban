# App Files

## Description

The directory where the application keeps its own files, apart from the project files the user places elsewhere.

## Directory

- On Linux the directory is $XDG_DATA_HOME/kanban-board/, which is ~/.local/share/kanban-board/ when XDG_DATA_HOME is not set.
- The directory is created when it does not exist.

## Holds

- board.json, the default project file, opened when there is no project to reopen.
- projects.json, the record of the recent projects.
- theme.json, the stored choice of theme and appearance.

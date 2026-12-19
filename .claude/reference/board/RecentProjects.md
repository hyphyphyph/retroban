# Recent Projects

## Description

The projects the application remembers: the project that was open last and the list of recent projects.

## Stored

- The record of [AppFiles](../AppFiles.md#app-files) is one JSON object with the fields last, the path of the last project that was open, and recent, the list of the paths of the recent projects, most recent first.
- A missing, unreadable or malformed record starts the application with no recent projects and no last project, and is not reported and not copied, because it holds no board data.
- When the record cannot be written, the recent list still works for the rest of the run and the failure is not reported.

## List

- The recent projects, each a [Project](./Project.md#project), are those that were opened, created or switched to, most recent first, each path appearing once.
- Every opening, creation and switch puts its project at the front of the list and records it as the last project.
- At most eight projects are kept in the list, and an older one falls off the end.
- The current project is always the first entry of the list and the last project of the record.

## Start

- At start the application opens the last project of the record when its file exists.
- With no last project, or when its file no longer exists, the application opens the default project file of [AppFiles](../AppFiles.md#app-files).
- At start every recent entry whose file no longer exists is dropped from the list.

## Forgetting

- When the user picks a recent project whose file cannot be opened, it is removed from the list.

## Tests

- A record round-trips: saving the last project and the recent list and loading them again gives the same last project and list.
- Opening a project already in the list moves it to the front without repeating it, and the list keeps at most eight.
- A missing, malformed or unreadable record gives no recent projects and the default project.
- A last project whose file is missing falls back to the default project and leaves the list.

# Board Logic

## Description

The headless core of the board. It owns the current project and its board, applies every change with its undo step, derives the visible cards, opens projects, and loads and saves their files.

## Ownership

- The current project and the board held here are the single authoritative state of the application. The visible cards are derived from it with [CardFilter](./CardFilter.md#card-filter), and the current project's file is its saved copy through [BoardFile](./BoardFile.md#board-file).
- The interface changes nothing directly. It calls the operations of the board logic and renders the resulting board.
- The board logic does not depend on eframe, egui or any window code, and it can be used and tested without opening a window.

## Operations

- create adds a new [Card](./Card.md#card) with a fresh identity where [Board](./Board.md#board) places a new card, starting at the default priority of [Priority](./Priority.md#priority), with no description and no due date. It takes the title and other fields from the saved card editor.
- edit replaces the fields of a card, meaning title, description, priority and due date, and moves the card to the end of another column when the saved column differs from its current column. The whole save is one step.
- delete removes a card from its column.
- move removes a card from its column and inserts it into a target column either before a given card or at the end of the column. Moving a card to the column and position it already has changes nothing, records no step and does not save.
- undo and redo follow [UndoHistory](./UndoHistory.md#undo-history).
- setFilter changes the search text or the priority filter of [CardFilter](./CardFilter.md#card-filter), where the priority filter is All or one of the [Priority](./Priority.md#priority) values. It is not a board change and records no undo step.
- visibleCards gives the cards visible in a column under the current filter, in column order; columnCount gives the number of visible cards in a column.
- openProject makes the [Project](./Project.md#project) at a given path the current project and presents the board loaded from its file through [BoardFile](./BoardFile.md#board-file). The filter and the undo history start again as [CardFilter](./CardFilter.md#card-filter) and [UndoHistory](./UndoHistory.md#undo-history) define, and the next change saves to the new project's file.
- newProject makes an empty board the current project at a given path, writes it to that file at once, and presents it.

## Rules

- Every operation checks its inputs. A blank title, a due date that is neither empty nor a real calendar date written as YYYY-MM-DD, a priority outside the three values, or a card identity that does not exist is refused, and the board stays unchanged.

## Start

- At start the board logic opens the project that [RecentProjects](./RecentProjects.md#recent-projects) chooses and presents the board loaded from its file through [BoardFile](./BoardFile.md#board-file). A damaged file gives the empty board and the report that [BoardFile](./BoardFile.md#board-file) defines.

## Project

The current [Project](./Project.md#project), whose file holds the board.

## Tests

- Moves: a card moved to another column, to the top, middle and end of the same column, dropped at its current position, and moved while a filter is active.
- Undo and redo: every operation is one step; undo restores a card's former column, position, fields and identity, and removes a created card; redo reapplies; a new change clears redo.
- Filters: case-insensitive search in title and description, the priority filter alone and combined with search, visible counts, and the no-matches case.
- Loading: covered together with [BoardFile](./BoardFile.md#board-file), including a damaged file.
- Projects: opening another project presents its board and clears the filter and the history, and the next change saves to its file; a new project starts empty in its file and on the board.

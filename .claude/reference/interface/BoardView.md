# Board View

## Description

The board window, with a toolbar, three columns of cards, a project menu, drag-and-drop moving, and notices for projects, loading and saving.

## Layout

- One toolbar bar of the active theme runs across the top of the window, with its groove separating it from the board below. From left to right it holds the New card push button, the search box, the priority option menu, the Undo and Redo push buttons, and a Clear filters push button that appears while a search or priority filter is active.
- Below the toolbar, the three columns of the [Board](../board/Board.md#board) stand side by side, equal in width, in the order To Do, Doing, Done. Each column has a header bar of the active theme showing its name in bold and the count of its visible cards at its right, and below it its own list of cards in the list colour of the theme, with the scroll bar of the theme.
- The layout fits 900x600 with every control of the toolbar and all three columns visible and no horizontal scrolling. A long card title wraps or is truncated, and a card description is shown on at most two lines truncated; the full text is always readable in the card editor.
- At the far left of the toolbar, apart from the other controls, is the project option menu, showing the name of the current project, truncated with an ellipsis when the toolbar has no room for it.
- At the far right of the toolbar, apart from the other controls, is the theme option menu: an option menu of the active theme showing the name of that theme and listing the names of the themes of [ThemeMode](./ThemeMode.md#theme-mode). Beside it, to its left, is the appearance option menu, showing Light or Dark and listing Light and Dark.

## Cards

- A card is a panel face with the outline and the corners of the active theme, showing its title in bold, its description when it has one, its priority label and its due date when it has one.
- An overdue card has a bar in the ink colour along its top edge and shows an Overdue tag on the ink colour beside its due date, which is set in bold. A card in Done never shows the overdue treatment.
- The card under the pointer takes its outline in the active colour; a card being dragged takes the selected look and follows the pointer.
- The dragged card is above everything else on the board, including the insertion bar. Its fill is slightly see-through, so the bar stays visible beneath it, and its text is not.

## Interactions

- Clicking a card, meaning a press and release without moving, opens [CardEditor](./CardEditor.md#card-editor) for that card. Each card can also receive keyboard focus with Tab, and Enter opens its editor.
- The New card button and Ctrl+N open [CardEditor](./CardEditor.md#card-editor) for a new card.
- Pressing on a card and moving the pointer drags it. Releasing over a column drops it where the drop indicator shows.
- While dragging, the column under the pointer gains a two-pixel inner border in the active colour, and a solid bar in the active colour marks the exact gap where the card will land, between the two cards it will sit between or below the last card of the column. A column without visible cards shows the insertion bar at the top of its empty area.
- Releasing the drag outside all three columns, or pressing Escape during the drag, cancels the move and changes nothing.

## States

- Empty board: with no cards on the board and no filter active, each column shows a quiet empty area and the board shows a short hint to create the first card with New card or Ctrl+N.
- No matches: when a filter is active and hides every card, the board shows a centred message naming the search text and the priority filter, with a Clear filters button, in place of the column contents. The empty-board hint does not appear while a filter is active.
- Filter controls: the search box shows the current search text with the placeholder Search titles and descriptions, and the priority option menu shows the selected filter, All or one of the priority labels, so the active filter is always visible. Clear filters clears both the search text and the priority back to All.
- Notices: a notice above the columns is a panel face with the outline of the theme, ink text and a Dismiss push button.
- Damaged file notice: when the project file was damaged as the project was opened, a notice above the columns says that the file could not be read, names the path of the kept copy, says that the board is empty, and can be dismissed. When the damaged copy could not be written, the notice instead says that the damaged file was kept untouched and that changes will not be saved.
- Project notice: when a chosen project cannot be opened, a notice above the columns names the file that could not be opened and can be dismissed.
- Save failure notice: when a save fails, a persistent warning above the columns names the project file and the error and stays until a save succeeds or the user dismisses it, instead of disappearing on its own.
- The Undo and Redo buttons are disabled while their history is empty.

## Project

- The project option menu shows the name of the current project and lists the recent projects of [RecentProjects](../board/RecentProjects.md#recent-projects), most recent first, each as its name with the folder that holds its file after it, and the current project marked as the chosen row. Below the projects, set apart from them, the list holds Open… and New project….
- Picking the current project closes the menu and changes nothing.
- Picking a recent project, Open… or New project… switches to that project under the rules of [Project](../board/Project.md#project) and [BoardLogic](../board/BoardLogic.md#board-logic): each column scrolls back to its top, focus returns to the project option menu, and every notice of the previous project clears. The active theme and appearance stay as they are.
- Open… opens the file chooser of the desktop for an existing JSON file, starting in the folder of the current project's file. Choosing a file opens it as the current project; cancelling changes nothing.
- New project… opens the file chooser of the desktop for the place and name of a new project file, starting in the folder of the current project's file. The chosen file becomes the current project with an empty board and is written at once; a file that already exists is replaced only after the chooser's own confirmation; cancelling changes nothing.
- When the most recent save failed, picking another project, Open… and New project… ask once whether to leave and lose the unsaved change. Declining keeps the current project and its board.

## Theme

The active theme and appearance of [ThemeMode](./ThemeMode.md#theme-mode) give the frame, palette, controls, type and measurements used throughout this view.

## Editor

[CardEditor](./CardEditor.md#card-editor)

## Shortcuts

[Shortcuts](./Shortcuts.md#shortcuts)

## Logic

[BoardLogic](../board/BoardLogic.md#board-logic)

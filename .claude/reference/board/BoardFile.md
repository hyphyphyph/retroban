# Board File

## Description

The JSON file of one project: the format of its board, how it is saved safely, and how it is loaded.

## Format

- The file is one JSON object with the fields version and columns.
- version is the number 1.
- columns is a list of three column objects in the order To Do, Doing, Done.
- Each column object has key, one of to-do, doing or done, and cards, the list of card objects from top to bottom.
- Each card object has id, a string unique in the board; title, a non-blank string; description, a string or null; priority, one of low, medium or high; and dueDate, a date in YYYY-MM-DD form or null. An absent optional field reads as null.
- The three columns are matched by key, so their order in the file does not matter. Column names and priority labels come from the board, not the file. Fields the format does not name are ignored.

## Saving

- The board of the current project saves after every board change, which is create, edit, delete, move, undo and redo. It does not save for a filter change, for opening the card editor or for typing in it, and opening another project saves nothing.
- A save writes the complete new content to a temporary file in the directory of the project file, flushes it to the disk, and then replaces the project file with one rename. An interruption before the rename leaves the previous project file intact and complete.
- When a save fails, the previous project file stays as it was and the board in memory keeps its changes. The interface shows a notice naming the project file and the error. The next board change attempts a save again, and a successful save removes the notice.

## Loading

- A project whose file does not exist yet gives an empty board with the three columns.
- A valid file restores the columns, the cards and their order.
- A file is damaged when its content is not valid JSON, or when it breaks the format. It breaks the format when a version other than 1 is given, when version or columns is missing, when a column key is other than the three, when a column is missing or repeated, when a card has no non-blank title, when a priority is other than the three, when a due date is not a real date in YYYY-MM-DD form, or when a card identity is repeated in the board.
- When the project file is damaged, a copy is written beside it before anything else is saved, in the same directory, named after the file with .damaged-<date>-<time>.json in place of .json, using the local date and time, as board.damaged-2026-12-18-101500.json for board.json and Work.damaged-2026-12-18-101500.json for Work.json. The board starts empty, and the interface shows a notice naming the copy. Repeated damage never overwrites an earlier copy.
- When the damaged copy cannot be written, the damaged file is left untouched, automatic saving is off while that project stays the current project, and the notice says that the damaged file was kept and that changes will not be saved.

## Tests

- Loading a missing file gives an empty board, and loading a valid file restores it.
- Loading a damaged file keeps a copy beside it, reports the copy, and gives an empty board.
- Content that breaks the format is treated as damaged.
- A save interrupted before replacement leaves the previous file unchanged and complete.
- The damaged copy is named after the project file it belongs to.

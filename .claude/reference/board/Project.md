# Project

## Description

One board kept in a JSON file of the user's choosing.

## Identity

- A project is identified by the path of its file, which is named with the .json extension.
- The name of a project is its file name without the .json extension, as Work for ~/boards/Work.json. The project menu shows this name.
- A chosen name for a new project without the extension gets .json added.

## Files

- The board of a project is stored in its file, in the format and by the saving and loading rules of [BoardFile](./BoardFile.md#board-file).
- A new project starts with an empty [Board](./Board.md#board) of the three columns, and its file is written at once, so every project has a file from the moment it exists.
- Each project keeps its own board, cards and file. Cards are never shared between projects.

## Opening

- Opening a project makes it the current project and presents the board loaded from its file through [BoardFile](./BoardFile.md#board-file).
- A file whose content is damaged opens as a project with an empty board, under the damaged file rules of [BoardFile](./BoardFile.md#board-file).
- A file that does not exist or cannot be opened for reading does not become a project: the current project and its board stay as they are, and the attempt is reported in a notice naming the file.

## Tests

- The name of a project is its file name without the .json extension.
- A new project is written at once as an empty board and opens as that board.
- Opening a valid project presents its board, and opening it again gives the same board.

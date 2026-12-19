# Card

## Description

One card on the board, holding the user's task and belonging to one column.

## Fields

- id, a stable identity unique in the board, kept when the card is saved, loaded and restored by undo
- title, a required text
- description, an optional text
- priority, one of the [Priority](./Priority.md#priority) values
- dueDate, an optional calendar date with no time of day

## Rules

- A title is trimmed of surrounding whitespace when the card is saved.
- A card never holds a blank title, meaning a title that is empty or only whitespace.
- Today is the local calendar date of the computer.
- A card is overdue when its due date is earlier than today and its column is not Done. A card due today is not overdue, and a card in Done is never overdue.
- A card's identity never changes when it is edited or moved, and it stays the same through undo and redo.

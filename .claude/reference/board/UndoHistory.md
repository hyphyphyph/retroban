# Undo History

## Description

The history of board changes that undo and redo walk through during one run.

## Steps

- One undo step is one completed change of the board: creating a card, saving an edit to a card, deleting a card, or moving a card to a new column or position.
- Saving an edit that also moves the card to another column records one step for the whole save.
- Dropping a card where it already is changes nothing and records no step.
- Searching, changing a filter, opening or closing the card editor and cancelling an edit record no step.

## Behaviour

- Undo reverses the most recent step that is not undone and restores the board to its state before that step. A deleted card returns with the same identity to its former column and position. An edited card returns to its former fields and column. A created card is removed. A moved card returns to its former column and position.
- Redo reapplies the most recently undone step.
- A new board change after an undo discards all redo steps.
- Undo and redo save the board as every other change does.
- The history belongs to the current run and the current project only, and starts empty. Opening or switching to a project empties it, and the board loaded then is the state before the first step.
- Undo and redo do nothing when their history is empty, and the interface shows each disabled.

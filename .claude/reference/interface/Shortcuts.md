# Shortcuts

## Description

The keyboard shortcuts of the board window and the rule that keeps them out of text fields.

## Bindings

- Ctrl+N opens the card editor for a new card.
- Ctrl+Z undoes the last board change, as [UndoHistory](../board/UndoHistory.md#undo-history) defines.
- Ctrl+Shift+Z redoes the last undone change.
- Ctrl+F moves focus to the search box and selects its text.
- Ctrl+Enter saves the open card editor, for a new card and for an existing one, as its Save button does. While Save is disabled it does nothing.
- Escape cancels the open card editor without changing the card, and cancels a drag in progress.

## Text Fields

- While a text field has keyboard focus, including the search box and the fields of the card editor, the New card, undo, redo and focus-search shortcuts do not fire, and the keys act on the text field as ordinary typing and text editing.
- Escape still closes the card editor while one of its text fields has focus, and Ctrl+Enter still saves it, also from the Description field, where Enter alone starts a new line.
- Outside a text field the shortcuts act at once, with no menu or confirmation.

## Homes

- Every shortcut also has a visible control: the New card button, the Undo and Redo buttons, the search box and the Save and Cancel buttons of the card editor.

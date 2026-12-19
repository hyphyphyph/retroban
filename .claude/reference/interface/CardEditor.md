# Card Editor

## Description

The modal dialog that creates a card or edits an existing one.

## Fields

- Title, a single-line text field, required.
- Description, a multi-line text field, optional.
- Priority, a choice of the [Priority](../board/Priority.md#priority) labels Low, Medium and High. A new card starts at the default priority.
- Due date, an optional date typed as YYYY-MM-DD, with a Clear date button beside it.
- Column, a choice of To Do, Doing and Done, To Do for a new card, and the card's current column for an existing card.

## Behaviour

- The dialog is modal. The board behind it does not respond until the dialog closes, and clicking outside the dialog does not close it.
- A new [Card](../board/Card.md#card) exists only when the dialog is saved; nothing is added to the board when the dialog is cancelled.
- Save adds the new card to the board, or applies the edited fields to the existing card, as one change and one undo step through [BoardLogic](../board/BoardLogic.md#board-logic). A changed Column moves the card to the end of the chosen column; an unchanged Column keeps its position.
- Save is disabled while the title is blank, meaning empty or only whitespace, or while the due date text is not valid. The reason is shown beside the offending field.
- Due date text is valid when it is empty, meaning no due date, or a real calendar date written as YYYY-MM-DD.
- Delete appears for an existing card only, apart from Save and Cancel. It deletes the card and closes the dialog without a confirmation, because undo restores the card.
- Cancel closes the dialog and changes nothing. Escape does the same, also while a text field in the dialog has focus.

## Appearance

- The dialog is a dialog of the active theme: a panel body inside the frame of the theme, with its title bar reading New card or Edit card in light text.
- The Title, Description and Due date fields are the text fields of the theme, and the Priority and Column choices are radio groups of the theme, each with every choice shown.
- Clear date, Save, Cancel and Delete are push buttons of the theme, with Save as the default button, and Delete set apart from Save and Cancel.
- The board behind the dialog is not dimmed and its content does not change while the dialog is open.

## Focus

- On opening, focus moves into the dialog, into the Title field, and stays inside the dialog while it is open.
- On closing, focus returns to the card the dialog was for, where it now appears on the board. When that card is not visible, for example after a delete or when the active filter hides it, focus returns to the New card button.

## Theme

The active theme and appearance of [ThemeMode](./ThemeMode.md#theme-mode) give the frame, controls, type and measurements of the dialog.

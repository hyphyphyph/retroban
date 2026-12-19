# Card Filter

## Description

The search text and priority filter that choose which cards are shown on the board.

## State

- search, the text of the search box, empty at start
- priority, the selected priority filter, All at start

## Rules

- The search text matches a [Card](./Card.md#card) when its trimmed text appears in the card's title or description, ignoring case. An empty search text matches every card.
- The priority filter matches a card when it is All or equals the card's [Priority](./Priority.md#priority) value.
- A card is visible when the search text and the priority filter both match it.
- Filters apply to every column, including Done.
- A card that is not visible is hidden from its column while the filter stays active.
- Visible cards keep the column order.
- A column header shows the number of visible cards in that column, which is the column's full size when no filter is active.
- The filters change while the user types and apply without a confirmation.
- Saving an edit that makes a card stop matching the active filter hides the card.
- Moving cards stays possible while a filter is active. A drop before a visible card places the moved card immediately before that card in the column's full order, and a drop after the last visible card places it at the end of the column.
- When a filter is active and hides every card in the board, the interface shows the no-matches state naming the active filter values, with an action that clears them. This differs from an empty board with no filter active, which invites the first card.
- Filter state is not undoable and is not saved to the project file. Every run starts with an empty search and the All priority filter, and opening or switching to a project starts it again in the same way.

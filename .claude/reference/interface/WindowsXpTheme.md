# Windows Xp Theme

## Description

Windows XP with the Luna theme: warm cream panels, a rounded blue title bar and frame, a red close button, round pale buttons and Tahoma type.

## Name

Windows XP

## Look

- Panels are warm cream, #ECE9D8, with square corners; raised parts carry a white line along their top and left and the darkEdge colour, #ACA899, along their bottom and right.
- Cards, notices, text fields and lists are flat white boxes inside a blue-grey outline, #7F9DB9, without a recessed bevel.
- The frame of a dialog has a deep blue, #1A50B8.

## Title Bar

- The bar grades from a deep blue, #1A50B8, at its bottom to a brighter blue, #3980F4, at its top, with slightly rounded top corners and a light line along its top. Its title stands at the left in bold light text after the small application icon, which is the menu box.
- At its right are three rounded square buttons, a little lighter than the bar, with white signs: minimise with a low bar, maximise with a box, or overlapping boxes while the window is maximised, and close with a cross. The close button is red, #D8472E.
- When the window is not active the bar grades from a pale blue, #7A9AD8, to a lighter one, #B6C8EE, with its title in ink.

## Buttons

- Push buttons are nearly white with round corners of three pixels, a soft light band along their top and a dark blue outline, #003C74. The button under the pointer gains an inner glow in orange, #F0A040, and the default button one in blue, #3A7BE0.
- Keyboard focus is a dotted box around the label.
- An option menu is a white field inside the blue-grey outline with a pale blue button, #C4D6F0, joined at its right holding a dark blue triangle.
- Radio buttons are white circles with a dark blue outline and a dot in the active colour.

## Fields

- Text fields and lists are white inside the blue-grey outline. A field with the focus has a line in the active colour inside its outline. A selected row is the active colour, #316AC5, with white text.
- A column header is a cream bar with the white top and left line of a raised part and its name in bold at the left.

## Scroll Bars

- The bar stands inside the outline of its list, in a pale blue trough, #DCE4F5. Its arrows are pale blue boxes, #C4D6F0, with a dark blue triangle at the two ends, and its thumb is a pale blue bar, #C4D6F0, the length of what is shown. The thumb is gone when there is nothing to scroll.

## Dark

- Panels are a warm charcoal, raised parts carry a light line along their top and left and a dark one along their bottom and right, and fields and lists are dark inside a blue-grey outline. A selected row is a deeper blue, #2E63B8, with light text.
- The title bar grades from a deep blue, #173F8F, to a brighter one, #2E6AC8, with its rounded top corners and the light line, and the frame of a dialog has that deep blue; the close button is a deeper red, #A83424. When the window is not active the bar grades between two dark greys with its title in light grey.
- Push buttons are a dark cream-grey with the dark blue outline, the glow under the pointer is a muted orange, #B07830, and that of the default button a blue, #4A7AC8. The trough of a scroll bar is a deep blue-grey, #232833, and its arrows and thumb are dark blue boxes.

## Tokens

- Every theme gives two palettes, palette for its light appearance and darkPalette for its dark appearance. Both have the fourteen colours panel, lightEdge, darkEdge, outline, field, active, ink, label, button, list, trough, selection, selectedInk and faint, with the meanings of the paletteRoles below. Where a theme names a shade of its own in its text, that shade is taken from the palette of the active appearance.
- Every theme gives the font, bodySize and metaSize of its type, and the measurements edge, line, corner, groove, windowPadding, columnGap, cardGap, cardPadding and scrollbarWidth.
- Measurements are in pixels of the window and are the same everywhere, so the frame, the toolbar, the columns, the cards, the controls and the scroll bars of the window all move together when the theme changes.

## Appearances

- Every theme has a light appearance and a dark appearance. The light appearance is the theme as described under look, titleBar, buttons, fields and scrollBars; the dark appearance is the same desktop with the same shapes, measurements, type and behaviour, coloured from darkPalette.
- In the dark appearance the roles of paletteRoles keep their meanings, lighter tints are mixed towards the lightEdge colour and darker tints and shadows towards darkEdge or outline. The list under dark of each theme gives the rest of what changes; anything it does not mention is as the theme describes.
- A change of appearance changes no shape, measurement or behaviour, so the window, its controls and the board move and respond as before.

## Style

- Every theme describes the desktop it comes from, but the application draws only its own single window: no desktop backdrop, shelf, front panel, dock, icon catalogue or taskbar, and no menu bar, because its commands are toolbar buttons.
- Raised surfaces carry a light edge along their top and left and a shadow along their bottom and right, and pressed and recessed surfaces carry them the other way round, with the edge width of measurements.edge unless the theme says otherwise. Where the two edges meet they are cut diagonally. Every control carries an outline of the width of measurements.line, unless the theme says otherwise.

## Palette Roles

- panel fills the ordinary surfaces: the window and dialog bodies, the toolbar, the column header bars, cards, notices, menus and the title bar of the window when it is not active, unless the theme says otherwise.
- lightEdge is the top and left edge of a raised surface, and the bottom and right edge of a pressed one.
- darkEdge is the bottom and right edge of a raised surface, and the top and left edge of a pressed and recessed one.
- outline is the line around buttons, option menus, cards, notices, text fields, lists, scroll bar thumbs and the frame of a dialog, where the theme has one.
- field fills text fields, and list fills the lists of cards.
- button fills push buttons, option menus and the thumbs and arrows of scroll bars, and trough the space they move in.
- active is the colour of the title bar of the active window and dialog where the titleBar of the theme uses it, and of the keyboard focus outline, the hover outline and the drag indicators of the board.
- ink is the colour of text, of the arrows and glyphs of the controls, of the title of an inactive title bar and of the overdue bar of an overdue card. label is the colour of the names of fields and columns.
- selection fills a selected row and a card that is being dragged, and selectedInk is the colour of the text on it.
- faint is the colour of disabled labels and of the hints of empty text fields.
- Light text is white. It stands on the title bar of the active window where the titleBar of the theme says light text. The text on the ink colour of the overdue bar and its Overdue tag is white where ink is a dark colour and the panel colour where ink is a light one, in either appearance.

## Frame

- The window has no native decorations: the desktop adds no title bar, tab or border to it, also on a desktop that adds them when an application leaves it the choice. The application draws no border either, so the title bar, the toolbar and the content reach the edges of the window. The window is moved by its title bar and resized at its edges.
- The title bar is a bar across the top of the window. Where its title stands and in which type, which buttons it has and at which side, and how it and they are drawn follow the desktop that the theme comes from. Each theme describes this under titleBar.
- The buttons of a title bar are among minimise, maximise, close and a menu box. A click on the menu box opens the window menu and a double click on it closes the window. The maximise button shows another sign while the window is maximised, where the desktop has one.
- The window menu offers Minimise, Maximise or Restore, and Close. It opens below the title bar, also with a click of the secondary button on the title bar in every theme, so that every command can be reached where the title bar has no button for it. Escape or a press elsewhere closes it.
- A double click on the title bar maximises or restores the window.
- When the window is not focused, or while a dialog is open over it, its title bar is the inactive one. It has its title in ink on the panel colour, unless the theme says otherwise.
- A dialog is enclosed by a frame of the outline colour, inside which the frame is as wide as measurements.edge and lit along its top and left and shadowed along its bottom and right. Where the windows of the desktop have borders in the colour of their title bar, so has this frame: in Windows 3.1, Windows Longhorn, IRIX, CDE, Rhapsody, Windows XP, KDE 2 and GNOME Bluecurve. In OS/2 Presentation Manager the frame of the active window and of the dialog is a flat yellow line. It has the same title bar as the window, with its own title and without any buttons, and it is the active window while it is open.
- The toolbar is a bar of the panel colour across the top of the content, closed along its bottom by a groove of the thickness of measurements.groove that separates it from the content below, or by a single line in the outline colour in a theme that divides its window by plain lines.

## Controls

- Push buttons, option menus, radio buttons, text fields, lists, column headers, menus and scroll bars differ from theme to theme in shape, shading and behaviour, not only in colour. Each theme describes its own under buttons, fields and scrollBars.
- The label of a push button is centred. The default button of a dialog is marked in the way of the theme.
- An option menu shows the current value and, at its right, the sign of the theme for a list. Its list opens below it as a raised face, on which the chosen row has the selected look, or stands out in the way of the theme. The window menu looks the same, and there the row under the pointer stands out.
- A radio button has its label beside it and a mark at its centre when it is on.
- A card that is being dragged takes the colours of a selected row.
- A scroll bar has a trough, a thumb and two arrow buttons. A click on an arrow scrolls a little and holding it goes on scrolling, a click on the trough scrolls by what is shown, and the thumb can be dragged. Where the arrows and the bar itself stand, and what is left of them when there is nothing to scroll, follows the theme. The length of the thumb tells how much is shown, unless the theme has thumbs of one size.
- The control under the pointer takes its outline in the active colour, unless the theme says otherwise.
- Keyboard focus on a button, an option menu, a row or a card is an outline of the width of measurements.line just inside its outline, in the active colour, and in the selectedInk colour on a selected row, so focus stays visible on top of a selection. The theme may mark it in another way. A text field with the focus shows its text cursor, and a further mark where the theme has one.
- A disabled control keeps its shape, with its label in the faint colour. It shows no hover outline.

## Typography Rules

- All text is set in the one clean screen font that the theme names, sans-serif unless the theme names a fixed-width font. The body size is the ordinary text of the window, its buttons, lists and text fields; the meta size is the small text of card descriptions, due dates, counts and notices.
- Bold is used on the column header names, for the card title and for the due date of an overdue card. Where the theme says so, other text is bold as well.

## Palette

```
panel: #ECE9D8
lightEdge: #FFFFFF
darkEdge: #ACA899
outline: #003C74
field: #FFFFFF
active: #316AC5
ink: #000000
label: #000000
button: #F4F2E8
list: #FFFFFF
trough: #DCE4F5
selection: #316AC5
selectedInk: #FFFFFF
faint: #7F7F7F
```

## Dark Palette

```
panel: #2F2D28
lightEdge: #5E5B52
darkEdge: #161510
outline: #8FA8CC
field: #1E1D1A
active: #4C82D8
ink: #EAE7DC
label: #EAE7DC
button: #3B3832
list: #1E1D1A
trough: #232833
selection: #2E63B8
selectedInk: #FFFFFF
faint: #8E8B82
```

## Typography

```
font: Tahoma, with Trebuchet MS, Helvetica, Nimbus Sans, Arial and the system sans-serif as fallbacks
bodySize: 12
metaSize: 11
```

## Measurements

```
edge: 1
line: 1
corner: 0
groove: 2
windowPadding: 10
columnGap: 8
cardGap: 6
cardPadding: 10
scrollbarWidth: 16
```

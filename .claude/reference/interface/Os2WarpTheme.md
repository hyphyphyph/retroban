# Os 2 Warp Theme

## Description

OS/2 Warp and its Workplace Shell: light grey panels, thin bevels, a deep blue-violet title bar, white fields and dark blue names.

## Name

OS/2 Warp

## Look

- Panels are light grey with square corners, white along the top and left of a raised part and the darkEdge colour along its bottom and right. Cards and menus have no outline.
- The names of fields and columns are dark blue. All other text is black.

## Title Bar

- The bar has the panel colour, and the title stands in a sunken strip of the active colour between the buttons, at its left in bold white text. The strip has the panel colour when the window is not active.
- At its left is the small icon of the application, which is the menu box. At its right are close with a cross in a box, minimise with a small square and maximise with a large one, which holds a small one while the window is maximised. They are flat signs engraved in the bar.

## Buttons

- Push buttons are set into a thin sunken rim. Inside it they have a bevel of two pixels, which turns over while the button is pressed.
- The default button has a black outline of two pixels in place of the rim. Keyboard focus is a dotted box inside the button.
- An option menu is a white field showing the value, with a raised arrow button set into its right.
- Radio buttons are round holes in the panel, lit at their lower right.

## Fields

- Text fields and lists are white and sunken by two lines, of which the inner one is black along the top and left. A selected row is grey with white text.
- A column header is a thin raised bar in the panel colour with its name in dark blue.

## Scroll Bars

- The bar stands inside the list, in a light trough with a faint pattern. Its arrows are raised buttons with a thin angle, and its thumb is raised and has five short black lines at its middle. The thumb is gone when there is nothing to scroll.

## Dark

- Panels are charcoal and the names of fields and columns are light blue. Raised parts keep the lightEdge colour along their top and left and the darkEdge colour along their bottom and right.
- The title strip of the active window keeps its deep blue-violet, and the application icon and engraved signs of the title bar use the light ink colour.
- Text fields, lists and the field of an option menu have a dark fill. A selected row is a lighter grey with white text.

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
panel: #CFCFCF
lightEdge: #FFFFFF
darkEdge: #828282
outline: #000000
field: #FFFFFF
active: #2800AA
ink: #000000
label: #0000AA
button: #CFCFCF
list: #FFFFFF
trough: #CFCFCF
selection: #828282
selectedInk: #FFFFFF
faint: #828282
```

## Dark Palette

```
panel: #2D2D30
lightEdge: #6A6A70
darkEdge: #151517
outline: #9C9CA2
field: #1D1D1F
active: #3A2BC4
ink: #E4E4E8
label: #8FA8FF
button: #2D2D30
list: #1E1E20
trough: #26262A
selection: #5A5A62
selectedInk: #FFFFFF
faint: #87878D
```

## Typography

```
font: WarpSans, with Helvetica, Nimbus Sans, Arial and the system sans-serif as fallbacks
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
cardPadding: 8
scrollbarWidth: 16
```

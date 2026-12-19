# Theme Mode

## Description

The choice of the visual theme and its appearance: the themes the application offers, whether each is shown in its light or dark appearance, which theme and appearance are active, and how the choice is kept for the next run.

## Choices

- The application offers eighteen themes: [QnxPhotonTheme](./QnxPhotonTheme.md#qnx-photon-theme), [IrixTheme](./IrixTheme.md#irix-theme), [CdeTheme](./CdeTheme.md#cde-theme), [NextStepTheme](./NextStepTheme.md#next-step-theme), [Os2WarpTheme](./Os2WarpTheme.md#os-2-warp-theme), [Windows3Theme](./Windows3Theme.md#windows-3-theme), [WindowsLonghornTheme](./WindowsLonghornTheme.md#windows-longhorn-theme), [RhapsodyTheme](./RhapsodyTheme.md#rhapsody-theme), [System7Theme](./System7Theme.md#system-7-theme), [BeOsTheme](./BeOsTheme.md#be-os-theme), [MacSystem1Theme](./MacSystem1Theme.md#mac-system-1-theme), [Windows2000Theme](./Windows2000Theme.md#windows-2000-theme), [MacPlatinumTheme](./MacPlatinumTheme.md#mac-platinum-theme), [AmigaWorkbench1Theme](./AmigaWorkbench1Theme.md#amiga-workbench-1-theme), [Kde2Theme](./Kde2Theme.md#kde-2-theme), [GnomeBluecurveTheme](./GnomeBluecurveTheme.md#gnome-bluecurve-theme), [WindowsXpTheme](./WindowsXpTheme.md#windows-xp-theme) and [Os2PresentationManagerTheme](./Os2PresentationManagerTheme.md#os-2-presentation-manager-theme). Each is shown by the name its theme gives.
- Every theme has two appearances, Light and Dark, and each gives the colours of the palette and darkPalette of that theme.
- A start with no stored choice uses [QnxPhotonTheme](./QnxPhotonTheme.md#qnx-photon-theme) in the light appearance.

## Behaviour

- Choosing a theme applies it at once to the whole window, its dialogs and its controls, keeping the active appearance. Choosing Light or Dark applies that appearance at once to the whole window, its dialogs and its controls, keeping the active theme. Neither changes anything on the board, adds an undo step or saves a board file. The scroll position of each column stays as it is, and focus stays where it is, so a control that had focus keeps its focus in the new theme or appearance.
- The theme and the appearance belong to the application, not to a project, so switching to another project keeps both.

## Stored

- The stored choice of [AppFiles](../AppFiles.md#app-files) is one JSON object with the fields theme and appearance, whose values are qnxphoton, irix, cde, nextstep, os2warp, windows3, windowslonghorn, rhapsody, system7, beos, macsystem1, windows2000, macplatinum, amigaworkbench1, kde2, gnomebluecurve, windowsxp or os2pm for theme and light or dark for appearance.
- A file that holds only theme is read with the light appearance. A missing file, a file that cannot be read, a theme value other than the eighteen and an appearance value other than light or dark start the application in the default theme in the light appearance. A damaged theme file is not copied and not reported, because it holds no board data.
- When the file cannot be written, the chosen theme and appearance still apply for the rest of the run and no notice is shown.

## Tests

- Loading a missing theme file gives the default theme and the light appearance, and loading a file with each of the eighteen theme values gives that theme.
- A file that holds only a theme gives the light appearance.
- Loading a file with light and with dark gives that appearance.
- An unknown value or unreadable content gives the default theme and the light appearance.
- A pick writes both values, and loading that file gives the picked theme and appearance.

# Filename display

For an isolated interactive demo using the locally built binary, run:

```powershell
pwsh ./scripts/test-filename-display.ps1
```

Use `-MaxLines 6` to try more rows, or `-Mode truncate` to compare single-row
display. Each run creates its own configuration, sample files, state, and cache
under `tmp/yazi-filename-demo/`. It uses the built-in theme and keymap, leaving
your normal Yazi configuration untouched. Press `q` to exit; the sample files and
logs are retained for inspection and can be removed afterward.

Add `-Striped` to try alternating gray entry backgrounds with either filename
display mode. It only changes the generated demo theme.

To wrap long filenames in the parent, current, and directory preview panels, add
the following to `yazi.toml`:

```toml
[mgr]
filename_display = "wrap"
filename_max_lines = 2
```

Short names keep one row. Long names continue on the next row, aligned with the
start of the filename. The final row is truncated when the configured limit is
reached; the existing filename extension ellipsis policy is preserved. Icons and
right-aligned linemode information appear on the first row only.

In wrap mode, hovered entries use plain padding instead of the theme's rounded
end caps, giving every row a consistent rectangular highlight. This also applies
to short names in all three file panels. Truncate mode retains the configured
indicator padding.

Right-aligned file metadata can use a separate optional style in `theme.toml`:

```toml
[mgr]
linemode = { fg = "#8a8a8a" }
```

The demo enables this soft gray. Omitting the style preserves existing theme
behavior. Configured colors are applied as visible foreground/background colors,
including when the hovered filename uses reverse highlighting. Setting only
`fg` leaves the selected row's existing background intact. Indicator padding
retains its own styling.

Alternating file entry backgrounds are an optional addition in `theme.toml`:

```toml
[mgr]
stripe = { bg = "#303030" }
```

Omitting `stripe` disables the feature and keeps the existing rendering path.
TOML has no `null` value; remove the field to disable it. The example uses a subtle
gray for dark terminals; choose a lighter gray such as `#eeeeee` for light themes.
The second, fourth, and subsequent even entries in the sorted or filtered
directory receive the style across the panel width. Scrolling retains the entry
parity. Every continuation row of a wrapped entry uses the same background,
including rows clipped at the panel edge. The parent, current, and directory
preview panels share this behavior. Hovered entries retain their existing
highlight. File-specific colors and metadata styles render above the stripe.

`filename_display` defaults to `"truncate"`, which retains the original single-row
rendering and scrolling. `filename_max_lines` defaults to `2` and must be a positive
integer up to `255`. Existing configurations need no migration.

The built-in components share `FileList` for entry measurement and rendering.
The core folder viewport stores the resulting file-to-row mapping, so clicks on
continuation rows, selection markers, page movement, and hovered popup positions
use the same layout. Width changes remeasure nearby entries around the hovered
file; work is bounded by the panel height rather than the directory size.

Plugins that replace the built-in file list components can use `FileList` to
participate in this layout. Existing overrides that implement their own rendering
must also supply compatible measurement and row mappings to support wrapping.

`folder:layout({ area = rect, offset = optional_start, anchor = true }, measure)`
accepts a callback that returns the actual height of a file's rendered entry.
It returns visible rows (`index`, `y`, `height`) and the resolved offset. File
indices and row positions in that result are one-based; offsets and cursors are
zero-based, matching the existing folder API. `anchor = false` allows directory
previews to scroll independently of the hovered file.

`folder:at_row(y)` accepts a zero-based screen row and returns its file.
`folder:row(file.idx)` returns the one-based row position and visible height.
`folder:step(cursor, rows, measure)` moves a zero-based cursor by a signed number
of screen rows. Cached layouts are invalidated when the file revision changes.

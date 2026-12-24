# YOLO Layer

YOLO Layer is the personal preference layer for YOLO Desktop. It is intentionally
kept outside WinRust's source tree so a WinRust update does not require merging
personal UI choices into upstream files.

## Boundary

WinRust owns the stable shell and public extension points. Core crash fixes,
media-session selection, tray ownership, fullscreen handling, and performance
changes belong in small upstream PRs. YOLO Layer owns per-user choices such as
lyrics lookup, player allow-lists, tray favorites, Chrome profile labels, glass
strength, spacing, animation speed, and the preferred dock layout.

The layer must communicate through documented inputs only.

- `%LOCALAPPDATA%\YoloDesktop\WinRust\profile.ini` stores personal values.
- `%LOCALAPPDATA%\WinRust\mods\` stores upstream Rhai mods when the installed
  WinRust build provides the mod runner.
- `%LOCALAPPDATA%\WinRust\widgets.txt` is the upstream widget boundary for
  read-only status pills.

The layer never edits a checked-out WinRust source file at runtime, never writes
into the upstream installation directory, and can be disabled by removing its
marker file. If a bridge is unavailable, the stable upstream UI remains usable.

## Migration order

1. Rebase a clean WinRust `main` checkout.
2. Apply only a small, reviewed bridge patch where the upstream extension point
   is insufficient.
3. Install YOLO Layer and copy only public default files.
4. Keep user data, lyrics, tray lists, and display coordinates in the user's
   profile directory.
5. Test the clean shell and the layer independently before packaging.

Do not move a bug fix into this layer just because it is easier. Anything that
protects every WinRust user belongs upstream.

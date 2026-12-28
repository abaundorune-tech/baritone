# Offline route-preview executable

Added 2026-12-28 to the LGPL Rust component. Independent executable with a
small data-only interface for a separate local map viewer; no game world,
multiplayer, input injection, or other game control.

Read standard input (ASCII rectangle, max 128×128, 20 KB); . is walkable,
# blocked, exactly one S and G. The program prints one JSON result on stdout.
All coordinates are zero-based indices in this fictional/local floor plan.
No world coordinates, commands, file paths, or executable text accepted.
Schema 1: status ok, no_route, budget; map width/height, array of points
(always empty on non-success), length and expanded count only on success.
Invalid input exits 2 without a stdout result. No automatic retries.

`cargo test --locked --offline`
`cargo build --locked --offline --bin route-preview`

This executable remains a separate LGPL-3.0-or-later program. See
PORT-NOTICE.md and both COPYING files. No APK distribution.

# Simple Zoom for Pojarush 26.3

A small client-side camera zoom mod.

## Controls
- Hold **V** to zoom in (default 4x); release to return to normal.
- Scroll while holding Z to zoom from 1.25x to 10x.
- On touch devices, use the in-game chat command `/zoom` to toggle zoom.
- Commands: `/zoom on`, `/zoom off`, `/zoom 2`, `/zoom 4`, `/zoom 6`, `/zoom 8`, `/zoom 10`.

## Compatibility
- Minecraft 26.3
- Pojarush Horizon mod API 0.1
- Uses only `input.register-key`, `input.poll`, `input.claim-wheel`, and `render.set-zoom`, which are API level 0 in the checked SDK API table.
- No API 18/19 hand-rendering calls.

## Build
GitHub Actions produces a `.hmod` artifact named `simple-zoom-hmod`.

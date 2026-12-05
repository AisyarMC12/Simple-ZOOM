# Animation implementation plan

## Compatibility target

- Minecraft: 26.3
- Horizon API: 0.1 (legacy runtime line)
- The user confirmed PR FPS 1.1.10 still runs in their Pojarush installation.
- The exact Pojarush/Horizon build and matching API 0.1 SDK/toolchain are not yet identified.

## Build gate

The current official Horizon documentation describes API 0.2 as the current mod manifest line. The old API 0.1 catalogue is archived and non-installable through the current registry. API 0.1 and API 0.2 must not be treated as interchangeable.

Do not use the latest `cargo horizon-mod` to generate an API 0.2 project and then relabel it as API 0.1. Do not fabricate a `.hmod` or a `mod.wasm`. The GitHub Actions workflow intentionally stops until a verified legacy API 0.1 builder and SDK are pinned.

## Development order

1. Record the exact Pojarush/Horizon build that runs PR FPS 1.1.10.
2. Identify and pin the matching API 0.1 SDK/toolchain.
3. Build and validate a minimal independent API 0.1 `.hmod`.
4. Add first-person hand/item animation using only verified API 0.1 hooks.
5. Test in the target Pojarush instance.
6. Investigate the supported route for third-person body animation.
7. Add camera motion after the hand and player-render paths are stable.

## Independence

Do not copy proprietary code, assets, or implementation from PR FPS, Punchy!, or Punchy! Moves. Use the PR FPS package only as a compatibility reference.

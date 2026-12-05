# Animation implementation plan

## Verified Horizon rendering hooks

The current Horizon mod API documents these client-side hooks:

- `render_hand`: runs before each first-person hand is drawn. Its `HandRender` exposes mutable translation, rotation and scale, plus swing/equip progress. This is the first implementation target.
- `render_arm`: runs before the local first-person arm is drawn in the empty-hand/map cases.
- `render_player_pre` / `render_player_post`: run around third-person player rendering. The pre hook can hide named model parts; the post hook exposes already-posed parts as read-only and allows extra geometry to be drawn.
- `camera_pose`: can change the rendered camera position and angles for the current frame.

## Important limitation

The documented player render hooks do not provide writable transforms for vanilla player-model bones. They expose posed parts read-only and allow hiding parts or drawing additional geometry. Therefore, a full Punchy Moves-style body/bone animation may require a supported native mixin or a future writable model-pose API. We must verify that route before promising full body animation.

## Development order

1. Build a minimal API-compatible mod using the official Horizon template and pinned SDK.
2. Add a configurable first-person hand pose using `render_hand`.
3. Test in the target Pojarush/Horizon instance.
4. Investigate a safe, version-pinned native route for third-person body animation.
5. Add camera motion only after the hand and player-render paths are stable.

## Build and compatibility rules

- Do not hand-write the generated `[wasm]` manifest table or a fake `mod.wasm`.
- Use `cargo horizon-mod` to create, check and package the mod.
- Pin the exact Horizon build/SDK used for compilation.
- Treat older API 0.1 / legacy WebAssembly packages as references only until tested against the target launcher.
- Keep the implementation independent; do not copy proprietary Punchy or PR FPS code/assets.

# Punchy Horizon 26.3

An independent Horizon mod project exploring first-person hand animation and player/camera presentation.

## Target
- Minecraft: 26.3
- Current documented Horizon mod API: 0.2
- Package: `.hmod`
- Code: Rust using `horizon-mod-api` (`mod_api`)

The exact Horizon build and SDK must be pinned by the official `cargo horizon-mod` project generator before compiling.

## Development status
- [x] Repository scaffold and source checks
- [x] Research current documented rendering hooks
- [ ] Generate project from the official Horizon template and pin the target SDK
- [ ] Implement first-person hand animation
- [ ] Test the mod in the target Pojarush instance
- [ ] Verify a supported native route for third-person body/bone animation

See [the animation implementation plan](docs/ANIMATION_IMPLEMENTATION_PLAN.md).

## Important
The uploaded PR FPS package is an older technical reference, not source code for this project. Do not assume its API 0.1 / legacy WebAssembly binary will run on the current Horizon runtime.

This is an independent implementation. It does not include copied proprietary code or assets from PR FPS, Punchy!, or Punchy! Moves.


## Build pipeline

GitHub Actions workflow: [Build Punchy Horizon (WebAssembly)](../../actions/workflows/build-mod.yml).
It generates the official Horizon WebAssembly starter project, builds a `.hmod`, validates the package, and uploads it as a workflow artifact. The starter artifact is only a build-pipeline test; it does not yet implement Punchy animations.

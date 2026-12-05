# Punchy Horizon 26.3

An independent Horizon mod project exploring first-person hand animation and player/camera presentation.

## Target
- Minecraft: 26.3
- Horizon code-mod API: 0.1
- Package: `.hmod` (WebAssembly)
- SDK and builder: Pojarush_Test3 repository

The project uses the Pojarush-specific API 0.1 SDK and `cargo-horizon-mod` toolchain rather than the current upstream API 0.2 tool. Pojarush's modding guide distinguishes code mods (API 0.1) from content mods (API 0.2).

## Build
GitHub Actions workflow: [Build Punchy Horizon (Pojarush API 0.1)](../../actions/workflows/build-mod.yml).
It builds, tests and checks the WebAssembly `.hmod`, then uploads it as an artifact.

## Development status
- [x] API 0.1 project scaffold
- [x] Pojarush SDK and build tool wired into GitHub Actions
- [ ] Verify the first build and download artifact
- [ ] Implement first-person hand/item animation
- [ ] Implement body/camera animation using verified API hooks
- [ ] Test in Pojarush 2.0.0

## Independence
This is an independent implementation. The PR FPS 1.1.10 package is only a compatibility reference; no proprietary Punchy, Punchy Moves, or PR FPS code/assets are copied.

# Punchy Horizon 26.3

An independent Horizon mod project exploring first-person hand animation and player/camera presentation.

## Target
- Minecraft: 26.3
- Target Horizon API: 0.1 (legacy runtime compatibility)
- Package: `.hmod`
- Code: independent Rust/WebAssembly implementation; no proprietary Punchy or PR FPS code/assets

The target is based on the user's confirmation that PR FPS 1.1.10, whose manifest declares API 0.1, still runs in their Pojarush installation. The exact Pojarush/Horizon build is not yet recorded, so the legacy SDK/toolchain must be identified before a real mod can be compiled.

## Development status
- [x] Repository scaffold and source checks
- [x] Confirmed target compatibility line: API 0.1
- [ ] Identify the exact Pojarush/Horizon build used by the working PR FPS 1.1.10
- [ ] Pin a verified API 0.1 SDK/toolchain
- [ ] Build and validate the API 0.1 `.hmod`
- [ ] Implement first-person hand animation
- [ ] Verify a supported route for third-person body/bone animation
- [ ] Test in the target Pojarush instance

See [the animation implementation plan](docs/ANIMATION_IMPLEMENTATION_PLAN.md).

## Important compatibility note

The current official Horizon documentation describes the current mod manifest as API 0.2 and says API lines can be incompatible. The old API 0.1 catalogue is archived and non-installable through the current registry. Therefore, the current `cargo horizon-mod` toolchain must not be used to produce an API 0.2 artifact and label it API 0.1.

The GitHub Actions workflow is now a fail-closed compatibility gate. It intentionally stops instead of uploading a misleading or incompatible `.hmod`. Once the exact legacy builder is identified and pinned, the workflow can perform the real build.

This is an independent implementation. The uploaded PR FPS package is used only as a compatibility reference, not as source code.

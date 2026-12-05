# Force Slim Horizon 26.3

A Pojarush code mod for adjusting the size of the local player's first-person arms.

## Target
- Minecraft: 26.3
- Package: `.hmod`
- Manifest API: 0.1
- SDK and builder: Pojarush_Test3

## Features
- Toggle first-person arm resizing
- Adjust first-person arm size from 25% to 100%
- Save settings and restore defaults

## Important compatibility note
The SDK documents `render::set_hand_size` as API level 19. The manifest remains API 0.1, but the runtime must still support the imported API level. Pojarush 2.0.0 compatibility has not yet been verified. This setting changes first-person arms only; it does not force the third-person player model or edit the skin texture.

## Build
GitHub Actions builds and checks the `.hmod` package and uploads it as the `force-slim-hmod` artifact.

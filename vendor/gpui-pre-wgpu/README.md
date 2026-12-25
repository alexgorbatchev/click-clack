# GPUI GPU renderer

This is the Apache-2.0 gpui-pre-wgpu 0.3.10 crate, including the shared GPU texture underlay from [the Android physics lab](https://github.com/alexgorbatchev/gpui-android-game-physics-lab/tree/a62534f81bb0760cdb99e9ba5e07a23889253bdf/vendor/gpui-pre-wgpu). Keep the version in sync with GPUI. The original license and the lab's modification notices are retained.

Click Clack changes one decision in `src/wgpu_context.rs`. The native OpenGL ES backend can lack vertex storage buffers, just like WebGL. Both select the existing texture-based instance data path. The Android playthrough can force that branch with `TEST_GL=true just test-android`.

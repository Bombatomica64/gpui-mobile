# GPUI Mobile

Mobile platform layer for [GPUI](https://github.com/zed-industries/zed) — run Rust UI apps natively on **iOS** and **Android**.

[![Build & Test](https://github.com/longbridge/gpui-mobile/actions/workflows/ci.yml/badge.svg)](https://github.com/longbridge/gpui-mobile/actions/workflows/ci.yml)

## Overview

Implements the `gpui::Platform` trait for mobile targets, following the same architecture as Zed's desktop platform crates.

| Platform | Renderer | Text |
|----------|----------|------|
| **iOS** | Metal via wgpu | CoreText |
| **Android** | Vulkan/GL via wgpu | cosmic-text + swash |

**Highlights:** GPU-accelerated rendering, touch input with momentum scrolling, keyboard support, safe area insets, dark mode, and emoji rendering.

## GPUI dependencies

This branch keeps the package name `gpui-pre-mobile` but uses the official GPUI
crates, as GPUI Kit 1.0 does: `gpui` and `gpui_renderer_wgpu` **0.3.0**.
Both are pinned together so the platform, renderer, and application share the
same GPUI types. The application must patch `gpui` too: the keyboard purpose and
touch fixes are not in the release.

```toml
[dependencies]
gpui = { version = "=0.3.0", default-features = false }
gpui-mobile = { package = "gpui-pre-mobile", git = "https://github.com/Bombatomica64/gpui-mobile", branch = "official-gpui-0.3.0" }

[patch.crates-io]
gpui = { git = "https://github.com/Bombatomica64/gpui-pre", branch = "mobile-lab-official-0.3.0" }
```

`App::open_window` is asynchronous in GPUI 0.3: it returns a task that opens the
window on a later turn of the main thread and cancels it when dropped, so call
`.detach_and_log_err(cx)` on it. Android hosts need no change. iOS hosts that call
`gpui_ios_get_window()` right after `gpui_ios_run_demo()` get null; look the window
up in a block dispatched to the main queue instead. The iOS hosts in `example/`
still look it up at once and are untested on this branch.

The Rust library name remains `gpui_mobile`, including its native library
filenames. Existing `use gpui_mobile::...` imports continue to work. Native app
entry points and build steps are demonstrated in `example/`.

This is an experimental platform release. It does not
complete mobile IME composition, accessibility, or the mobile lifecycle hooks.

Custom Android hosts should extend `dev.gpui.mobile.GpuiInputActivity` instead of
`android.app.NativeActivity` to receive multistage IME composition through a
native `InputConnection`. Include `GpuiInputActivity.java` and retain the usual
`android.app.lib_name` metadata. For GPUI file prompts, also package
`GpuiPathPicker.java` and register its non-exported Activity as shown in the
example manifest. The picker imports documents into app cache before returning
filesystem paths; it does not require broad storage permissions.

## Quick Start

### Prerequisites

- **Rust** 1.75+
- **iOS**: macOS + Xcode 15+, [XcodeGen](https://github.com/yonaskolb/XcodeGen) (`brew install xcodegen`)
- **Android**: Android SDK + NDK r25+, [cargo-ndk](https://github.com/nickelc/cargo-ndk) (`cargo install cargo-ndk`)

### Build & Run

```bash
cd example

# iOS
./build.sh ios --device        # or --simulator
./build.sh ios --device --release

# Android
./build.sh android --device    # or --emulator
./build.sh android --device --release
```

### Manual Build

```bash
# iOS
rustup target add aarch64-apple-ios
cd example && cargo build --target aarch64-apple-ios
cd ios && xcodegen generate --spec project.yml
xcodebuild -project GpuiExample.xcodeproj -scheme GpuiExample build

# Android
rustup target add aarch64-linux-android
cd example
cargo ndk -t arm64-v8a -P 31 -o android/gradle/app/src/main/jniLibs build
cd android/gradle && ./gradlew assembleDebug
```

## Platform Support

| Platform | Status | Min Version | GPU Backend |
|----------|--------|-------------|-------------|
| iOS (device + sim) | ✅ | iOS 13.0+ | Metal |
| Android (arm64) | ✅ | API 26+ | Vulkan (preferred), GL ES 3.0 |
| Android (armv7/x86_64) | ⚠️ Untested | API 26+ | Vulkan / GL ES |

## Rendering views to images

The `offscreen` feature adds `gpui_mobile::offscreen::OffscreenWindow`, a GPUI
window drawn into a texture instead of onto the screen, for turning a view into
an image (a share card, a long screenshot):

```rust
// Open with the view to capture, then render from the same async task
// (`render` drives the window's own frame callbacks, which borrow the `App`).
let window = OffscreenWindow::open(size(px(390.), px(844.)), 3.0, WindowAppearance::Light, cx, |window, cx| {
    cx.new(|cx| MyView::new(window, cx))
}).await?;
window.layout(size(px(390.), px(844.)))?; // lay out without reading pixels back, e.g. to measure content
let image = window.render(size(px(390.), content_height))?; // image::RgbaImage
window.close(cx);
```

Dropping an `OffscreenWindow` without calling `close` (for example when the task
holding it is cancelled) still closes the window, on the next turn of the main
thread's executor. The GPU device and pipelines are kept for later captures;
once the last offscreen window closes, the render target sized to the last
frame and the glyph and image tiles the offscreen windows uploaded are released.

It needs `gpui_renderer_wgpu`'s headless renderer, which upstream only builds for
tests and benchmarks and which picks a Vulkan/GL device that iOS lacks. This
repository vendors `gpui_renderer_wgpu` 0.3.0 with that renderer behind an
`offscreen` feature, a constructor that takes the wgpu instance, and methods
that release its render target and clear its sprite atlas
(`vendor/gpui_renderer_wgpu`). An application enabling `offscreen` must patch it the
same way:

```toml
[patch.crates-io]
gpui_renderer_wgpu = { git = "https://github.com/Bombatomica64/gpui-mobile", branch = "official-gpui-0.3.0" }
```

## Screenshots

Running on a Motorola Edge 50 Pro (Android, Vulkan):

| Home | Counter | Settings | About |
|------|---------|----------|-------|
| ![Home](screenshots/home.png) | ![Counter](screenshots/counter.png) | ![Settings](screenshots/settings.png) | ![About](screenshots/about.png) |

A demo video is available at [`screenshots/demo.mp4`](screenshots/demo.mp4).

## Example App

The example app includes screens for Home, Counter, About, Settings, Components (Apple Glass + Material Design), Animations, and Shaders.

## Contributing

1. Fork & create a feature branch
2. Ensure all targets compile:
   ```bash
   cargo check
   cargo check --target aarch64-apple-ios
   cargo check --target aarch64-linux-android
   cargo test
   cargo fmt --all
   ```
3. Open a Pull Request

## License

Licensed under any one of:

- [GPL-3.0-or-later](LICENSE-GPL)
- [AGPL-3.0-or-later](LICENSE-AGPL)
- [Apache-2.0](LICENSE-APACHE)

## Acknowledgements

[Zed Industries](https://github.com/zed-industries/zed) (GPUI framework) · [wgpu](https://wgpu.rs/) · [cosmic-text](https://github.com/pop-os/cosmic-text) · [swash](https://github.com/dfrg/swash) · [Google Noto Fonts](https://github.com/googlefonts/noto-emoji)

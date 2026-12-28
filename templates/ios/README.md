# {{project-name}}

iOS mirui application using the `{{backend}}` rendering path. The Xcode target builds the Rust static library before linking the native application host.

## Run

Install the Rust targets, open the generated Xcode project, select an iOS Simulator or device, and run the application:

```bash
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
open ios/{{project-name}}.xcodeproj
```

For a physical device, select a signing team in the target's Signing & Capabilities settings and use a unique bundle identifier. Keep signing credentials outside the generated project.

Xcode Debug builds use Cargo's `dev` profile; Release builds use `release`. The Rust build and native linker share the project's `target` directory, independently of an inherited `CARGO_TARGET_DIR`.

The `wgpu` selection renders mirui commands directly with WGPU. The `sw` selection rasterizes into a retained RGBA framebuffer and uploads dirty regions through WGPU for presentation.

The application supports iPhone and iPad portrait and landscape configurations. Its mirui `App`, ECS world, and reactive state survive normal suspend/resume while the drawable surface is recreated. Focused text inputs open the native software keyboard, and native memory warnings release reconstructible caches without discarding application state.

`software_mobile_host` uses native device density within a 32 MiB CPU framebuffer budget (`SoftwareUploadSurface::builder` can customize presentation policy or budget if constructing `MobileHost::new` manually). The `sw` path configures `.affine()` on `AppBuilder` so 3D projection tables are omitted until you opt in with `.projective()`, and release builds set `panic = "abort"` for smaller static FFI archives.

The renderer uses the full iOS drawable. The generated root applies logical safe-area insets around the Dynamic Island, home indicator, and system bars while allowing edge-to-edge backgrounds through `ignore_safe_area()`.

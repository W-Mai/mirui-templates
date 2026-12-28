# {{project-name}}

A mirui desktop application using the selected `{{backend}}` renderer.

## Run

```bash
cargo run
```

The `wgpu` option renders through a native GPU surface. The `softbuffer` option uses a zero-C-dependency CPU software renderer (`winit` + `softbuffer`, or `IOSurface` + `CALayer` on macOS). The `sdl` option uses the software renderer and builds SDL2 from source with static linking (requiring a C compiler and CMake, with no manually installed SDL2 library or `LIBRARY_PATH` setting). All outputs are platform-specific and may still depend on operating-system libraries.

## Layout

- `src/main.rs` constructs the selected surface and runs the application.
- `src/ui.rs` contains the shared interactive UI.
- `Cargo.toml` enables only the selected mirui backend.
{% if dynamic-modules %}
- `modules/panel.rs` is a hot-reloadable dynamic module with pre-compiled `modules/panel.mirx` and `modules/panel.bind.rs`.

## Dynamic Module Hot-Reload

The included module installs a stylesheet and animates a responsive counter panel. After editing `modules/panel.rs`, regenerate the bundle while the app runs.

```bash
cargo install mircc
mircc modules/panel.rs
```
{% endif %}

Renderer selection happens at generation time. To change it later, update the mirui feature and surface construction in `Cargo.toml` and `src/main.rs`.

## References

- [mirui quickstart](https://github.com/W-Mai/mirui/blob/main/docs/quickstart.md)
- [mirui gallery examples](https://github.com/W-Mai/mirui/tree/main/gallery/examples)

## License

MIT — replace as needed.

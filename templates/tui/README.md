# {{project-name}}

A [mirui](https://github.com/W-Mai/mirui) terminal application powered by `CrosstermSurface` (`features = ["crossterm"]`) and cell-native `ui!` composition.

## Run

```bash
cargo run
```

Press `Tab` or arrow keys to move focus, drag or click controls with the mouse, edit Rust code live in the right-hand `CodeEditor` pane, use `Ctrl+T` / `Ctrl+W` / `Ctrl+E` for shortcuts shown in the bottom `HelpBar`, and press `Ctrl+Q` or `Ctrl+C` to exit cleanly with automatic terminal restoration.

## Test headlessly

```bash
cargo test
```

The unit tests run the full TUI layout, `CodeEditor`, and `KeymapPlugin` shortcut handling against `MemoryTuiSurface` with zero PTY requirement.

## Layout

- `src/main.rs` opens `CrosstermSurface` (with automatic color detection, `HalfBlock` subcell graphics, Kitty keyboard negotiation, mouse support, and `Ctrl+C` quit) and drives `App::try_step()`.
- `src/ui.rs` defines the `TuiState` model, `KeyboardFocusPlugin` + `KeymapPlugin`, resizable `SplitPane`, controls dashboard, `CodeEditor`, and `HelpBar`.
- `Cargo.toml` enables `mirui` with `default-features = false, features = ["crossterm"]` (zero GPU or C library dependencies).

## References

- [mirui TUI backend guide](https://mirui.rs/docs/tui-backend.html)
- [mirui text editing & CodeEditor](https://mirui.rs/docs/text-editing.html)

## License

MIT — replace as needed.

# {{project-name}}

A [mirui](https://github.com/W-Mai/mirui) application targeting ESP32-C3 with an SPI display on the `esp-hal` 1.3 stack, pre-tuned according to the [ESP32-C3 tuning guide](https://mirui.rs/docs/tuning/esp32/esp32-c3.html).

## Status

This template provides the mirui application skeleton with a zero-heap static `#[repr(C, align(32))]` BSS framebuffer and a stub flush closure. Copy the board integration from [`mirui-examples`](https://github.com/W-Mai/mirui-examples/tree/main/examples/esp32c3-animation), adjust its SPI, panel, and DMA wiring, and call it from `main`.

`cargo build --release` succeeds with the stub and verifies the mirui prelude, `App`, `ui!`, `FramebufSurface::from_buffer`, `SwQuality::CRISP`, `TextEngine::SIMPLE`, and the IRAM `.rwtext` linker hook.

## Tuning defaults

- **CPU clock**: `esp_hal::Config::default().with_cpu_clock(CpuClock::max())` runs the RISC-V core at full 160 MHz.
- **Zero-heap static framebuffer**: `FRAMEBUFFER` lives in 32-byte-aligned static BSS (`160×80×2 = 25.6 KiB`) passed directly to `FramebufSurface::from_buffer(..., ColorFormat::RGB565Swapped, ...)` for zero-swap SPI DMA output.
- **IRAM hot-code placement**: `rwtext_hook.x` + `build.rs` + `ESP_HAL_CONFIG_USE_RWTEXT_LD_HOOK = "true"` place the hottest ~15–25 KiB of mirui pixel, binary glyph, rect fill, and flex layout routines in zero-wait SRAM while leaving SRAM headroom for stack, heap, and wireless stacks.
- **Embedded budgets & DCE**: `AppConfig::mcu_standard()`, `SwQuality::CRISP`, `TextEngine::SIMPLE`, `log-max-level-off`, `opt-level = "s"`, `lto = "fat"`, `panic = "abort"`, and `strip = "debuginfo"`. (Remove `.text_engine(TextEngine::SIMPLE)` if your firmware needs full Unicode bidi or complex script shaping.)

## Build

```bash
cargo build --release
```

The output binary lands at `target/riscv32imc-unknown-none-elf/release/{{project-name}}`.

{% if dynamic-modules %}
## Dynamic modules

The firmware embeds `modules/panel.mirx` and installs its stylesheet, `PaintOnly` custom view, and animation system at startup. Connect board input to use the counter buttons. After editing `modules/panel.rs`, regenerate the bundle, build, and flash the firmware.

```bash
cargo install mircc
mircc modules/panel.rs
cargo build --release
```
{% endif %}

## Flash

```bash
cargo install espflash
espflash flash --monitor --flash-mode qio --flash-freq 80mhz target/riscv32imc-unknown-none-elf/release/{{project-name}}
```

With the runner configured in `.cargo/config.toml`, `cargo run --release` builds and flashes the firmware in QIO 80 MHz mode.

## Add a real SPI panel

1. Copy `mirui-examples/examples/esp32c3-animation/src/board.rs` into this project's `src/`.
2. Adjust the pin assignments in `board.rs` to match the board wiring.
3. Replace the stub closure inside `FramebufSurface::from_buffer` with the panel flush callback.
4. Match `ColorFormat` to the panel byte order; ST7735 and ST7789 panels driven from a little-endian MCU commonly use `RGB565Swapped`.

## Pinned dependency versions

- `mirui` requires `{{mirui-version}}` from the published crate (`default-features = false`, `log-max-level-off`)
- `esp-hal = "1.3"`
- `esp-alloc = "0.12"`
- `esp-bootloader-esp-idf = "0.7"`
- `esp-println = "0.14"`
- `critical-section = "1.2"`

## Optional features

| Feature | Effect |
|---------|--------|
| `quad-aa` | Enables antialiasing for transformed quads at additional CPU cost |
| `perf` | Enables mirui frame timing resources |

Both features are disabled by default. Build with `cargo build --release --features quad-aa` when edge quality is more important than the smallest firmware path.

## License

MIT — replace with your own as needed.

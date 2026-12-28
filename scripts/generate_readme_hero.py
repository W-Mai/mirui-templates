#!/usr/bin/env python3
"""Render the starter UI across desktop, mobile, and ESP32-C3 viewports and
embed the live PNG snapshots into assets/readme-hero-{dark,light}.svg.
"""

from __future__ import annotations

import argparse
import base64
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import zlib

from materialize_templates import STANDALONE_FONTS_HELPER, atomic_write, render

ROOT = Path(__file__).resolve().parents[1]
COMPONENTS = ROOT / "components"
ASSETS = ROOT / "assets"
SCRIPTS = ROOT / "scripts"
TEMPLATES = ROOT / "templates"

CARGO_TOML_TEMPLATE = """[package]
name = "mirui-hero-renderer"
version = "0.1.0"
edition = "2024"

[dependencies]
mirui = { {MIRUI_DEP}, features = ["std", "quad-aa"] }
"""

MAIN_RS = r"""mod template_app {
    include!("ui.rs");
}

use std::env;
use std::fs;
use std::path::PathBuf;

use mirui::prelude::*;
use mirui::surface::FramebufferAccess;
use mirui::surface::framebuf::FramebufSurface;

fn render_frame(
    out_dir: &PathBuf,
    name: &str,
    logical_w: u16,
    logical_h: u16,
    scale: u16,
    use_ui_font: bool,
    dark: bool,
) {
    let phys_w = logical_w * scale;
    let phys_h = logical_h * scale;
    let surface = FramebufSurface::builder(phys_w, phys_h, |_, _| {})
        .scale(Fixed::from_int(scale as i32))
        .build();
    let mut app = if use_ui_font {
        App::builder(surface)
            .fonts(template_app::fonts())
            .theme(template_app::theme(dark))
            .build()
    } else {
        App::builder(surface)
            .theme(template_app::theme(dark))
            .build()
    };
    let root = app.spawn_root().id();
    app.compose(root, template_app::build_ui());
    app.render().expect("render hero frame");

    let fb = app.backend.framebuffer();
    let pixels = fb.read_pixels().expect("read rendered framebuffer");
    let raw = pixels.bytes();
    assert_eq!(
        raw.len(),
        phys_w as usize * phys_h as usize * 4,
        "unexpected framebuffer size for {name}"
    );
    fs::write(out_dir.join(format!("{name}.rgba")), raw).expect("write rgba frame");
}

fn main() {
    let out_dir = PathBuf::from(
        env::args()
            .nth(1)
            .expect("usage: mirui-hero-renderer <out-dir>"),
    );
    fs::create_dir_all(&out_dir).expect("create output directory");

    for (theme_name, dark) in [("dark", true), ("light", false)] {
        render_frame(&out_dir, &format!("desktop-{theme_name}"), 480, 320, 2, true, dark);
        render_frame(&out_dir, &format!("mobile-{theme_name}"), 195, 312, 2, true, dark);
        render_frame(&out_dir, &format!("embedded-{theme_name}"), 160, 80, 1, false, dark);
    }
}
"""


def default_mirui_version() -> str:
    text = (TEMPLATES / "desktop" / "cargo-generate.toml").read_text(encoding="utf-8")
    match = re.search(
        r'(?ms)^\[placeholders\.mirui-version\].*?^default\s*=\s*"([^"]+)"', text
    )
    if not match:
        raise RuntimeError("could not determine default mirui-version")
    return match.group(1)


def png_chunk(kind: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(kind + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", crc)


def encode_rgba_png(width: int, height: int, rgba: bytes) -> bytes:
    stride = width * 4
    if len(rgba) != stride * height:
        raise ValueError(f"RGBA length mismatch: {len(rgba)} != {stride * height}")
    # Filter type 1 (Sub) compresses flat UI panels and antialiased strokes cleanly.
    rows = bytearray()
    for y in range(height):
        row = rgba[y * stride : (y + 1) * stride]
        rows.append(1)
        rows.extend(row[:4])
        for i in range(4, stride):
            rows.append((row[i] - row[i - 4]) & 0xFF)
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(rows), level=9)
    return (
        b"\x89PNG\r\n\x1a\n"
        + png_chunk(b"IHDR", ihdr)
        + png_chunk(b"IDAT", idat)
        + png_chunk(b"IEND", b"")
    )


def render_svgs(
    mirui_path: Path | None,
    out_png_dir: Path | None,
    run_tests: bool,
) -> dict[Path, bytes]:
    if mirui_path is not None:
        mirui_dep = f'path = "{mirui_path.resolve()}"'
    else:
        mirui_dep = f'version = "{default_mirui_version()}"'

    target_dir = Path(tempfile.gettempdir()) / "mirui-templates-hero-target"
    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = str(target_dir)

    with tempfile.TemporaryDirectory(prefix="mirui-hero-") as tmp:
        project = Path(tmp)
        (project / "src").mkdir()
        (project / "assets").mkdir()
        raw_out = project / "frames"

        (project / "Cargo.toml").write_text(
            CARGO_TOML_TEMPLATE.replace("{MIRUI_DEP}", mirui_dep),
            encoding="utf-8",
        )
        ui_bytes = render(
            COMPONENTS / "shared" / "ui.rs.in",
            {"CRATE_ATTR": "", "FONTS_HELPER": STANDALONE_FONTS_HELPER},
        )
        ui_text = ui_bytes.decode("utf-8").replace("{{project-name}}", "hello-mirui")
        (project / "src" / "ui.rs").write_text(ui_text, encoding="utf-8")
        (project / "src" / "main.rs").write_text(MAIN_RS, encoding="utf-8")
        shutil.copy2(
            COMPONENTS / "shared" / "assets" / "ui_geist.mirx",
            project / "assets" / "ui_geist.mirx",
        )

        if run_tests:
            subprocess.run(
                ["cargo", "test", "--quiet"],
                cwd=project,
                env=env,
                check=True,
            )

        subprocess.run(
            ["cargo", "run", "--release", "--quiet", "--", str(raw_out)],
            cwd=project,
            env=env,
            check=True,
        )

        dims = {
            "desktop": (960, 640),
            "mobile": (390, 624),
            "embedded": (160, 80),
        }
        if out_png_dir is not None:
            out_png_dir.mkdir(parents=True, exist_ok=True)

        outputs: dict[Path, bytes] = {}
        for variant in ("dark", "light"):
            svg_text = (SCRIPTS / f"hero-{variant}.svg.in").read_text(encoding="utf-8")
            for slot, (width, height) in dims.items():
                rgba = (raw_out / f"{slot}-{variant}.rgba").read_bytes()
                png = encode_rgba_png(width, height, rgba)
                if out_png_dir is not None:
                    (out_png_dir / f"{slot}-{variant}.png").write_bytes(png)
                b64 = base64.b64encode(png).decode("ascii")
                token = f"@@{slot.upper()}_PNG@@"
                if token not in svg_text:
                    raise RuntimeError(f"missing {token} in hero-{variant}.svg.in")
                svg_text = svg_text.replace(token, b64, 1)
            outputs[ASSETS / f"readme-hero-{variant}.svg"] = svg_text.encode("utf-8")
        return outputs


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--check",
        action="store_true",
        help="Verify assets/readme-hero-{dark,light}.svg match freshly rendered output",
    )
    parser.add_argument(
        "--mirui-path",
        type=Path,
        default=None,
        help="Optional local path to a mirui checkout instead of crates.io",
    )
    parser.add_argument(
        "--out-png-dir",
        type=Path,
        default=None,
        help="Optional directory to also write raw rendered PNG frames for inspection",
    )
    parser.add_argument(
        "--skip-tests",
        action="store_true",
        help="Skip running the starter UI unit tests before rendering",
    )
    args = parser.parse_args()

    outputs = render_svgs(
        mirui_path=args.mirui_path,
        out_png_dir=args.out_png_dir,
        run_tests=not args.skip_tests,
    )

    if args.check:
        stale = [
            path.relative_to(ROOT)
            for path, expected in sorted(outputs.items())
            if not path.exists() or path.read_bytes() != expected
        ]
        if stale:
            for item in stale:
                print(f"out of date: {item}", file=sys.stderr)
            return 1
        print("README hero SVGs are up to date.")
        return 0

    for path, data in sorted(outputs.items()):
        atomic_write(path, data)
        print(f"generated {path.relative_to(ROOT)} ({len(data):,} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

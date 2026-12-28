#!/usr/bin/env python3
"""Materialize standalone and workspace targets from canonical adapters."""

from __future__ import annotations

import argparse
import difflib
import os
from dataclasses import dataclass
from pathlib import Path
import tempfile


ROOT = Path(__file__).resolve().parents[1]
COMPONENTS = ROOT / "components"
TEMPLATES = ROOT / "templates"
DESKTOP_RELEASE_PROFILE = """[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
strip = true"""

TUI_RELEASE_PROFILE = DESKTOP_RELEASE_PROFILE

MOBILE_RELEASE_PROFILE = """[profile.release]
opt-level = "s"
lto = "fat"
codegen-units = 1
strip = true
panic = "abort\""""

RELEASE_PROFILE = """[profile.release]
opt-level = "s"
lto = "fat"
codegen-units = 1
strip = true"""

WASM_RELEASE_PROFILE = """[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
strip = true
panic = "abort"
"""

ESP32C3_PROFILES = """[profile.release]
opt-level = "s"
lto = "fat"
codegen-units = 1
panic = "abort"
strip = "debuginfo"

[profile.dev.package.esp-hal]
opt-level = 2
"""


@dataclass(frozen=True)
class Target:
    name: str
    standalone_dir: str
    workspace_package: str
    entry_name: str
    release_profile: str = RELEASE_PROFILE


TARGETS = (
    Target("desktop", "desktop", "desktop", "main.rs", DESKTOP_RELEASE_PROFILE),
    Target("wasm", "wasm", "wasm", "lib.rs", WASM_RELEASE_PROFILE),
    Target("esp32c3", "esp32c3", "target-esp32c3", "main.rs", ESP32C3_PROFILES),
    Target("android", "android", "target-android", "lib.rs", MOBILE_RELEASE_PROFILE),
    Target("ios", "ios", "target-ios", "lib.rs", MOBILE_RELEASE_PROFILE),
)


def render(source: Path, replacements: dict[str, str]) -> bytes:
    text = source.read_text(encoding="utf-8")
    for key, value in replacements.items():
        text = text.replace(f"@@{key}@@", value)
    unresolved = [part.split("@@", 1)[0] for part in text.split("@@")[1::2]]
    if unresolved:
        raise ValueError(f"unresolved materializer tokens in {source}: {unresolved}")
    return text.rstrip().encode() + b"\n"


STANDALONE_FONTS_HELPER = """
const UI_FONT: &[u8] = include_bytes!("../assets/ui_geist.mirx");

/// Load the bundled Geist UI typeface for desktop, web, and mobile targets.
pub fn fonts() -> mirui::render::font::FontManager {
    let font =
        mirui::render::font::Font::from_mirx("Geist", 14, UI_FONT).expect("decode bundled UI font");
    mirui::render::font::FontManager::new(mirui::core::cache::MaxSize::Bytes(4 * 1024 * 1024), font)
}
"""

WORKSPACE_FONTS_HELPER = """
#[cfg(feature = "std")]
const UI_FONT: &[u8] = include_bytes!("../assets/ui_geist.mirx");

/// Load the bundled Geist UI typeface for desktop, web, and mobile targets.
#[cfg(feature = "std")]
pub fn fonts() -> mirui::render::font::FontManager {
    let font =
        mirui::render::font::Font::from_mirx("Geist", 14, UI_FONT).expect("decode bundled UI font");
    mirui::render::font::FontManager::new(mirui::core::cache::MaxSize::Bytes(4 * 1024 * 1024), font)
}
"""


def planned_files() -> dict[Path, bytes]:
    files: dict[Path, bytes] = {}
    standalone_ui = render(
        COMPONENTS / "shared" / "ui.rs.in",
        {"CRATE_ATTR": "", "FONTS_HELPER": STANDALONE_FONTS_HELPER},
    )
    embedded_ui = render(
        COMPONENTS / "shared" / "ui.rs.in",
        {"CRATE_ATTR": "", "FONTS_HELPER": ""},
    )
    workspace_ui = render(
        COMPONENTS / "shared" / "ui.rs.in",
        {
            "CRATE_ATTR": '#![cfg_attr(not(feature = "std"), no_std)]\n',
            "FONTS_HELPER": WORKSPACE_FONTS_HELPER,
        },
    )
    ui_font_bytes = (COMPONENTS / "shared" / "assets" / "ui_geist.mirx").read_bytes()

    for target in TARGETS:
        source_dir = COMPONENTS / "targets" / target.name
        standalone = TEMPLATES / target.standalone_dir
        workspace = TEMPLATES / "workspace" / "targets" / target.name

        standalone_replacements = {
            "PACKAGE_NAME": "{{project-name}}",
            "APP_DEPENDENCY": "",
            "APP_IMPORT": '#[path = "ui.rs"]\nmod template_app;',
            "BACKEND_VAR": "backend",
            "RELEASE_PROFILE": target.release_profile,
            "MODULES_REL_PREFIX": "..",
            "MODULES_MANIFEST_REL": "modules/panel.mirx",
        }
        workspace_replacements = {
            "PACKAGE_NAME": target.workspace_package,
            "APP_DEPENDENCY": 'app = { path = "../../app", features = ["std"] }'
            if target.name != "esp32c3"
            else 'app = { path = "../../app", default-features = false }',
            "APP_IMPORT": "use app as template_app;",
            "BACKEND_VAR": f"{target.name}-backend",
            "RELEASE_PROFILE": "",
            "MODULES_REL_PREFIX": "../../..",
            "MODULES_MANIFEST_REL": "../../modules/panel.mirx",
        }

        files[standalone / "Cargo.toml"] = render(
            source_dir / "Cargo.toml.in", standalone_replacements
        )
        files[standalone / "src" / target.entry_name] = render(
            source_dir / f"{target.entry_name}.in", standalone_replacements
        )
        if target.name == "desktop":
            files[standalone / "build.rs"] = render(
                source_dir / "build.rs.in", standalone_replacements
            )
        if target.name == "esp32c3":
            esp32c3_build = render(source_dir / "build.rs.in", standalone_replacements)
            esp32c3_hook = (source_dir / "rwtext_hook.x").read_bytes()
            esp32c3_cfg = render(
                source_dir / "cargo-config.toml.in", standalone_replacements
            )
            files[standalone / "build.rs"] = esp32c3_build
            files[standalone / "rwtext_hook.x"] = esp32c3_hook
            files[standalone / ".cargo" / "config.toml"] = esp32c3_cfg
            files[workspace / "build.rs"] = esp32c3_build
            files[workspace / "rwtext_hook.x"] = esp32c3_hook
            files[workspace / ".cargo" / "config.toml"] = esp32c3_cfg
        files[standalone / "src" / "ui.rs"] = (
            embedded_ui if target.name == "esp32c3" else standalone_ui
        )
        if target.name != "esp32c3":
            files[standalone / "assets" / "ui_geist.mirx"] = ui_font_bytes

        files[workspace / "Cargo.toml"] = render(
            source_dir / "Cargo.toml.in", workspace_replacements
        )
        files[workspace / "src" / target.entry_name] = render(
            source_dir / f"{target.entry_name}.in", workspace_replacements
        )
        if target.name == "android":
            android_files = {
                "build.gradle": "build.gradle.in",
                "settings.gradle": "settings.gradle.in",
                "gradle.properties": "gradle.properties.in",
                ".gitignore": "gitignore.in",
                "src/main/AndroidManifest.xml": "AndroidManifest.xml.in",
                "src/main/res/xml/data_extraction_rules.xml": "data_extraction_rules.xml.in",
                "src/main/res/drawable/ic_launcher.xml": "ic_launcher.xml.in",
            }
            for destination, replacements in (
                (standalone, standalone_replacements),
                (workspace, workspace_replacements),
            ):
                for relative, source in android_files.items():
                    files[destination / "android" / relative] = render(
                        source_dir / source, replacements
                    )
                for wrapper in (
                    "gradlew",
                    "gradlew.bat",
                    "gradle/wrapper/gradle-wrapper.jar",
                    "gradle/wrapper/gradle-wrapper.properties",
                ):
                    source = source_dir / "wrapper" / wrapper
                    files[destination / "android" / wrapper] = source.read_bytes()
        if target.name == "desktop":
            files[workspace / "build.rs"] = render(
                source_dir / "build.rs.in", workspace_replacements
            )

    files[TEMPLATES / "workspace" / "app" / "src" / "lib.rs"] = workspace_ui
    files[TEMPLATES / "workspace" / "app" / "assets" / "ui_geist.mirx"] = ui_font_bytes
    files[TEMPLATES / "workspace" / "app" / "Cargo.toml"] = render(
        COMPONENTS / "shared" / "app.Cargo.toml.in",
        {},
    )
    desktop_cargo_config = render(
        COMPONENTS / "targets" / "desktop" / "cargo-config.toml.in",
        {},
    )
    files[TEMPLATES / "desktop" / ".cargo" / "config.toml"] = desktop_cargo_config
    files[TEMPLATES / "workspace" / ".cargo" / "config.toml"] = desktop_cargo_config

    tui_source = COMPONENTS / "targets" / "tui"
    tui_dest = TEMPLATES / "tui"
    tui_replacements = {
        "PACKAGE_NAME": "{{project-name}}",
        "RELEASE_PROFILE": TUI_RELEASE_PROFILE,
    }
    files[tui_dest / "Cargo.toml"] = render(
        tui_source / "Cargo.toml.in", tui_replacements
    )
    files[tui_dest / "src" / "main.rs"] = render(
        tui_source / "main.rs.in", tui_replacements
    )
    files[tui_dest / "src" / "ui.rs"] = render(
        tui_source / "ui.rs.in", tui_replacements
    )

    for asset_name in ("panel.rs", "panel.mirx", "panel.bind.rs"):
        asset_bytes = (COMPONENTS / "dynamic" / asset_name).read_bytes()
        for template in ("desktop", "esp32c3", "workspace"):
            files[TEMPLATES / template / "modules" / asset_name] = asset_bytes

    copied_platform_files = {
        "wasm": ("Trunk.toml", "index.html"),
        "esp32c3": ("rust-toolchain.toml",),
        "ios": (
            "ios/Info.plist",
            "ios/main.m",
            "ios/{{project-name}}.xcodeproj/project.pbxproj",
        ),
    }
    for target_name, relative_paths in copied_platform_files.items():
        standalone_dir = next(
            target.standalone_dir for target in TARGETS if target.name == target_name
        )
        for relative_path in relative_paths:
            source = TEMPLATES / standalone_dir / relative_path
            data = source.read_bytes()
            if target_name == "ios" and relative_path.endswith("project.pbxproj"):
                data = data.replace(b"lib{{crate_name}}.a", b"libtarget_ios.a")
                data = data.replace(b"-l{{crate_name}}", b"-ltarget_ios")
                data = data.replace(
                    b"$(SRCROOT)/../target", b"$(SRCROOT)/../../../target"
                )
            destination = (
                TEMPLATES / "workspace" / "targets" / target_name / relative_path
            )
            files[destination] = data
    return files


def atomic_write(path: Path, data: bytes) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as handle:
        handle.write(data)
        temporary = Path(handle.name)
    os.replace(temporary, path)


def write() -> int:
    for path, data in sorted(planned_files().items()):
        if not path.exists() or path.read_bytes() != data:
            atomic_write(path, data)
            print(path.relative_to(ROOT))
        if path.name == "gradlew":
            path.chmod(path.stat().st_mode | 0o111)
    return 0


def check() -> int:
    failed = False
    for path, expected in sorted(planned_files().items()):
        actual = path.read_bytes() if path.exists() else b""
        if actual == expected:
            continue
        failed = True
        print(f"out of date: {path.relative_to(ROOT)}")
        if path.suffix in {".jar", ".mirx"}:
            continue
        actual_text = actual.decode("utf-8", errors="replace").splitlines()
        expected_text = expected.decode("utf-8", errors="replace").splitlines()
        for line in difflib.unified_diff(
            actual_text,
            expected_text,
            fromfile=str(path.relative_to(ROOT)),
            tofile="materialized",
            lineterm="",
        ):
            print(line)
    return 1 if failed else 0


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("mode", choices=("write", "check"))
    args = parser.parse_args()
    return write() if args.mode == "write" else check()


if __name__ == "__main__":
    raise SystemExit(main())

#![cfg_attr(not(feature = "std"), no_std)]
extern crate alloc;

use mirui::prelude::*;
use mirui::render::path::Path;
use mirui::ui::icons::IconAsset;
use mirui::ui::widgets::{ButtonSize, ParagraphStyle, TextAlign, TextOverflow};

static SPARK_PATH: Path =
    path!("M 12 2 L 14.8 9.2 L 22 12 L 14.8 14.8 L 12 22 L 9.2 14.8 L 2 12 L 9.2 9.2 Z");
const SPARK_ICON: IconAsset = IconAsset::new(&SPARK_PATH);

const COMPACT_HEIGHT: i32 = 120;
const NARROW_WIDTH: i32 = 280;

fn is_compact(height: Fixed) -> bool {
    height < Fixed::from_int(COMPACT_HEIGHT)
}

fn is_narrow(width: Fixed) -> bool {
    width < Fixed::from_int(NARROW_WIDTH)
}

/// Curated dark and light palettes shared across desktop, web, mobile, and MCU targets.
pub fn theme(dark: bool) -> Theme {
    let rgb = Color::rgb;
    if dark {
        Theme::dark().with_many([
            (ColorToken::Surface, rgb(13, 17, 25)),
            (ColorToken::SurfaceVariant, rgb(22, 28, 40)),
            (ColorToken::Secondary, rgb(32, 41, 59)),
            (ColorToken::OnSecondary, rgb(221, 230, 247)),
            (ColorToken::Outline, rgb(44, 55, 77)),
            (ColorToken::OnSurface, rgb(242, 246, 252)),
            (ColorToken::OnSurfaceVariant, rgb(140, 154, 179)),
            (ColorToken::Primary, rgb(92, 139, 255)),
            (ColorToken::OnPrimary, rgb(255, 255, 255)),
            (ColorToken::Tertiary, rgb(167, 139, 250)),
            (ColorToken::OnTertiary, rgb(13, 17, 25)),
            (ColorToken::Success, rgb(52, 211, 153)),
        ])
    } else {
        Theme::light().with_many([
            (ColorToken::Surface, rgb(237, 242, 249)),
            (ColorToken::SurfaceVariant, rgb(255, 255, 255)),
            (ColorToken::Secondary, rgb(219, 228, 242)),
            (ColorToken::OnSecondary, rgb(24, 34, 52)),
            (ColorToken::Outline, rgb(198, 210, 228)),
            (ColorToken::OnSurface, rgb(15, 23, 42)),
            (ColorToken::OnSurfaceVariant, rgb(91, 107, 130)),
            (ColorToken::Primary, rgb(53, 104, 255)),
            (ColorToken::OnPrimary, rgb(255, 255, 255)),
            (ColorToken::Tertiary, rgb(124, 58, 237)),
            (ColorToken::OnTertiary, rgb(255, 255, 255)),
            (ColorToken::Success, rgb(16, 185, 129)),
        ])
    }
}

#[cfg(feature = "std")]
const UI_FONT: &[u8] = include_bytes!("../assets/ui_geist.mirx");

/// Load the bundled Geist UI typeface for desktop, web, and mobile targets.
#[cfg(feature = "std")]
pub fn fonts() -> mirui::render::font::FontManager {
    let font = mirui::render::font::Font::from_mirx("Geist", 14, UI_FONT, &Default::default())
        .expect("decode bundled UI font");
    mirui::render::font::FontManager::new(mirui::core::cache::MaxSize::Unbound, font)
}

#[compose]
pub fn build_ui() {
    let flowing = Signal::new(true);
    let active = Signal::new(true);
    let level = Signal::new(72_i32);

    let (
        icon_mode,
        status_dot_active,
        status_dot_level,
        status_text_active,
        status_text_level,
        status_color_active,
        status_color_level,
        mode_text,
        mode_bar,
        level_text,
        level_color,
        progress_val,
        progress_color,
        switch_val,
        switch_on_toggle,
        slider_fill,
        slider_level,
        slider_active,
        primary_btn_color,
        primary_btn_tap,
        secondary_btn_text,
        secondary_btn_tap,
    ) = (
        flowing.clone(),
        active.clone(),
        level.clone(),
        active.clone(),
        level.clone(),
        active.clone(),
        level.clone(),
        flowing.clone(),
        flowing.clone(),
        level.clone(),
        flowing.clone(),
        level.clone(),
        flowing.clone(),
        active.clone(),
        active.clone(),
        flowing.clone(),
        level.clone(),
        active.clone(),
        flowing.clone(),
        flowing.clone(),
        active.clone(),
        active.clone(),
    );

    ui! {
        Column (
            id: "template_shell",
            container: true,
            width: Dimension::FULL,
            height: Dimension::FULL,
            align: AlignItems::Center,
            justify: JustifyContent::Center,
            padding: @(id(template_shell).width, id(template_shell).height) {
                if is_compact(template_shell.height) {
                    Padding::all(3)
                } else if is_narrow(template_shell.width) {
                    Padding::all(10)
                } else {
                    Padding::all(18)
                }
            },
            bg_color: ColorToken::Surface
        ) {
            Column (
                id: "template_card",
                width: Dimension::FULL,
                max_width: 444,
                grow: 1.0,
                max_height: @(id(template_shell).width, id(template_shell).height) {
                    if is_compact(template_shell.height) {
                        74
                    } else if is_narrow(template_shell.width) {
                        292
                    } else {
                        284
                    }
                },
                min_height: 60,
                padding: @(id(template_shell).width, id(template_shell).height) {
                    if is_compact(template_shell.height) {
                        Padding::all(5)
                    } else if is_narrow(template_shell.width) {
                        Padding::all(12)
                    } else {
                        Padding::all(16)
                    }
                },
                row_gap: @(id(template_shell).width, id(template_shell).height) {
                    if is_compact(template_shell.height) {
                        3
                    } else if is_narrow(template_shell.width) {
                        10
                    } else {
                        12
                    }
                },
                bg_color: ColorToken::SurfaceVariant,
                border: (ColorToken::Outline, 1),
                border_radius: @(id(template_shell).height) {
                    if is_compact(template_shell.height) { 7 } else { 15 }
                }
            ) {
                // Header: brand badge + project title + live status pill
                Row (
                    width: Dimension::FULL,
                    height: @(id(template_shell).width, id(template_shell).height) {
                        if is_compact(template_shell.height) {
                            12
                        } else if is_narrow(template_shell.width) {
                            24
                        } else {
                            30
                        }
                    },
                    align: AlignItems::Center,
                    column_gap: @(id(template_shell).width, id(template_shell).height) {
                        if is_compact(template_shell.height) {
                            4
                        } else if is_narrow(template_shell.width) {
                            7
                        } else {
                            10
                        }
                    }
                ) {
                    View (
                        width: @(id(template_shell).width) {
                            if is_narrow(template_shell.width) { 22 } else { 28 }
                        },
                        height: @(id(template_shell).width) {
                            if is_narrow(template_shell.width) { 22 } else { 28 }
                        },
                        visible: @(id(template_shell).height) {
                            !is_compact(template_shell.height)
                        },
                        align: AlignItems::Center,
                        justify: JustifyContent::Center,
                        bg_color: ColorToken::Secondary,
                        border: (ColorToken::Outline, 1),
                        border_radius: 8
                    ) {
                        Icon (
                            path: SPARK_ICON,
                            width: @(id(template_shell).width) {
                                if is_narrow(template_shell.width) { 12 } else { 14 }
                            },
                            height: @(id(template_shell).width) {
                                if is_narrow(template_shell.width) { 12 } else { 14 }
                            },
                            color: ${
                                if icon_mode.get() {
                                    ColorToken::Primary
                                } else {
                                    ColorToken::Tertiary
                                }
                            }
                        )
                    }
                    Column (
                        grow: 1.0,
                        min_width: 0,
                        justify: JustifyContent::Center,
                        row_gap: 1
                    ) {
                        Text (
                            "{{project-name}}",
                            width: Dimension::FULL,
                            height: @(id(template_shell).width, id(template_shell).height) {
                                if is_compact(template_shell.height) {
                                    10
                                } else if is_narrow(template_shell.width) {
                                    14
                                } else {
                                    16
                                }
                            },
                            font_size: @(id(template_shell).width, id(template_shell).height) {
                                if is_compact(template_shell.height) {
                                    8_u16
                                } else if is_narrow(template_shell.width) {
                                    11_u16
                                } else {
                                    13_u16
                                }
                            },
                            text_color: ColorToken::OnSurface,
                            paragraph: ParagraphStyle::label(),
                            text_align: TextAlign::Start,
                            overflow: TextOverflow::Ellipsis,
                            max_lines: 1
                        )
                        Text (
                            "Cross-platform mirui starter",
                            width: Dimension::FULL,
                            height: 12,
                            visible: @(id(template_shell).width, id(template_shell).height) {
                                !is_compact(template_shell.height) && !is_narrow(template_shell.width)
                            },
                            font_size: 9_u16,
                            text_color: ColorToken::OnSurfaceVariant,
                            paragraph: ParagraphStyle::label(),
                            text_align: TextAlign::Start,
                            overflow: TextOverflow::Ellipsis,
                            max_lines: 1
                        )
                    }
                    Row (
                        height: @(id(template_shell).height) {
                            if is_compact(template_shell.height) { 12 } else { 22 }
                        },
                        padding: @(id(template_shell).height) {
                            if is_compact(template_shell.height) {
                                Padding::hv(4, 0)
                            } else {
                                Padding::hv(8, 0)
                            }
                        },
                        align: AlignItems::Center,
                        column_gap: @(id(template_shell).height) {
                            if is_compact(template_shell.height) { 3 } else { 5 }
                        },
                        bg_color: ColorToken::Secondary,
                        border: (ColorToken::Outline, 1),
                        border_radius: 11
                    ) {
                        View (
                            width: @(id(template_shell).height) {
                                if is_compact(template_shell.height) { 4 } else { 6 }
                            },
                            height: @(id(template_shell).height) {
                                if is_compact(template_shell.height) { 4 } else { 6 }
                            },
                            bg_color: ${
                                if status_dot_active.get() && status_dot_level.get() >= 35 {
                                    ColorToken::Success
                                } else {
                                    ColorToken::OnSurfaceVariant
                                }
                            },
                            border_radius: 3
                        )
                        Text (
                            text: ${
                                if status_text_active.get() && status_text_level.get() >= 35 {
                                    "LIVE"
                                } else {
                                    "IDLE"
                                }
                            },
                            id: "template_status",
                            width: @(id(template_shell).height) {
                                if is_compact(template_shell.height) { 34 } else { 28 }
                            },
                            height: @(id(template_shell).height) {
                                if is_compact(template_shell.height) { 10 } else { 14 }
                            },
                            font_size: @(id(template_shell).height) {
                                if is_compact(template_shell.height) { 8_u16 } else { 9_u16 }
                            },
                            text_color: ${
                                if status_color_active.get() && status_color_level.get() >= 35 {
                                    ColorToken::OnSurface
                                } else {
                                    ColorToken::OnSurfaceVariant
                                }
                            },
                            paragraph: ParagraphStyle::label(),
                            text_align: TextAlign::Center,
                            overflow: TextOverflow::Ellipsis,
                            max_lines: 1
                        )
                    }
                }

                // Telemetry cards: 2-column split on desktop/MCU, stacked on narrow mobile
                View (
                    width: Dimension::FULL,
                    grow: 1.0,
                    min_height: 18,
                    direction: @(id(template_shell).width, id(template_shell).height) {
                        if !is_compact(template_shell.height) && is_narrow(template_shell.width) {
                            FlexDirection::Column
                        } else {
                            FlexDirection::Row
                        }
                    },
                    row_gap: 8,
                    column_gap: @(id(template_shell).height) {
                        if is_compact(template_shell.height) { 4 } else { 10 }
                    }
                ) {
                    // Mode tile
                    Column (
                        grow: 1.0,
                        min_width: 0,
                        height: @(id(template_shell).width, id(template_shell).height) {
                            if !is_compact(template_shell.height) && is_narrow(template_shell.width) {
                                Dimension::Auto
                            } else {
                                Dimension::FULL
                            }
                        },
                        padding: @(id(template_shell).width, id(template_shell).height) {
                            if is_compact(template_shell.height) {
                                Padding::hv(6, 2)
                            } else if is_narrow(template_shell.width) {
                                Padding::all(10)
                            } else {
                                Padding::all(12)
                            }
                        },
                        justify: JustifyContent::Center,
                        row_gap: @(id(template_shell).height) {
                            if is_compact(template_shell.height) { 0 } else { 6 }
                        },
                        bg_color: ColorToken::Surface,
                        border: (ColorToken::Outline, 1),
                        border_radius: @(id(template_shell).height) {
                            if is_compact(template_shell.height) { 5 } else { 12 }
                        }
                    ) {
                        Text (
                            "ACTIVE MODE",
                            width: Dimension::FULL,
                            height: 12,
                            visible: @(id(template_shell).height) {
                                !is_compact(template_shell.height)
                            },
                            font_size: 9_u16,
                            text_color: ColorToken::OnSurfaceVariant,
                            paragraph: ParagraphStyle::label(),
                            text_align: TextAlign::Start
                        )
                        Text (
                            text: ${ if mode_text.get() { "Flow" } else { "Focus" } },
                            id: "template_mode",
                            width: Dimension::FULL,
                            height: @(id(template_shell).width, id(template_shell).height) {
                                if is_compact(template_shell.height) {
                                    10
                                } else if is_narrow(template_shell.width) {
                                    24
                                } else {
                                    30
                                }
                            },
                            font_size: @(id(template_shell).width, id(template_shell).height) {
                                if is_compact(template_shell.height) {
                                    8_u16
                                } else if is_narrow(template_shell.width) {
                                    20_u16
                                } else {
                                    24_u16
                                }
                            },
                            text_color: ColorToken::OnSurface,
                            paragraph: ParagraphStyle::label(),
                            text_align: TextAlign::Start
                        )
                        View (
                            width: 40,
                            height: 3,
                            visible: @(id(template_shell).height) {
                                !is_compact(template_shell.height)
                            },
                            bg_color: ${
                                if mode_bar.get() {
                                    ColorToken::Primary
                                } else {
                                    ColorToken::Tertiary
                                }
                            },
                            border_radius: 2
                        )
                    }

                    // Signal level tile
                    Column (
                        width: @(id(template_shell).width, id(template_shell).height) {
                            if is_compact(template_shell.height) {
                                Dimension::px(48)
                            } else if is_narrow(template_shell.width) {
                                Dimension::FULL
                            } else {
                                Dimension::px(148)
                            }
                        },
                        height: @(id(template_shell).width, id(template_shell).height) {
                            if !is_compact(template_shell.height) && is_narrow(template_shell.width) {
                                Dimension::px(54)
                            } else {
                                Dimension::FULL
                            }
                        },
                        padding: @(id(template_shell).width, id(template_shell).height) {
                            if is_compact(template_shell.height) {
                                Padding::hv(5, 2)
                            } else if is_narrow(template_shell.width) {
                                Padding::hv(10, 8)
                            } else {
                                Padding::all(12)
                            }
                        },
                        justify: JustifyContent::Center,
                        row_gap: @(id(template_shell).height) {
                            if is_compact(template_shell.height) { 0 } else { 6 }
                        },
                        bg_color: ColorToken::Surface,
                        border: (ColorToken::Outline, 1),
                        border_radius: @(id(template_shell).height) {
                            if is_compact(template_shell.height) { 5 } else { 12 }
                        }
                    ) {
                        Row (
                            width: Dimension::FULL,
                            height: @(id(template_shell).width, id(template_shell).height) {
                                if is_compact(template_shell.height) {
                                    10
                                } else if is_narrow(template_shell.width) {
                                    20
                                } else {
                                    12
                                }
                            },
                            align: AlignItems::Center,
                            justify: JustifyContent::SpaceBetween
                        ) {
                            Text (
                                "OUTPUT",
                                visible: @(id(template_shell).height) {
                                    !is_compact(template_shell.height)
                                },
                                height: 12,
                                font_size: 9_u16,
                                text_color: ColorToken::OnSurfaceVariant,
                                paragraph: ParagraphStyle::label(),
                                text_align: TextAlign::Start
                            )
                            Text (
                                text: ${ format_args!("{}%", level_text.get()) },
                                capacity: 8,
                                id: "template_level",
                                visible: @(id(template_shell).width, id(template_shell).height) {
                                    is_compact(template_shell.height) || is_narrow(template_shell.width)
                                },
                                width: @(id(template_shell).height) {
                                    if is_compact(template_shell.height) { Dimension::FULL } else { Dimension::px(44) }
                                },
                                height: @(id(template_shell).height) {
                                    if is_compact(template_shell.height) { 10 } else { 18 }
                                },
                                font_size: @(id(template_shell).height) {
                                    if is_compact(template_shell.height) { 8_u16 } else { 15_u16 }
                                },
                                text_color: ${
                                    if level_color.get() {
                                        ColorToken::Primary
                                    } else {
                                        ColorToken::Tertiary
                                    }
                                },
                                paragraph: ParagraphStyle::label(),
                                text_align: TextAlign::End
                            )
                        }
                        Text (
                            text: ${ format_args!("{}%", level.get()) },
                            capacity: 8,
                            width: Dimension::FULL,
                            height: 30,
                            visible: @(id(template_shell).width, id(template_shell).height) {
                                !is_compact(template_shell.height) && !is_narrow(template_shell.width)
                            },
                            font_size: 24_u16,
                            text_color: ${
                                if flowing.get() {
                                    ColorToken::Primary
                                } else {
                                    ColorToken::Tertiary
                                }
                            },
                            paragraph: ParagraphStyle::label(),
                            text_align: TextAlign::Start
                        )
                        ProgressBar (
                            width: Dimension::FULL,
                            height: 5,
                            visible: @(id(template_shell).height) {
                                !is_compact(template_shell.height)
                            },
                            border_radius: 3,
                            value: ${ Fixed::from_ratio(progress_val.get(), 100) },
                            track_color: ColorToken::Secondary,
                            fill_color: ${
                                if progress_color.get() {
                                    ColorToken::Primary
                                } else {
                                    ColorToken::Tertiary
                                }
                            }
                        )
                    }
                }

                // Controls section: Switch + Slider on desktop/mobile; slim Slider on ESP32-C3
                Column (
                    width: Dimension::FULL,
                    height: @(id(template_shell).height) {
                        if is_compact(template_shell.height) { 10 } else { 52 }
                    },
                    padding: @(id(template_shell).width, id(template_shell).height) {
                        if is_compact(template_shell.height) {
                            Padding::all(0)
                        } else if is_narrow(template_shell.width) {
                            Padding::hv(10, 7)
                        } else {
                            Padding::hv(12, 8)
                        }
                    },
                    justify: JustifyContent::Center,
                    row_gap: @(id(template_shell).height) {
                        if is_compact(template_shell.height) { 0 } else { 6 }
                    },
                    bg_color: @(id(template_shell).height) {
                        if is_compact(template_shell.height) {
                            ColorToken::SurfaceVariant
                        } else {
                            ColorToken::Surface
                        }
                    },
                    border_radius: @(id(template_shell).height) {
                        if is_compact(template_shell.height) { 0 } else { 12 }
                    }
                ) {
                    Row (
                        width: Dimension::FULL,
                        height: 18,
                        visible: @(id(template_shell).height) {
                            !is_compact(template_shell.height)
                        },
                        align: AlignItems::Center,
                        column_gap: 6
                    ) {
                        Text (
                            "Intensity",
                            grow: 1.0,
                            height: 14,
                            font_size: 11_u16,
                            text_color: ColorToken::OnSurfaceVariant,
                            paragraph: ParagraphStyle::label(),
                            text_align: TextAlign::Start
                        )
                        Text (
                            "Active",
                            width: 34,
                            height: 14,
                            visible: @(id(template_shell).width) {
                                !is_narrow(template_shell.width)
                            },
                            font_size: 10_u16,
                            text_color: ColorToken::OnSurfaceVariant,
                            paragraph: ParagraphStyle::label(),
                            text_align: TextAlign::End
                        )
                        Switch (
                            id: "template_switch",
                            frame: (32, 18),
                            on: ${ switch_val.get() },
                            on_color: ColorToken::Success,
                            off_color: ColorToken::Secondary,
                            thumb_color: ColorToken::OnPrimary
                        ) on Toggled {
                            switch_on_toggle.set(event.now);
                        }
                    }
                    Slider (
                        id: "template_energy",
                        width: Dimension::FULL,
                        height: @(id(template_shell).height) {
                            if is_compact(template_shell.height) { 10 } else { 14 }
                        },
                        min: Fixed::ZERO,
                        max: Fixed::from_int(100),
                        value: Fixed::from_int(72),
                        track_color: ColorToken::Secondary,
                        fill_color: ${
                            if slider_fill.get() {
                                ColorToken::Primary
                            } else {
                                ColorToken::Tertiary
                            }
                        },
                        thumb_color: ColorToken::OnPrimary
                    ) on ValueChanged {
                        let next = event.new.to_int().clamp(0, 100);
                        slider_level.set(next);
                        if next < 35 {
                            slider_active.set(false);
                        } else {
                            slider_active.set(true);
                        }
                    }
                }

                // Action footer
                Row (
                    width: Dimension::FULL,
                    height: @(id(template_shell).width, id(template_shell).height) {
                        if is_compact(template_shell.height) {
                            16
                        } else if is_narrow(template_shell.width) {
                            30
                        } else {
                            34
                        }
                    },
                    column_gap: @(id(template_shell).height) {
                        if is_compact(template_shell.height) { 4 } else { 8 }
                    }
                ) {
                    Button (
                        id: "template_switch_mode",
                        text: "Switch Mode",
                        size: ButtonSize::Custom,
                        grow: 1.0,
                        min_width: 0,
                        height: Dimension::FULL,
                        padding: Padding::all(0),
                        font_size: @(id(template_shell).width, id(template_shell).height) {
                            if is_compact(template_shell.height) {
                                8_u16
                            } else if is_narrow(template_shell.width) {
                                11_u16
                            } else {
                                12_u16
                            }
                        },
                        normal_color: ${
                            if primary_btn_color.get() {
                                ColorToken::Primary
                            } else {
                                ColorToken::Tertiary
                            }
                        },
                        pressed_color: ColorToken::Secondary,
                        text_color: ColorToken::OnPrimary,
                        border_radius: @(id(template_shell).height) {
                            if is_compact(template_shell.height) { 4 } else { 10 }
                        }
                    ) on Tap {
                        primary_btn_tap.update(|mode| *mode = !*mode);
                    }
                    Button (
                        id: "template_pulse",
                        text: ${ if secondary_btn_text.get() { "Pause" } else { "Wake" } },
                        size: ButtonSize::Custom,
                        width: @(id(template_shell).width, id(template_shell).height) {
                            if is_compact(template_shell.height) {
                                46
                            } else if is_narrow(template_shell.width) {
                                56
                            } else {
                                102
                            }
                        },
                        height: Dimension::FULL,
                        padding: Padding::all(0),
                        font_size: @(id(template_shell).width, id(template_shell).height) {
                            if is_compact(template_shell.height) {
                                8_u16
                            } else if is_narrow(template_shell.width) {
                                10_u16
                            } else {
                                12_u16
                            }
                        },
                        normal_color: ColorToken::Secondary,
                        pressed_color: ColorToken::Outline,
                        text_color: ColorToken::OnSecondary,
                        border: (ColorToken::Outline, 1),
                        border_radius: @(id(template_shell).height) {
                            if is_compact(template_shell.height) { 4 } else { 10 }
                        }
                    ) on Tap {
                        secondary_btn_tap.update(|is_on| *is_on = !*is_on);
                    }
                }
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use mirui::ecs::Entity;
    use mirui::input::event::sim::{SimCommand, SimulatedInput, sim_input_system};
    use mirui::surface::framebuf::FramebufSurface;
    use mirui::surface::{InputEvent, PointerButton, PointerKind};

    type TestApp = App<FramebufSurface<fn(&[u8], PhysicalRect)>>;

    fn text<'a>(app: &'a TestApp, id: &str) -> alloc::borrow::Cow<'a, str> {
        let entity = app.find_by_id(id).expect("template id");
        app.text_of(entity).expect("text widget")
    }

    fn tap(app: &mut TestApp, target: Entity, position: Fixed) {
        let rect = app.rect_of(target).expect("widget layout");
        let x = rect.x + rect.w * position;
        let y = rect.y + rect.h / Fixed::from_int(2);
        app.add_resource(SimulatedInput::new(alloc::vec![
            SimCommand::at(
                0,
                InputEvent::PointerDown {
                    id: 0,
                    kind: PointerKind::Mouse,
                    button: PointerButton::Primary,
                    x,
                    y,
                },
            ),
            SimCommand::at(
                0,
                InputEvent::PointerUp {
                    id: 0,
                    kind: PointerKind::Mouse,
                    button: PointerButton::Primary,
                    x,
                    y,
                },
            ),
        ]));
        assert!(!app.tick());
    }

    fn assert_fits(width: u16, height: u16) {
        let mut app = App::headless(width, height);
        app.with_theme(theme(true));
        app.with_default_systems();
        let root = app.spawn_root().id();
        app.compose(root, build_ui());
        app.render().unwrap();

        for id in [
            "template_card",
            "template_status",
            "template_mode",
            "template_energy",
            "template_switch_mode",
            "template_pulse",
        ] {
            let entity = app.find_by_id(id).expect("template id");
            let rect = app.rect_of(entity).expect("computed layout");
            assert!(
                rect.w > Fixed::ZERO && rect.h > Fixed::ZERO,
                "{width}x{height} {id} collapsed: {rect:?}"
            );
            assert!(
                rect.x >= Fixed::ZERO && rect.y >= Fixed::ZERO,
                "{width}x{height} {id} negative origin: {rect:?}"
            );
            assert!(
                rect.x + rect.w <= Fixed::from_int(width as i32)
                    && rect.y + rect.h <= Fixed::from_int(height as i32),
                "{width}x{height} {id} overflowed: {rect:?}",
            );
        }
    }

    #[test]
    fn controls_update_the_visible_state() {
        let mut app = App::headless(480, 320);
        app.with_theme(theme(true));
        app.with_default_systems();
        app.add_system(sim_input_system::system());
        let root = app.spawn_root().id();
        app.compose(root, build_ui());
        app.render().unwrap();

        assert_eq!(text(&app, "template_mode"), "Flow");
        let button = app.find_by_id("template_switch_mode").expect("mode button");
        tap(&mut app, button, Fixed::from_ratio(1, 2));
        assert_eq!(text(&app, "template_mode"), "Focus");

        let slider = app.find_by_id("template_energy").expect("energy slider");
        assert_eq!(text(&app, "template_status"), "LIVE");
        tap(&mut app, slider, Fixed::from_ratio(1, 5));
        assert_eq!(text(&app, "template_status"), "IDLE");
        tap(&mut app, slider, Fixed::from_ratio(4, 5));
        assert_eq!(text(&app, "template_status"), "LIVE");
    }

    #[test]
    fn responsive_layouts_stay_inside_desktop_mobile_and_mcu_surfaces() {
        assert_fits(480, 320);
        assert_fits(195, 312);
        assert_fits(160, 80);
    }
}

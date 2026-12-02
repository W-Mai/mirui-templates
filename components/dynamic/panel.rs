#[model(export)]
pub struct PanelState {
    #[observe]
    pub count: i32,
}

#[model]
impl PanelState {
    pub fn new() -> Self {
        Self { count: 0 }
    }

    pub fn increment(&mut self) {
        self.count += 1;
    }

    pub fn reset(&mut self) {
        self.count = 0;
    }
}

#[compose(export)]
pub fn panel(state: model!(PanelState)) {
    ui! {
        Column (
            id: "dynamic_panel_root",
            width: Dimension::FULL,
            height: Dimension::FULL,
            padding: Padding::all(18),
            row_gap: 12,
            bg_color: ColorToken::Surface
        ) {
            Text (
                id: "dynamic_panel_title",
                "MIRVM DYNAMIC PANEL",
                font_size: 16,
                text_color: ColorToken::OnSurface
            )
            Column (
                width: Dimension::FULL,
                grow: 1.0,
                padding: Padding::all(16),
                row_gap: 8,
                justify: JustifyContent::Center,
                bg_color: ColorToken::SurfaceVariant,
                border: (ColorToken::Outline, 1),
                border_radius: 12
            ) {
                Text (
                    id: "dynamic_panel_count",
                    text: ${ format!("Count: {}", state.count()) },
                    font_size: 28,
                    text_color: ColorToken::OnSurface
                )
                Text (
                    "Edit modules/panel.rs and run `mircc compile modules/panel.rs` to hot-reload.",
                    font_size: 11,
                    text_color: ColorToken::OnSurfaceVariant
                )
            }
            Row (width: Dimension::FULL, column_gap: 10) {
                Button (
                    id: "btn_inc",
                    grow: 1.0,
                    height: 36,
                    normal_color: ColorToken::Primary,
                    pressed_color: ColorToken::Secondary,
                    text_color: ColorToken::OnPrimary,
                    border_radius: 8,
                    font_size: 13,
                    "+1"
                ) on Tap {
                    state.increment();
                }
                Button (
                    id: "btn_reset",
                    grow: 1.0,
                    height: 36,
                    normal_color: ColorToken::SurfaceVariant,
                    pressed_color: ColorToken::Outline,
                    text_color: ColorToken::OnSurface,
                    border: (ColorToken::Outline, 1),
                    border_radius: 8,
                    font_size: 13,
                    "Reset"
                ) on Tap {
                    state.reset();
                }
            }
        }
    }
}

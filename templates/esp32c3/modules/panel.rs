use mirui::anim::{SNAPPY, Tween};
use mirui::app::Setup;
use mirui::prelude::*;
use mirui::ui::widgets::{Button, Text, TransformOrigin};

const CARD: StylePreset = style!(
    bg_color: ColorToken::SurfaceVariant,
    border_radius: 8,
);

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

#[event]
fn increment(state: model!(PanelState)) {
    state.increment();
}

#[animate(component = Pulse, export)]
fn pulse(value: motion!(), style: component!(mut Style)) {
    style.layout.width = Dimension::Px(value);
}

#[install(export)]
pub fn setup(app: &mut Setup<'_>) {
    app.with_style_sheet(StyleSheet::new().class("panel_card", CARD));
    app.add_system(Pulse::system());
}

#[compose(export)]
pub fn panel(state: model!(PanelState)) -> Entity {
    ui! {
        Column (
            id: "dynamic_panel_root",
            width: Dimension::FULL,
            height: Dimension::FULL,
            padding: @width {
                if width < Fixed::from_int(240) { Padding::all(4) } else { Padding::all(16) }
            },
            row_gap: 4,
            bg_color: ColorToken::Surface
        ) {
            Column (
                id: "panel_card",
                class: "panel_card",
                grow: 1.0,
                align: AlignItems::Center,
                justify: JustifyContent::Center,
                bg_color: ${ if state.count() % 2 == 0 { ColorToken::SurfaceVariant } else { ColorToken::Surface } },
                animate: (bg_color = SNAPPY)
            ) [TransformOrigin::CENTRE] {
                Text (
                    id: "dynamic_panel_count",
                    capacity: 24,
                    font_size: @(id(dynamic_panel_root).width) {
                        if dynamic_panel_root.width < Fixed::from_int(240) { 14_u16 } else { 28_u16 }
                    },
                    text_color: ColorToken::OnSurface,
                    ${ format_args!("Count: {}", state.count()) }
                )
                View (id: "panel_pulse", width: 4, height: 2, bg_color: ColorToken::Primary) [
                    Pulse(Tween::ease_to(Fixed::from_int(4), Fixed::from_int(40), 400).into()),
                ]
            }
            Row (width: Dimension::FULL, column_gap: 4) {
                Button (id: "btn_inc", grow: 1.0, height: 24, font_size: 12, "+1") on Tap(increment::callback(state.clone()))
                Button (id: "btn_reset", grow: 1.0, height: 24, font_size: 12, "Reset") on Tap {
                    state.reset();
                }
            }
        }
    }
}

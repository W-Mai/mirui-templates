use mirui::app::RendererFactory;
use mirui::app::plugins::{
    ArrowFocus, KeyBinding, KeyChord, KeyStroke, KeyboardFocusPlugin, KeymapPlugin, KeymapTriggered,
};
use mirui::core::history::HistoryLimits;
use mirui::prelude::*;
use mirui::ui::widgets::{ButtonSize, ParagraphStyle, TextAlign, TextDocument, TextOverflow};

const SAMPLE_RUST: &str = r#"// Interactive mirui TUI starter — edit live!
use mirui::prelude::*;

pub fn status(active: bool, level: i32) -> &'static str {
    if active && level >= 35 {
        "LIVE"
    } else {
        "IDLE"
    }
}
"#;

const LABEL_START: ParagraphStyle = ParagraphStyle::label().with_align(TextAlign::Start);
const LABEL_CENTER: ParagraphStyle = ParagraphStyle::label().with_align(TextAlign::Center);
const LABEL_END: ParagraphStyle = ParagraphStyle::label().with_align(TextAlign::End);

/// Curated dark terminal theme aligned with mirui's cross-platform palette.
pub fn theme() -> Theme {
    let rgb = Color::rgb;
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
}

#[model]
pub struct TuiState {
    #[observe]
    pub flowing: bool,
    #[observe]
    pub active: bool,
    #[observe]
    pub level: i32,
    #[observe]
    pub soft_wrap: bool,
}

#[model]
impl TuiState {
    pub fn new() -> Self {
        Self {
            flowing: true,
            active: true,
            level: 72,
            soft_wrap: false,
        }
    }

    pub fn toggle_mode(&mut self) {
        self.flowing = !self.flowing;
    }

    pub fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    pub fn toggle_active(&mut self) {
        self.active = !self.active;
    }

    pub fn step_level(&mut self, delta: i32) {
        let next = (self.level + delta).clamp(0, 100);
        self.level = next;
        self.active = next >= 35;
    }

    pub fn toggle_wrap(&mut self) {
        self.soft_wrap = !self.soft_wrap;
    }
}

#[component]
struct EditorMarker;

#[event]
fn on_keymap(
    state: model!(TuiState),
    editors: query!(Entity; with EditorMarker;),
    event: event!(KeymapTriggered),
    commands: commands!(),
) {
    match event.action {
        "mode.toggle" => state.toggle_mode(),
        "editor.wrap" => {
            state.toggle_wrap();
            let wrap = if state.soft_wrap() {
                CodeWrap::Viewport
            } else {
                CodeWrap::None
            };
            if let Some(editor) = editors.into_iter().next() {
                commands.code_editor(editor, CodeEditorCommand::SetWrap(wrap));
            }
        }
        "focus.editor" => {
            if let Some(editor) = editors.into_iter().next() {
                commands.focus(editor);
            }
        }
        "app.quit" => commands.request_exit(),
        _ => {}
    }
}

/// Wire plugins, keymaps, models, and the cell-native split dashboard into `app`.
pub fn setup<B, F>(app: &mut App<B, F>)
where
    B: Surface,
    F: RendererFactory<B>,
{
    let state = app.add_model(TuiState::new()).finish();
    let mut doc = TextDocument::indexed_from(SAMPLE_RUST);
    doc.enable_history(HistoryLimits::EDITOR_DEFAULT);
    doc.mark_saved();
    let source_doc = app.add_model(doc).finish();

    app.add_plugin(KeyboardFocusPlugin::new().with_arrows(ArrowFocus::Fallback));
    app.add_plugin(
        KeymapPlugin::new()
            .bind(KeyBinding::global(
                KeyChord::single(KeyStroke::ctrl(PhysicalKey::KeyT)),
                "mode.toggle",
                "Mode",
            ))
            .bind(KeyBinding::global(
                KeyChord::single(KeyStroke::ctrl(PhysicalKey::KeyW)),
                "editor.wrap",
                "Wrap",
            ))
            .bind(KeyBinding::global(
                KeyChord::single(KeyStroke::ctrl(PhysicalKey::KeyE)),
                "focus.editor",
                "Editor",
            ))
            .bind(KeyBinding::global(
                KeyChord::single(KeyStroke::ctrl(PhysicalKey::KeyQ)),
                "app.quit",
                "Quit",
            )),
    );
    app.on_event(KeymapTriggered::EVENT, on_keymap::callback(state.clone()));

    let root = app.spawn_root().direction(FlexDirection::Column).id();
    app.compose(root, build_ui(state, source_doc));
    if let Some(editor) = app.find_by_id("tui_code_editor") {
        app.focus(editor);
    }
}

#[compose]
fn build_ui(state: model!(TuiState), source_doc: model!(TextDocument)) {
    let (
        header_mode_text,
        header_mode_bg,
        header_status_text,
        header_status_bg,
        mode_tile_state,
        level_text_state,
        progress_val_state,
        progress_fill_state,
        switch_val_state,
        switch_toggle_state,
        dec_state,
        inc_state,
        toggle_mode_state,
        toggle_active_text,
        toggle_active_tap,
        wrap_badge_state,
    ) = (
        state.clone(),
        state.clone(),
        state.clone(),
        state.clone(),
        state.clone(),
        state.clone(),
        state.clone(),
        state.clone(),
        state.clone(),
        state.clone(),
        state.clone(),
        state.clone(),
        state.clone(),
        state.clone(),
        state.clone(),
        state.clone(),
    );

    ui! {
        Column (
            id: "tui_shell",
            width: Dimension::FULL,
            height: Dimension::FULL,
            bg_color: ColorToken::Surface
        ) {
            // Top header bar (1 terminal row)
            Row (
                id: "tui_header",
                width: Dimension::FULL,
                height: 1,
                shrink: 0,
                padding: Padding::horizontal(1),
                column_gap: 2,
                align: AlignItems::Center,
                justify: JustifyContent::SpaceBetween,
                bg_color: ColorToken::SurfaceVariant
            ) {
                Row (column_gap: 2, align: AlignItems::Center) {
                    Text (
                        "{{project-name}}",
                        id: "tui_title",
                        text_color: ColorToken::Primary,
                        paragraph: LABEL_START,
                        overflow: TextOverflow::Ellipsis,
                        max_lines: 1
                    )
                    Text (
                        "mirui TUI starter",
                        text_color: ColorToken::OnSurfaceVariant,
                        paragraph: LABEL_START,
                        overflow: TextOverflow::Ellipsis,
                        max_lines: 1
                    )
                }
                Row (column_gap: 1, align: AlignItems::Center) {
                    Text (
                        text: ${ if header_mode_text.flowing() { "FLOW" } else { "FOCUS" } },
                        id: "tui_header_mode",
                        padding: Padding::horizontal(1),
                        bg_color: ${
                            if header_mode_bg.flowing() {
                                ColorToken::Primary
                            } else {
                                ColorToken::Tertiary
                            }
                        },
                        text_color: ColorToken::OnPrimary,
                        paragraph: LABEL_CENTER
                    )
                    Text (
                        text: ${
                            if header_status_text.active() && header_status_text.level() >= 35 {
                                "LIVE"
                            } else {
                                "IDLE"
                            }
                        },
                        id: "tui_status",
                        padding: Padding::horizontal(1),
                        bg_color: ${
                            if header_status_bg.active() && header_status_bg.level() >= 35 {
                                ColorToken::Success
                            } else {
                                ColorToken::Secondary
                            }
                        },
                        text_color: ColorToken::OnTertiary,
                        paragraph: LABEL_CENTER
                    )
                }
            }

            Divider (color: ColorToken::Outline)

            // Main resizable split: interactive controls on the left, Rust CodeEditor on the right
            SplitPane (
                id: "tui_split",
                grow: Fixed::ONE,
                orientation: SplitDirection::Horizontal,
                ratio: Fixed::from_ratio(34, 100),
                default_ratio: Fixed::from_ratio(34, 100),
                min_first: 24,
                min_second: 32
            ) [
                Focusable,
            ] {
                Column (
                    id: "tui_controls_pane",
                    grow: Fixed::ONE,
                    padding: Padding::hv(1, 0),
                    row_gap: 1,
                    bg_color: ColorToken::Surface,
                    clip_children: true
                ) {
                    Column (
                        width: Dimension::FULL,
                        padding: Padding::hv(1, 0),
                        bg_color: ColorToken::SurfaceVariant,
                        border: (ColorToken::Outline, 1)
                    ) {
                        Text (
                            "ACTIVE MODE",
                            text_color: ColorToken::OnSurfaceVariant,
                            paragraph: LABEL_START
                        )
                        Text (
                            text: ${ if mode_tile_state.flowing() { "Flow" } else { "Focus" } },
                            id: "tui_mode_label",
                            text_color: ColorToken::OnSurface,
                            paragraph: LABEL_START
                        )
                    }

                    Column (
                        width: Dimension::FULL,
                        padding: Padding::hv(1, 0),
                        row_gap: 1,
                        bg_color: ColorToken::SurfaceVariant,
                        border: (ColorToken::Outline, 1)
                    ) {
                        Row (
                            width: Dimension::FULL,
                            height: 1,
                            justify: JustifyContent::SpaceBetween
                        ) {
                            Text (
                                "OUTPUT",
                                text_color: ColorToken::OnSurfaceVariant,
                                paragraph: LABEL_START
                            )
                            Text (
                                text: ${ format_args!("{}%", level_text_state.level()) },
                                capacity: 8,
                                id: "tui_level_label",
                                text_color: ColorToken::Primary,
                                paragraph: LABEL_END
                            )
                        }
                        ProgressBar (
                            width: Dimension::FULL,
                            height: 1,
                            value: ${ Fixed::from_ratio(progress_val_state.level(), 100) },
                            track_color: ColorToken::Secondary,
                            fill_color: ${
                                if progress_fill_state.flowing() {
                                    ColorToken::Primary
                                } else {
                                    ColorToken::Tertiary
                                }
                            }
                        )
                        Row (width: Dimension::FULL, height: 1, column_gap: 1) {
                            Button (
                                id: "tui_btn_dec",
                                text: "-10%",
                                size: ButtonSize::Custom,
                                grow: Fixed::ONE,
                                height: 1,
                                padding: Padding::ZERO,
                                normal_color: ColorToken::Secondary,
                                pressed_color: ColorToken::Primary,
                                text_color: ColorToken::OnSecondary
                            ) [
                                Focusable,
                            ] on Tap {
                                dec_state.step_level(-10);
                            }
                            Button (
                                id: "tui_btn_inc",
                                text: "+10%",
                                size: ButtonSize::Custom,
                                grow: Fixed::ONE,
                                height: 1,
                                padding: Padding::ZERO,
                                normal_color: ColorToken::Secondary,
                                pressed_color: ColorToken::Primary,
                                text_color: ColorToken::OnSecondary
                            ) [
                                Focusable,
                            ] on Tap {
                                inc_state.step_level(10);
                            }
                        }
                    }

                    Row (
                        width: Dimension::FULL,
                        height: 1,
                        padding: Padding::horizontal(1),
                        align: AlignItems::Center,
                        justify: JustifyContent::SpaceBetween
                    ) {
                        Text (
                            "Active",
                            text_color: ColorToken::OnSurfaceVariant,
                            paragraph: LABEL_START
                        )
                        Switch (
                            id: "tui_switch",
                            on: ${ switch_val_state.active() },
                            on_color: ColorToken::Success,
                            off_color: ColorToken::Secondary,
                            thumb_color: ColorToken::OnPrimary
                        ) [
                            Focusable,
                        ] on Toggled {
                            switch_toggle_state.set_active(event.now);
                        }
                    }

                    Row (width: Dimension::FULL, height: 1, column_gap: 1) {
                        Button (
                            id: "tui_btn_mode",
                            text: "Switch Mode",
                            size: ButtonSize::Custom,
                            grow: Fixed::ONE,
                            height: 1,
                            padding: Padding::ZERO,
                            normal_color: ColorToken::Primary,
                            pressed_color: ColorToken::Secondary,
                            text_color: ColorToken::OnPrimary
                        ) [
                            Focusable,
                        ] on Tap {
                            toggle_mode_state.toggle_mode();
                        }
                        Button (
                            id: "tui_btn_active",
                            text: ${ if toggle_active_text.active() { "Pause" } else { "Wake" } },
                            size: ButtonSize::Custom,
                            width: 7,
                            height: 1,
                            padding: Padding::ZERO,
                            normal_color: ColorToken::Secondary,
                            pressed_color: ColorToken::Outline,
                            text_color: ColorToken::OnSecondary
                        ) [
                            Focusable,
                        ] on Tap {
                            toggle_active_tap.toggle_active();
                        }
                    }
                }

                Column (
                    id: "tui_editor_pane",
                    grow: Fixed::ONE,
                    bg_color: ColorToken::Surface,
                    clip_children: true
                ) {
                    Row (
                        width: Dimension::FULL,
                        height: 1,
                        shrink: 0,
                        padding: Padding::horizontal(1),
                        justify: JustifyContent::SpaceBetween,
                        bg_color: ColorToken::SurfaceVariant
                    ) {
                        Text (
                            "src/scratch.rs",
                            text_color: ColorToken::OnSurface,
                            paragraph: LABEL_START
                        )
                        Text (
                            text: ${ if wrap_badge_state.soft_wrap() { "Rust · Wrap" } else { "Rust · NoWrap" } },
                            id: "tui_wrap_badge",
                            text_color: ColorToken::OnSurfaceVariant,
                            paragraph: LABEL_END
                        )
                    }
                    CodeEditor (
                        id: "tui_code_editor",
                        grow: Fixed::ONE,
                        bg_color: ColorToken::Surface,
                        document: source_doc.clone(),
                        syntax: SyntaxLanguage::Rust,
                        soft_wrap: CodeWrap::None
                    ) [
                        EditorMarker,
                        Focusable,
                        TextInputCaret::new().with_blinking(false),
                        Scrollbar::both(),
                    ]
                }
            }

            Divider (color: ColorToken::Outline)

            // Bottom statusline synced with KeymapPlugin
            Row (
                id: "tui_footer",
                width: Dimension::FULL,
                height: 1,
                shrink: 0,
                padding: Padding::horizontal(1),
                justify: JustifyContent::SpaceBetween,
                bg_color: ColorToken::SurfaceVariant
            ) {
                Text (
                    "Tab/Arrows: Focus",
                    text_color: ColorToken::OnSurfaceVariant,
                    paragraph: LABEL_START,
                    overflow: TextOverflow::Ellipsis,
                    max_lines: 1
                )
                HelpBar (
                    id: "tui_help_bar",
                    width: 54,
                    height: 1,
                    shrink: 1,
                    min_width: 0,
                    separator: " ",
                    max_items: 4
                )
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use mirui::surface::MemoryTuiSurface;

    #[test]
    fn renders_split_tui_dashboard_and_toggles_mode() {
        let mut app = App::builder(MemoryTuiSurface::new(96, 24))
            .theme(theme())
            .build();
        setup(&mut app);
        app.try_step().expect("initial step");
        app.render().expect("initial render");

        let header = app.backend.row_text(0);
        assert!(
            header.contains("{{project-name}}"),
            "missing title in header: {header:?}"
        );
        assert!(header.contains("FLOW"), "missing FLOW badge: {header:?}");
        assert!(header.contains("LIVE"), "missing LIVE badge: {header:?}");

        let screen = app.backend.to_plain_text();
        assert!(screen.contains("72%"), "missing level readout:\n{screen}");
        assert!(
            screen.contains("pub fn status"),
            "missing CodeEditor Rust source:\n{screen}"
        );

        app.send_input(mirui::surface::InputEvent::Key {
            code: 0,
            physical: Some(PhysicalKey::KeyT),
            pressed: true,
            modifiers: Some(KeyModifiers {
                control: true,
                ..KeyModifiers::default()
            }),
            repeat: Some(false),
        });
        app.try_step().expect("step after shortcut");
        app.render().expect("render after shortcut");

        let updated_header = app.backend.row_text(0);
        assert!(
            updated_header.contains("FOCUS"),
            "Ctrl+T should toggle mode to FOCUS: {updated_header:?}"
        );
    }
}

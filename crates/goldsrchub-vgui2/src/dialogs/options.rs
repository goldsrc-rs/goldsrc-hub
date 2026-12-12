//! VGUI2 OptionsDialog ("Настройки").

use bevy::prelude::*;

use super::widgets::{
    CheckStateKey, SelectableRowKind, SliderKey, TabGroup, TextFieldKey, TrackerColors,
    VguiSelectableRow, VguiTabPane, spawn_check_button, spawn_combo_box_row, spawn_scrollbar_track,
    spawn_slider_row, spawn_tab_strip, spawn_text_entry_row,
};
use super::{DialogButtonAction, VguiDialogsModel, spawn_dialog_button, spawn_vgui_dialog_shell};
use crate::contracts::{BindChangeEvent, LiveCvarView, VguiDialogState};
use crate::scheme::VguiSchemes;
use crate::{VguiWindowKind, spawn_vgui_bevel_borders};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OptionsTab {
    Multiplayer,
    #[default]
    Keyboard,
    Mouse,
    Audio,
    Video,
    Voice,
}

impl OptionsTab {
    #[must_use]
    pub const fn from_index(idx: usize) -> Self {
        match idx {
            0 => Self::Multiplayer,
            2 => Self::Mouse,
            3 => Self::Audio,
            4 => Self::Video,
            5 => Self::Voice,
            _ => Self::Keyboard,
        }
    }

    #[must_use]
    pub const fn to_index(self) -> usize {
        match self {
            Self::Multiplayer => 0,
            Self::Keyboard => 1,
            Self::Mouse => 2,
            Self::Audio => 3,
            Self::Video => 4,
            Self::Voice => 5,
        }
    }
}

#[derive(Debug, Clone)]
pub struct KeyBindRowState {
    pub context: String,
    pub action: String,
    pub label: &'static str,
    pub trigger: String,
}

#[derive(Component)]
pub struct VguiOptionsDialogRoot;

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiKeyBindCell {
    pub row_idx: usize,
    pub is_key_col: bool,
}

#[derive(Component)]
pub struct VguiKeyBindCaptureHint;

pub(super) fn default_cs16_bind_rows() -> Vec<KeyBindRowState> {
    vec![
        KeyBindRowState {
            context: "in_game".into(),
            action: "+forward".into(),
            label: "Вперед",
            trigger: "W".into(),
        },
        KeyBindRowState {
            context: "in_game".into(),
            action: "+back".into(),
            label: "Назад",
            trigger: "S".into(),
        },
        KeyBindRowState {
            context: "in_game".into(),
            action: "+moveleft".into(),
            label: "Шаг влево",
            trigger: "A".into(),
        },
        KeyBindRowState {
            context: "in_game".into(),
            action: "+moveright".into(),
            label: "Шаг вправо",
            trigger: "D".into(),
        },
        KeyBindRowState {
            context: "in_game".into(),
            action: "+jump".into(),
            label: "Прыжок",
            trigger: "Space".into(),
        },
        KeyBindRowState {
            context: "in_game".into(),
            action: "+duck".into(),
            label: "Присесть",
            trigger: "ControlLeft".into(),
        },
        KeyBindRowState {
            context: "in_game".into(),
            action: "+attack".into(),
            label: "Основной огонь",
            trigger: "Mouse1".into(),
        },
        KeyBindRowState {
            context: "in_game".into(),
            action: "+attack2".into(),
            label: "Доп. огонь / Зум",
            trigger: "Mouse2".into(),
        },
        KeyBindRowState {
            context: "in_game".into(),
            action: "+reload".into(),
            label: "Перезарядка",
            trigger: "R".into(),
        },
        KeyBindRowState {
            context: "in_game".into(),
            action: "+use".into(),
            label: "Использовать",
            trigger: "E".into(),
        },
        KeyBindRowState {
            context: "in_game".into(),
            action: "drop".into(),
            label: "Выбросить оружие",
            trigger: "G".into(),
        },
        KeyBindRowState {
            context: "in_game".into(),
            action: "buy".into(),
            label: "Меню покупок",
            trigger: "B".into(),
        },
        KeyBindRowState {
            context: "in_game".into(),
            action: "chooseteam".into(),
            label: "Выбор команды",
            trigger: "M".into(),
        },
        KeyBindRowState {
            context: "in_game".into(),
            action: "+showscores".into(),
            label: "Таблица счета",
            trigger: "Tab".into(),
        },
    ]
}

#[allow(clippy::too_many_lines)]
pub(super) fn spawn_options_dialog(
    commands: &mut Commands,
    schemes: &VguiSchemes,
    font: Handle<Font>,
) {
    let c = TrackerColors::from_schemes(schemes);
    let (opt_root, opt_body) = spawn_vgui_dialog_shell(
        commands,
        schemes,
        font.clone(),
        VguiWindowKind::Options,
        "Настройки",
        Vec2::new(140.0, 90.0),
        Vec2::new(560.0, 430.0),
        Vec2::new(560.0, 430.0),
        94,
        false,
    );
    commands.entity(opt_root).insert(VguiOptionsDialogRoot);

    let bind_count = default_cs16_bind_rows().len();

    commands.entity(opt_body).with_children(|body| {
        spawn_tab_strip(
            body,
            &c,
            &font,
            TabGroup::Options,
            &[
                "Мультиплеер",
                "Клавиатура",
                "Мышь",
                "Звук",
                "Видео",
                "Голос",
            ],
        );

        // PropertySheet container
        body.spawn((
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(c.ctrl_bg),
        ))
        .with_children(|sheet| {
            spawn_vgui_bevel_borders(sheet, c.bright, c.dark);

            // Tab 0: Мультиплеер
            sheet
                .spawn((
                    VguiTabPane {
                        group: TabGroup::Options,
                        index: 0,
                    },
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(12.0),
                        ..default()
                    },
                ))
                .with_children(|tab| {
                    spawn_text_entry_row(
                        tab,
                        &c,
                        &font,
                        "Имя игрока",
                        TextFieldKey::OptionsPlayerName,
                        true,
                        220.0,
                    );
                    spawn_combo_box_row(
                        tab,
                        &c,
                        &font,
                        "Размер прицела",
                        TextFieldKey::ComboCrosshairSize,
                        DialogButtonAction::CycleCrosshairSize,
                        220.0,
                    );
                    spawn_check_button(
                        tab,
                        &c,
                        &font,
                        "Прозрачный прицел",
                        CheckStateKey::CrosshairTranslucent,
                        DialogButtonAction::ToggleCrosshairTranslucent,
                    );
                    spawn_check_button(
                        tab,
                        &c,
                        &font,
                        "Оружие в правой руке",
                        CheckStateKey::RightHand,
                        DialogButtonAction::ToggleRightHand,
                    );
                });

            // Tab 1: Клавиатура (2-column selectable keybind list)
            sheet
                .spawn((
                    VguiTabPane {
                        group: TabGroup::Options,
                        index: 1,
                    },
                    Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        ..default()
                    },
                ))
                .with_children(|tab| {
                    tab.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            flex_grow: 1.0,
                            flex_direction: FlexDirection::Row,
                            ..default()
                        },
                        BackgroundColor(c.list_bg),
                    ))
                    .with_children(|list_wrap| {
                        spawn_vgui_bevel_borders(list_wrap, c.dark, c.bright);

                        list_wrap
                            .spawn(Node {
                                flex_grow: 1.0,
                                height: Val::Percent(100.0),
                                flex_direction: FlexDirection::Column,
                                overflow: Overflow::clip_y(),
                                ..default()
                            })
                            .with_children(|table| {
                                // Header row
                                table
                                    .spawn((
                                        Node {
                                            width: Val::Percent(100.0),
                                            height: Val::Px(22.0),
                                            flex_direction: FlexDirection::Row,
                                            ..default()
                                        },
                                        BackgroundColor(c.ctrl_bg),
                                    ))
                                    .with_children(|hdr| {
                                        for (label, pct) in [("Действие", 65.0), ("Клавиша", 35.0)]
                                        {
                                            hdr.spawn((
                                                Node {
                                                    width: Val::Percent(pct),
                                                    height: Val::Percent(100.0),
                                                    padding: UiRect::horizontal(Val::Px(6.0)),
                                                    align_items: AlignItems::Center,
                                                    ..default()
                                                },
                                                BackgroundColor(c.ctrl_bg),
                                            ))
                                            .with_children(|cell| {
                                                spawn_vgui_bevel_borders(cell, c.bright, c.dark);
                                                cell.spawn((
                                                    Text::new(label),
                                                    TextFont {
                                                        font: font.clone(),
                                                        font_size: 11.0,
                                                        font_smoothing:
                                                            bevy::text::FontSmoothing::None,
                                                    },
                                                    TextColor(c.text),
                                                ));
                                            });
                                        }
                                    });

                                for row_idx in 0..bind_count {
                                    table
                                        .spawn((
                                            VguiSelectableRow {
                                                kind: SelectableRowKind::KeyBind,
                                                index: row_idx,
                                            },
                                            Button,
                                            Node {
                                                width: Val::Percent(100.0),
                                                height: Val::Px(19.0),
                                                flex_direction: FlexDirection::Row,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            BackgroundColor(Color::NONE),
                                        ))
                                        .with_children(|row| {
                                            for (is_key_col, pct) in [(false, 65.0), (true, 35.0)] {
                                                row.spawn(Node {
                                                    width: Val::Percent(pct),
                                                    height: Val::Percent(100.0),
                                                    padding: UiRect::horizontal(Val::Px(6.0)),
                                                    align_items: AlignItems::Center,
                                                    ..default()
                                                })
                                                .with_children(|cell| {
                                                    cell.spawn((
                                                        VguiKeyBindCell {
                                                            row_idx,
                                                            is_key_col,
                                                        },
                                                        Text::new(""),
                                                        TextFont {
                                                            font: font.clone(),
                                                            font_size: 11.0,
                                                            font_smoothing:
                                                                bevy::text::FontSmoothing::None,
                                                        },
                                                        TextColor(c.text),
                                                    ));
                                                });
                                            }
                                        });
                                }
                            });

                        spawn_scrollbar_track(list_wrap, &c);
                    });

                    tab.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            VguiKeyBindCaptureHint,
                            Text::new(""),
                            TextFont {
                                font: font.clone(),
                                font_size: 11.0,
                                font_smoothing: bevy::text::FontSmoothing::None,
                            },
                            TextColor(c.gold),
                        ));
                        row.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|btns| {
                            spawn_dialog_button(
                                btns,
                                schemes,
                                font.clone(),
                                "Изменить клавишу",
                                DialogButtonAction::RebindSelectedAction,
                            );
                            spawn_dialog_button(
                                btns,
                                schemes,
                                font.clone(),
                                "Очистить",
                                DialogButtonAction::ClearSelectedBind,
                            );
                        });
                    });
                });

            // Tab 2: Мышь
            sheet
                .spawn((
                    VguiTabPane {
                        group: TabGroup::Options,
                        index: 2,
                    },
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(12.0),
                        ..default()
                    },
                ))
                .with_children(|tab| {
                    spawn_slider_row(
                        tab,
                        &c,
                        &font,
                        "Чувствительность мыши",
                        SliderKey::Sensitivity,
                        0.2,
                        20.0,
                    );
                    spawn_check_button(
                        tab,
                        &c,
                        &font,
                        "Прямой ввод мыши (Raw Input)",
                        CheckStateKey::RawInput,
                        DialogButtonAction::ToggleRawInput,
                    );
                    spawn_check_button(
                        tab,
                        &c,
                        &font,
                        "Фильтрация мыши (m_filter)",
                        CheckStateKey::MouseFilter,
                        DialogButtonAction::ToggleMouseFilter,
                    );
                });

            // Tab 3: Звук
            sheet
                .spawn((
                    VguiTabPane {
                        group: TabGroup::Options,
                        index: 3,
                    },
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(14.0),
                        ..default()
                    },
                ))
                .with_children(|tab| {
                    spawn_slider_row(
                        tab,
                        &c,
                        &font,
                        "Громкость эффектов",
                        SliderKey::Volume,
                        0.0,
                        1.0,
                    );
                    spawn_slider_row(
                        tab,
                        &c,
                        &font,
                        "Громкость музыки MP3",
                        SliderKey::MusicVolume,
                        0.0,
                        1.0,
                    );
                });

            // Tab 4: Видео
            sheet
                .spawn((
                    VguiTabPane {
                        group: TabGroup::Options,
                        index: 4,
                    },
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(12.0),
                        ..default()
                    },
                ))
                .with_children(|tab| {
                    spawn_combo_box_row(
                        tab,
                        &c,
                        &font,
                        "Разрешение",
                        TextFieldKey::ComboResolution,
                        DialogButtonAction::CycleResolution,
                        200.0,
                    );
                    spawn_check_button(
                        tab,
                        &c,
                        &font,
                        "Полноэкранный режим",
                        CheckStateKey::Fullscreen,
                        DialogButtonAction::ToggleFullscreen,
                    );
                    spawn_slider_row(tab, &c, &font, "Гамма", SliderKey::Gamma, 0.5, 3.0);
                });

            // Tab 5: Голос
            sheet
                .spawn((
                    VguiTabPane {
                        group: TabGroup::Options,
                        index: 5,
                    },
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(12.0),
                        ..default()
                    },
                ))
                .with_children(|tab| {
                    spawn_check_button(
                        tab,
                        &c,
                        &font,
                        "Включить голосовой чат",
                        CheckStateKey::VoiceEnable,
                        DialogButtonAction::ToggleVoiceEnable,
                    );
                    spawn_slider_row(
                        tab,
                        &c,
                        &font,
                        "Громкость приема",
                        SliderKey::VoiceReceive,
                        0.0,
                        1.0,
                    );
                });
        });

        // Bottom-right OK, Отмена, Применить
        body.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::FlexEnd,
            column_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|row| {
            spawn_dialog_button(
                row,
                schemes,
                font.clone(),
                "OK",
                DialogButtonAction::CloseOptions,
            );
            spawn_dialog_button(
                row,
                schemes,
                font.clone(),
                "Отмена",
                DialogButtonAction::CloseOptions,
            );
            spawn_dialog_button(
                row,
                schemes,
                font,
                "Применить",
                DialogButtonAction::ApplyOptions,
            );
        });
    });
}

pub(super) fn handle_options_action(
    action: DialogButtonAction,
    model: &mut VguiDialogsModel,
    cvars: &mut LiveCvarView,
    dialogs: &mut VguiDialogState,
    bind_events: &mut EventWriter<BindChangeEvent>,
) -> Option<DialogButtonAction> {
    match action {
        DialogButtonAction::SelectOptionsTab(tab) => model.options_tab = tab,
        DialogButtonAction::RebindSelectedAction => {
            model.options_tab = OptionsTab::Keyboard;
            model.capturing_bind_idx = Some(model.selected_bind_idx);
        }
        DialogButtonAction::ClearSelectedBind => {
            if let Some(row) = model.key_binds.get_mut(model.selected_bind_idx) {
                row.trigger.clear();
                bind_events.send(BindChangeEvent {
                    context: row.context.clone(),
                    action: row.action.clone(),
                    trigger: String::new(),
                });
            }
        }
        DialogButtonAction::ToggleRawInput => cvars.m_rawinput = !cvars.m_rawinput,
        DialogButtonAction::ToggleMouseFilter => cvars.m_filter = !cvars.m_filter,
        DialogButtonAction::CycleResolution => {
            (cvars.width, cvars.height) = match (cvars.width, cvars.height) {
                (800, 600) => (1024, 768),
                (1024, 768) => (1280, 720),
                (1280, 720) => (1920, 1080),
                _ => (800, 600),
            };
        }
        DialogButtonAction::ToggleFullscreen => cvars.fullscreen = !cvars.fullscreen,
        DialogButtonAction::ToggleRightHand => cvars.cl_righthand = !cvars.cl_righthand,
        DialogButtonAction::CycleCrosshairSize => {
            cvars.cl_crosshair_size = match cvars.cl_crosshair_size.as_str() {
                "auto" => "small".to_string(),
                "small" => "medium".to_string(),
                "medium" => "large".to_string(),
                _ => "auto".to_string(),
            };
        }
        DialogButtonAction::ToggleCrosshairTranslucent => {
            cvars.cl_crosshair_translucent = !cvars.cl_crosshair_translucent;
        }
        DialogButtonAction::ToggleVoiceEnable => model.voice_enabled = !model.voice_enabled,
        DialogButtonAction::ApplyOptions => {}
        DialogButtonAction::CloseOptions => dialogs.options_open = false,
        other => return Some(other),
    }
    None
}

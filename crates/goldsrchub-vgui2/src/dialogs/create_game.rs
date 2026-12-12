//! VGUI2 CreateMultiplayerGameDialog ("Новая игра").

use bevy::prelude::*;

use super::widgets::{
    CheckStateKey, TabGroup, TextFieldKey, TrackerColors, VguiTabPane, spawn_check_button,
    spawn_combo_box_row, spawn_radio_button, spawn_tab_strip, spawn_text_entry_row,
};
use super::{DialogButtonAction, VguiDialogsModel, spawn_dialog_button, spawn_vgui_dialog_shell};
use crate::contracts::{LoadMapRequestEvent, VguiDialogState};
use crate::scheme::VguiSchemes;
use crate::{VguiWindowKind, spawn_vgui_bevel_borders};

#[derive(Component)]
pub struct VguiCreateGameDialogRoot;

#[allow(clippy::too_many_lines)]
pub(super) fn spawn_create_game_dialog(
    commands: &mut Commands,
    schemes: &VguiSchemes,
    font: Handle<Font>,
) {
    let c = TrackerColors::from_schemes(schemes);
    let (cg_root, cg_body) = spawn_vgui_dialog_shell(
        commands,
        schemes,
        font.clone(),
        VguiWindowKind::CreateGame,
        "Новая игра",
        Vec2::new(180.0, 120.0),
        Vec2::new(430.0, 360.0),
        Vec2::new(430.0, 360.0),
        95,
        false,
    );
    commands.entity(cg_root).insert(VguiCreateGameDialogRoot);

    commands.entity(cg_body).with_children(|body| {
        spawn_tab_strip(
            body,
            &c,
            &font,
            TabGroup::CreateGame,
            &["Карта", "Настройка игры"],
        );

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

            // Tab 0: Карта
            sheet
                .spawn((
                    VguiTabPane {
                        group: TabGroup::CreateGame,
                        index: 0,
                    },
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(10.0),
                        ..default()
                    },
                ))
                .with_children(|tab| {
                    spawn_combo_box_row(
                        tab,
                        &c,
                        &font,
                        "Карта",
                        TextFieldKey::ComboMapName,
                        DialogButtonAction::NextMap,
                        220.0,
                    );
                    spawn_check_button(
                        tab,
                        &c,
                        &font,
                        "Включить ботов в эту игру",
                        CheckStateKey::CreateEnableBots,
                        DialogButtonAction::ToggleEnableBots,
                    );
                    spawn_text_entry_row(
                        tab,
                        &c,
                        &font,
                        "Число ботов",
                        TextFieldKey::CreateBotCount,
                        true,
                        90.0,
                    );

                    // Сложность radio group
                    tab.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        margin: UiRect::top(Val::Px(4.0)),
                        ..default()
                    })
                    .with_children(|grp| {
                        grp.spawn((
                            Text::new("Сложность"),
                            TextFont {
                                font: font.clone(),
                                font_size: 12.0,
                                font_smoothing: bevy::text::FontSmoothing::None,
                            },
                            TextColor(c.text),
                        ));
                        for (idx, label) in ["Легкая", "Средняя", "Тяжелая", "Эксперт"]
                            .iter()
                            .enumerate()
                        {
                            spawn_radio_button(
                                grp,
                                &c,
                                &font,
                                label,
                                idx,
                                DialogButtonAction::SelectBotDifficulty(idx),
                            );
                        }
                    });
                });

            // Tab 1: Настройка игры
            sheet
                .spawn((
                    VguiTabPane {
                        group: TabGroup::CreateGame,
                        index: 1,
                    },
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(10.0),
                        ..default()
                    },
                ))
                .with_children(|tab| {
                    spawn_text_entry_row(
                        tab,
                        &c,
                        &font,
                        "Имя сервера",
                        TextFieldKey::CreateHostname,
                        true,
                        210.0,
                    );
                    spawn_text_entry_row(
                        tab,
                        &c,
                        &font,
                        "Макс. игроков",
                        TextFieldKey::CreateMaxPlayers,
                        true,
                        210.0,
                    );
                    spawn_text_entry_row(
                        tab,
                        &c,
                        &font,
                        "Пароль",
                        TextFieldKey::CreatePassword,
                        true,
                        210.0,
                    );
                    spawn_check_button(
                        tab,
                        &c,
                        &font,
                        "Локальная сеть",
                        CheckStateKey::CreateSvLan,
                        DialogButtonAction::ToggleLan,
                    );
                });
        });

        // Bottom-right Запуск, Отмена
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
                "Запуск",
                DialogButtonAction::StartNewGame,
            );
            spawn_dialog_button(
                row,
                schemes,
                font,
                "Отмена",
                DialogButtonAction::CancelCreateGame,
            );
        });
    });
}

pub(super) fn handle_create_game_action(
    action: DialogButtonAction,
    model: &mut VguiDialogsModel,
    dialogs: &mut VguiDialogState,
    map_events: &mut EventWriter<LoadMapRequestEvent>,
) -> Option<DialogButtonAction> {
    match action {
        DialogButtonAction::NextMap => {
            if !model.available_maps.is_empty() {
                model.selected_map_idx = (model.selected_map_idx + 1) % model.available_maps.len();
            }
        }
        DialogButtonAction::ToggleEnableBots => {
            model.create_bots_enabled = !model.create_bots_enabled;
        }
        DialogButtonAction::SelectBotDifficulty(idx) => model.create_bot_difficulty = idx.min(3),
        DialogButtonAction::ToggleLan => model.create_sv_lan = !model.create_sv_lan,
        DialogButtonAction::StartNewGame => {
            let map_name = model
                .available_maps
                .get(model.selected_map_idx)
                .cloned()
                .unwrap_or_else(|| "de_dust2".to_string());
            let max_players = model
                .create_max_players_text
                .trim()
                .parse::<u8>()
                .unwrap_or(16)
                .clamp(2, 32);
            map_events.send(LoadMapRequestEvent {
                map_name,
                hostname: model.create_hostname.clone(),
                max_players,
                password: model.create_password.clone(),
                sv_lan: model.create_sv_lan,
            });
            dialogs.create_game_open = false;
        }
        DialogButtonAction::CancelCreateGame => dialogs.create_game_open = false,
        other => return Some(other),
    }
    None
}

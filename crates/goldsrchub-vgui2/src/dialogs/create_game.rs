//! VGUI2 CreateMultiplayerGameDialog ("Новая игра").

use bevy::prelude::*;

use super::widgets::{
    CheckStateKey, TabGroup, TextFieldKey, TrackerColors, VguiTabPane, spawn_tab_strip,
};
use super::{DialogButtonAction, VguiDialogsModel, spawn_dialog_button, spawn_vgui_dialog_shell};
use crate::contracts::{LoadMapRequestEvent, VguiDialogState, VguiSearchPaths};
use crate::res_engine::{
    ResControlBinding, load_res_controls_or_fallback, spawn_res_page_controls,
};
use crate::scheme::VguiSchemes;
use crate::vdf::VguiLocalization;
use crate::{VguiWindowKind, spawn_vgui_bevel_borders};

#[derive(Component)]
pub struct VguiCreateGameDialogRoot;

#[allow(clippy::too_many_lines)]
pub(super) fn spawn_create_game_dialog(
    commands: &mut Commands,
    schemes: &VguiSchemes,
    loc: &VguiLocalization,
    search_paths: Option<&VguiSearchPaths>,
    font: Handle<Font>,
) {
    let c = TrackerColors::from_schemes(schemes);
    let (cg_root, cg_body) = spawn_vgui_dialog_shell(
        commands,
        schemes,
        font.clone(),
        VguiWindowKind::CreateGame,
        loc.resolve("#GameUI_CreateMultiplayerGame"),
        Vec2::new(180.0, 90.0),
        Vec2::new(368.0, 468.0),
        Vec2::new(368.0, 468.0),
        95,
        false,
    );
    commands.entity(cg_root).insert(VguiCreateGameDialogRoot);

    let server_specs =
        load_res_controls_or_fallback("resource/CreateMultiplayerGameServerPage.res", search_paths);
    let gameplay_specs = load_res_controls_or_fallback(
        "resource/CreateMultiplayerGameGameplayPage.res",
        search_paths,
    );
    let bot_specs =
        load_res_controls_or_fallback("resource/CreateMultiplayerGameBotPage.res", search_paths);

    commands.entity(cg_body).with_children(|body| {
        spawn_tab_strip(
            body,
            &c,
            &font,
            TabGroup::CreateGame,
            &["Карта", "Настройка игры", "Настройка ботов"],
        );

        body.spawn((
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(4.0)),
                ..default()
            },
            BackgroundColor(c.ctrl_bg),
        ))
        .with_children(|sheet| {
            spawn_vgui_bevel_borders(sheet, c.bright, c.dark);

            // Tab 0: Карта (CreateMultiplayerGameServerPage.res)
            sheet
                .spawn((
                    VguiTabPane {
                        group: TabGroup::CreateGame,
                        index: 0,
                    },
                    Node {
                        width: Val::Px(338.0),
                        height: Val::Px(356.0),
                        ..default()
                    },
                ))
                .with_children(|tab| {
                    spawn_res_page_controls(
                        tab,
                        &server_specs,
                        Vec2::new(338.0, 356.0),
                        &c,
                        &font,
                        loc,
                        |spec| match spec.field_name.as_str() {
                            "MapList" => ResControlBinding::ComboBox {
                                key: TextFieldKey::ComboMapName,
                                action: DialogButtonAction::ToggleCombo(TextFieldKey::ComboMapName),
                            },
                            "EnableBotsCheck" => ResControlBinding::CheckButton {
                                key: CheckStateKey::CreateEnableBots,
                                action: DialogButtonAction::ToggleEnableBots,
                            },
                            "BotQuotaCombo" => ResControlBinding::TextEntry {
                                key: TextFieldKey::CreateBotCount,
                                editable: true,
                            },
                            "SkillLevelEasy" => ResControlBinding::RadioButton {
                                index: 0,
                                action: DialogButtonAction::SelectBotDifficulty(0),
                            },
                            "SkillLevelNormal" => ResControlBinding::RadioButton {
                                index: 1,
                                action: DialogButtonAction::SelectBotDifficulty(1),
                            },
                            "SkillLevelHard" => ResControlBinding::RadioButton {
                                index: 2,
                                action: DialogButtonAction::SelectBotDifficulty(2),
                            },
                            "SkillLevelExpert" => ResControlBinding::RadioButton {
                                index: 3,
                                action: DialogButtonAction::SelectBotDifficulty(3),
                            },
                            _ => ResControlBinding::Static,
                        },
                    );
                });

            // Tab 1: Настройка игры (CreateMultiplayerGameGameplayPage.res)
            sheet
                .spawn((
                    VguiTabPane {
                        group: TabGroup::CreateGame,
                        index: 1,
                    },
                    Node {
                        width: Val::Px(338.0),
                        height: Val::Px(356.0),
                        ..default()
                    },
                ))
                .with_children(|tab| {
                    let has_explicit_entries = gameplay_specs
                        .iter()
                        .any(|s| s.field_name == "HostnameEntry");
                    let specs_to_spawn = if has_explicit_entries {
                        gameplay_specs.clone()
                    } else {
                        load_res_controls_or_fallback(
                            "resource/CreateMultiplayerGameGameplayPage.res",
                            None,
                        )
                    };
                    spawn_res_page_controls(
                        tab,
                        &specs_to_spawn,
                        Vec2::new(338.0, 356.0),
                        &c,
                        &font,
                        loc,
                        |spec| match spec.field_name.as_str() {
                            "HostnameEntry" => ResControlBinding::TextEntry {
                                key: TextFieldKey::CreateHostname,
                                editable: true,
                            },
                            "MaxPlayersEntry" => ResControlBinding::TextEntry {
                                key: TextFieldKey::CreateMaxPlayers,
                                editable: true,
                            },
                            "PasswordEntry" => ResControlBinding::TextEntry {
                                key: TextFieldKey::CreatePassword,
                                editable: true,
                            },
                            "LanCheck" => ResControlBinding::CheckButton {
                                key: CheckStateKey::CreateSvLan,
                                action: DialogButtonAction::ToggleLan,
                            },
                            _ => ResControlBinding::Static,
                        },
                    );
                });

            // Tab 2: Настройка ботов (CreateMultiplayerGameBotPage.res)
            sheet
                .spawn((
                    VguiTabPane {
                        group: TabGroup::CreateGame,
                        index: 2,
                    },
                    Node {
                        width: Val::Px(338.0),
                        height: Val::Px(356.0),
                        ..default()
                    },
                ))
                .with_children(|tab| {
                    spawn_res_page_controls(
                        tab,
                        &bot_specs,
                        Vec2::new(338.0, 356.0),
                        &c,
                        &font,
                        loc,
                        |spec| {
                            let bit = match spec.field_name.as_str() {
                                "BotJoinAfterPlayerCheck" => Some(0),
                                "BotDeferToHumanCheck" => Some(1),
                                "BotAllowRogueCheck" => Some(2),
                                "BotAllowPistolsCheck" => Some(3),
                                "BotAllowShotgunsCheck" => Some(4),
                                "BotAllowSubmachineGunsCheck" => Some(5),
                                "BotAllowRiflesCheck" => Some(6),
                                "BotAllowMachineGunsCheck" => Some(7),
                                "BotAllowSnipersCheck" => Some(8),
                                "BotAllowGrenadesCheck" => Some(9),
                                "BotAllowShieldCheck" => Some(10),
                                _ => None,
                            };
                            bit.map_or_else(
                                || {
                                    if spec.control_name == "ComboBox"
                                        || spec.control_name == "TextEntry"
                                    {
                                        ResControlBinding::Skip
                                    } else {
                                        ResControlBinding::Static
                                    }
                                },
                                |b| ResControlBinding::CheckButton {
                                    key: CheckStateKey::BotFlag(b),
                                    action: DialogButtonAction::ToggleBotFlag(b),
                                },
                            )
                        },
                    );
                });
        });

        // Bottom-right Запуск, Отмена
        body.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::FlexEnd,
            column_gap: Val::Px(6.0),
            margin: UiRect::new(Val::Px(0.0), Val::Px(0.0), Val::Px(6.0), Val::Px(2.0)),
            ..default()
        })
        .with_children(|row| {
            spawn_dialog_button(
                row,
                schemes,
                font.clone(),
                loc.resolve("#GameUI_Start"),
                DialogButtonAction::StartNewGame,
            );
            spawn_dialog_button(
                row,
                schemes,
                font,
                loc.resolve("#GameUI_Cancel"),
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
        DialogButtonAction::ToggleBotFlag(bit) => {
            model.create_bot_flags ^= 1u16 << (bit.min(15));
        }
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

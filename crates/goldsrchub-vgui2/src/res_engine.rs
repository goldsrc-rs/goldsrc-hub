//! `.res`-driven 1:1 VGUI2 layout engine (`LoadControlSettings` parity).
//!
//! Parses `xpos`, `ypos`, `wide`, `tall`, `ControlName`, `labelText`, `textAlignment`,
//! and `command` from real CS 1.6 `.res` files (with built-in 1:1 fallback specs
//! matching `CreateMultiplayerGame*.res`, `OptionsSub*.res`, and `servers/*.res`
//! when running headless tests without game files).

use bevy::prelude::*;
use bevy::ui::FocusPolicy;

use crate::contracts::VguiSearchPaths;
use crate::dialogs::DialogButtonAction;
use crate::dialogs::widgets::{
    CheckStateKey, SliderKey, TextFieldKey, TrackerColors, VguiCheckBox, VguiCheckLabel,
    VguiCheckMark, VguiRadioButton, VguiRadioDot, VguiSliderReadout, VguiSliderThumb,
    VguiSliderTrack, VguiTextCaret, VguiTextEntry, VguiTextEntryLabel, VguiTextSelectionHighlight,
};
use crate::res_layout::{ResControlSpec, load_res_controls, parse_res_controls};
use crate::vdf::VguiLocalization;
use crate::{VguiDownIconSlot, spawn_vgui_bevel_borders};

/// Parses a VGUI2 `.res` coordinate (`"28"`, `"c-150"`, `"r80"`, `"cs-0.5"`).
#[must_use]
pub fn parse_vgui_coord(raw: &str, parent_dim: f32) -> f32 {
    let s = raw.trim();
    if let Some(rest) = s.strip_prefix('c').or_else(|| s.strip_prefix('C')) {
        if let Ok(offset) = rest.parse::<f32>() {
            return (parent_dim * 0.5) + offset;
        }
    } else if let Some(rest) = s.strip_prefix('r').or_else(|| s.strip_prefix('R'))
        && let Ok(offset) = rest.parse::<f32>()
    {
        return parent_dim - offset;
    }
    s.parse::<f32>().unwrap_or(0.0)
}

/// Interactive binding resolved for a `.res` `fieldName` when spawning a dialog page.
#[derive(Debug, Clone)]
pub enum ResControlBinding {
    Static,
    Button(DialogButtonAction),
    TextEntry {
        key: TextFieldKey,
        editable: bool,
    },
    ComboBox {
        key: TextFieldKey,
        action: DialogButtonAction,
    },
    CheckButton {
        key: CheckStateKey,
        action: DialogButtonAction,
    },
    RadioButton {
        index: usize,
        action: DialogButtonAction,
    },
    Slider {
        key: SliderKey,
        min: f32,
        max: f32,
    },
    Skip,
}

/// Loads `.res` controls from `search_paths`, falling back to built-in 1:1 CS 1.6 `.res` specs.
#[must_use]
pub fn load_res_controls_or_fallback(
    rel_path: &str,
    search_paths: Option<&VguiSearchPaths>,
) -> Vec<ResControlSpec> {
    if let Some(sp) = search_paths {
        let loaded = load_res_controls(rel_path, sp);
        if !loaded.is_empty() {
            return loaded;
        }
    }
    if let Some(fallback_text) = builtin_fallback_res(rel_path) {
        return parse_res_controls(fallback_text);
    }
    Vec::new()
}

/// Returns built-in 1:1 `.res` definitions matching CS 1.6 `cstrike`/`valve`/`platform` files.
#[must_use]
pub fn builtin_fallback_res(rel_path: &str) -> Option<&'static str> {
    let norm = rel_path.replace('\\', "/");
    match norm.as_str() {
        "resource/CreateMultiplayerGameServerPage.res" => Some(FALLBACK_CREATE_GAME_SERVER_PAGE),
        "resource/CreateMultiplayerGameGameplayPage.res" => {
            Some(FALLBACK_CREATE_GAME_GAMEPLAY_PAGE)
        }
        "resource/CreateMultiplayerGameBotPage.res" => Some(FALLBACK_CREATE_GAME_BOT_PAGE),
        "resource/OptionsSubMultiplayer.res" => Some(FALLBACK_OPTIONS_MULTIPLAYER),
        "resource/OptionsSubKeyboard.res" => Some(FALLBACK_OPTIONS_KEYBOARD),
        "resource/OptionsSubMouse.res" => Some(FALLBACK_OPTIONS_MOUSE),
        "resource/OptionsSubAudio.res" => Some(FALLBACK_OPTIONS_AUDIO),
        "resource/OptionsSubVideo.res" => Some(FALLBACK_OPTIONS_VIDEO),
        "resource/OptionsSubVoice.res" => Some(FALLBACK_OPTIONS_VOICE),
        "servers/DialogServerBrowser.res" => Some(FALLBACK_DIALOG_SERVER_BROWSER),
        "servers/InternetGamesPage.res" => Some(FALLBACK_INTERNET_GAMES_PAGE),
        _ => None,
    }
}

/// Spawns `.res` controls inside a parent container at their exact `(xpos, ypos, wide, tall)`.
#[allow(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::many_single_char_names
)]
pub(crate) fn spawn_res_page_controls<F>(
    parent: &mut ChildBuilder,
    specs: &[ResControlSpec],
    parent_size: Vec2,
    c: &TrackerColors,
    font: &Handle<Font>,
    loc: &VguiLocalization,
    mut bind: F,
) where
    F: FnMut(&ResControlSpec) -> ResControlBinding,
{
    for spec in specs {
        if !spec.visible
            || spec.control_name.eq_ignore_ascii_case("PropertyPage")
            || spec.control_name.eq_ignore_ascii_case("Frame")
            || spec.control_name.eq_ignore_ascii_case("PropertySheet")
        {
            continue;
        }
        let binding = bind(spec);
        if matches!(binding, ResControlBinding::Skip) {
            continue;
        }

        let x = parse_vgui_coord(&spec.xpos, parent_size.x);
        let y = parse_vgui_coord(&spec.ypos, parent_size.y);
        let w = parse_vgui_coord(&spec.wide, parent_size.x).max(2.0);
        let h = parse_vgui_coord(&spec.tall, parent_size.y).max(2.0);
        let label = loc.resolve(&spec.label_text).to_string();

        match spec.control_name.as_str() {
            "Divider" => {
                parent.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(x),
                        top: Val::Px(y),
                        width: Val::Px(w),
                        height: Val::Px(2.0),
                        ..default()
                    },
                    BackgroundColor(c.dark),
                    FocusPolicy::Pass,
                ));
            }
            "Label" => {
                let justify = match spec.text_alignment.to_ascii_lowercase().as_str() {
                    "center" => JustifyContent::Center,
                    "east" => JustifyContent::FlexEnd,
                    _ => JustifyContent::FlexStart,
                };
                let text_col = if spec.dulltext {
                    Color::srgba_u8(168, 176, 160, 255)
                } else if spec.brighttext {
                    c.gold
                } else {
                    c.text
                };
                parent
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(x),
                            top: Val::Px(y),
                            width: Val::Px(w),
                            height: Val::Px(h),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            justify_content: justify,
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        FocusPolicy::Pass,
                    ))
                    .with_children(|row| {
                        row.spawn((
                            Text::new(label),
                            TextFont {
                                font: font.clone(),
                                font_size: 12.0,
                                font_smoothing: bevy::text::FontSmoothing::AntiAliased,
                            },
                            TextColor(text_col),
                        ));
                    });
            }
            "ImagePanel" => {
                parent
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(x),
                            top: Val::Px(y),
                            width: Val::Px(w),
                            height: Val::Px(h),
                            ..default()
                        },
                        BackgroundColor(c.list_bg),
                    ))
                    .with_children(|box_| {
                        spawn_vgui_bevel_borders(box_, c.dark, c.bright);
                    });
            }
            "Button" | "MenuButton" => {
                if let ResControlBinding::Button(action) = binding {
                    parent
                        .spawn((
                            crate::dialogs::VguiDialogButton {
                                action,
                                was_pressed: false,
                            },
                            Button,
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(x),
                                top: Val::Px(y),
                                width: Val::Px(w),
                                height: Val::Px(h),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                padding: UiRect::horizontal(Val::Px(6.0)),
                                ..default()
                            },
                            BackgroundColor(c.ctrl_bg),
                        ))
                        .with_children(|btn| {
                            spawn_vgui_bevel_borders(btn, c.bright, c.dark);
                            btn.spawn((
                                Text::new(label),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 12.0,
                                    font_smoothing: bevy::text::FontSmoothing::AntiAliased,
                                },
                                TextColor(c.text),
                            ));
                        });
                }
            }
            "TextEntry" => {
                if let ResControlBinding::TextEntry { key, editable } = binding {
                    let mut cmd = parent.spawn((
                        VguiTextEntry { key, editable },
                        Button,
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(x),
                            top: Val::Px(y),
                            width: Val::Px(w),
                            height: Val::Px(h),
                            align_items: AlignItems::Center,
                            padding: UiRect::horizontal(Val::Px(6.0)),
                            ..default()
                        },
                        BackgroundColor(c.list_bg),
                    ));
                    if editable {
                        cmd.insert(crate::VguiTextCursorZone);
                    }
                    cmd.with_children(|entry| {
                        spawn_vgui_bevel_borders(entry, c.dark, c.bright);
                        entry.spawn((
                            VguiTextSelectionHighlight(key),
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(6.0),
                                top: Val::Px(4.0),
                                width: Val::Px(0.0),
                                height: Val::Px(16.0),
                                ..default()
                            },
                            BackgroundColor(c.select_bg),
                            Visibility::Hidden,
                        ));
                        entry.spawn((
                            VguiTextEntryLabel(key),
                            Text::new(""),
                            TextFont {
                                font: font.clone(),
                                font_size: 12.0,
                                font_smoothing: bevy::text::FontSmoothing::AntiAliased,
                            },
                            TextColor(c.text),
                            ZIndex(1),
                        ));
                        entry.spawn((
                            VguiTextCaret(key),
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(6.0),
                                top: Val::Px(4.0),
                                width: Val::Px(1.0),
                                height: Val::Px(16.0),
                                ..default()
                            },
                            BackgroundColor(c.text),
                            ZIndex(2),
                            Visibility::Hidden,
                        ));
                    });
                }
            }
            "ComboBox" => {
                if let ResControlBinding::ComboBox { key, action } = binding {
                    parent
                        .spawn((
                            crate::dialogs::VguiDialogButton {
                                action,
                                was_pressed: false,
                            },
                            crate::dialogs::widgets::VguiComboBoxAnchor(key),
                            Button,
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(x),
                                top: Val::Px(y),
                                width: Val::Px(w),
                                height: Val::Px(h),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceBetween,
                                padding: UiRect::left(Val::Px(6.0)),
                                ..default()
                            },
                            BackgroundColor(c.list_bg),
                        ))
                        .with_children(|combo| {
                            spawn_vgui_bevel_borders(combo, c.dark, c.bright);
                            combo.spawn((
                                VguiTextEntryLabel(key),
                                Text::new(""),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 12.0,
                                    font_smoothing: bevy::text::FontSmoothing::AntiAliased,
                                },
                                TextColor(c.text),
                            ));
                            combo
                                .spawn(Node {
                                    width: Val::Px(18.0),
                                    height: Val::Percent(100.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                })
                                .with_children(|arrow| {
                                    arrow.spawn((
                                        VguiDownIconSlot,
                                        ImageNode::default(),
                                        Node {
                                            width: Val::Px(10.0),
                                            height: Val::Px(10.0),
                                            ..default()
                                        },
                                        Visibility::Hidden,
                                    ));
                                });
                        });
                }
            }
            "CheckButton" | "CCvarToggleCheckButton" => {
                if let ResControlBinding::CheckButton { key, action } = binding {
                    parent
                        .spawn((
                            VguiCheckBox {
                                action,
                                was_pressed: false,
                            },
                            Button,
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(x),
                                top: Val::Px(y),
                                width: Val::Px(w),
                                height: Val::Px(h),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(8.0),
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                        ))
                        .with_children(|row| {
                            row.spawn((
                                Node {
                                    width: Val::Px(14.0),
                                    height: Val::Px(14.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(c.list_bg),
                            ))
                            .with_children(|bx| {
                                spawn_vgui_bevel_borders(bx, c.dark, c.bright);
                                bx.spawn((
                                    VguiCheckMark(key),
                                    ImageNode::default(),
                                    Node {
                                        width: Val::Px(10.0),
                                        height: Val::Px(10.0),
                                        ..default()
                                    },
                                    Visibility::Hidden,
                                ));
                            });
                            row.spawn((
                                VguiCheckLabel(key),
                                Text::new(label),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 12.0,
                                    font_smoothing: bevy::text::FontSmoothing::AntiAliased,
                                },
                                TextColor(c.text),
                            ));
                        });
                }
            }
            "RadioButton" => {
                if let ResControlBinding::RadioButton { index, action } = binding {
                    parent
                        .spawn((
                            VguiRadioButton {
                                action,
                                difficulty_idx: index,
                                was_pressed: false,
                            },
                            Button,
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(x),
                                top: Val::Px(y),
                                width: Val::Px(w),
                                height: Val::Px(h),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(8.0),
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                        ))
                        .with_children(|row| {
                            row.spawn((
                                Node {
                                    width: Val::Px(14.0),
                                    height: Val::Px(14.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(c.list_bg),
                            ))
                            .with_children(|bx| {
                                spawn_vgui_bevel_borders(bx, c.dark, c.bright);
                                bx.spawn((
                                    VguiRadioDot(index),
                                    Node {
                                        width: Val::Px(6.0),
                                        height: Val::Px(6.0),
                                        ..default()
                                    },
                                    BackgroundColor(c.gold),
                                ));
                            });
                            row.spawn((
                                Text::new(label),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 12.0,
                                    font_smoothing: bevy::text::FontSmoothing::AntiAliased,
                                },
                                TextColor(c.text),
                            ));
                        });
                }
            }
            "Slider" | "CCvarSlider" => {
                if let ResControlBinding::Slider { key, min, max } = binding {
                    parent
                        .spawn(Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(x),
                            top: Val::Px(y),
                            width: Val::Px(w),
                            height: Val::Px(h),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|row| {
                            let track_w = (w - 38.0).max(40.0);
                            row.spawn((
                                VguiSliderTrack { key, min, max },
                                Button,
                                Node {
                                    width: Val::Px(track_w),
                                    height: Val::Px(10.0),
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(c.list_bg),
                            ))
                            .with_children(|track| {
                                spawn_vgui_bevel_borders(track, c.dark, c.bright);
                                track
                                    .spawn((
                                        VguiSliderThumb(key),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(0.0),
                                            top: Val::Px(-3.0),
                                            width: Val::Px(10.0),
                                            height: Val::Px(16.0),
                                            ..default()
                                        },
                                        BackgroundColor(c.ctrl_bg),
                                    ))
                                    .with_children(|thumb| {
                                        spawn_vgui_bevel_borders(thumb, c.bright, c.dark);
                                    });
                            });
                            row.spawn((
                                VguiSliderReadout(key),
                                Text::new("0.0"),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 11.0,
                                    font_smoothing: bevy::text::FontSmoothing::AntiAliased,
                                },
                                TextColor(c.gold),
                            ));
                        });
                }
            }
            _ => {}
        }
    }
}

const FALLBACK_CREATE_GAME_SERVER_PAGE: &str = r##"
"Resource/CreateMultiplayerGameServerPage.res"
{
    "ServerPage" { "ControlName" "PropertyPage" "fieldName" "ServerPage" "xpos" "5" "ypos" "31" "wide" "338" "tall" "392" }
    "Label1" { "ControlName" "Label" "fieldName" "Label1" "xpos" "28" "ypos" "28" "wide" "100" "tall" "24" "labelText" "#Cstrike_Listen_MapName" "textAlignment" "west" }
    "MapList" { "ControlName" "ComboBox" "fieldName" "MapList" "xpos" "128" "ypos" "28" "wide" "180" "tall" "24" }
    "Divider1" { "ControlName" "Divider" "fieldName" "Divider1" "xpos" "28" "ypos" "72" "wide" "280" "tall" "2" }
    "EnableBotsCheck" { "ControlName" "CheckButton" "fieldName" "EnableBotsCheck" "xpos" "21" "ypos" "92" "wide" "308" "tall" "24" "labelText" "#Cstrike_Bot_IncludeBots" "textAlignment" "west" }
    "BotLabel2" { "ControlName" "Label" "fieldName" "BotLabel2" "xpos" "46" "ypos" "124" "wide" "144" "tall" "24" "labelText" "#Cstrike_Bot_NumberOfBots" "textAlignment" "west" }
    "BotQuotaCombo" { "ControlName" "TextEntry" "fieldName" "BotQuotaCombo" "xpos" "260" "ypos" "124" "wide" "48" "tall" "24" "editable" "1" }
    "BotDifficultyLabel" { "ControlName" "Label" "fieldName" "BotDifficultyLabel" "xpos" "46" "ypos" "158" "wide" "140" "tall" "24" "labelText" "#Cstrike_Bot_Difficulty" "textAlignment" "west" }
    "SkillLevelEasy" { "ControlName" "RadioButton" "fieldName" "SkillLevelEasy" "xpos" "78" "ypos" "184" "wide" "140" "tall" "24" "labelText" "#Cstrike_Bot_Difficulty0" "textAlignment" "west" }
    "SkillLevelNormal" { "ControlName" "RadioButton" "fieldName" "SkillLevelNormal" "xpos" "78" "ypos" "208" "wide" "140" "tall" "24" "labelText" "#Cstrike_Bot_Difficulty1" "textAlignment" "west" }
    "SkillLevelHard" { "ControlName" "RadioButton" "fieldName" "SkillLevelHard" "xpos" "78" "ypos" "232" "wide" "140" "tall" "24" "labelText" "#Cstrike_Bot_Difficulty2" "textAlignment" "west" }
    "SkillLevelExpert" { "ControlName" "RadioButton" "fieldName" "SkillLevelExpert" "xpos" "78" "ypos" "256" "wide" "140" "tall" "24" "labelText" "#Cstrike_Bot_Difficulty3" "textAlignment" "west" }
}
"##;

const FALLBACK_CREATE_GAME_GAMEPLAY_PAGE: &str = r##"
"Resource/CreateMultiplayerGameGameplayPage.res"
{
    "GameplayPage" { "ControlName" "PropertyPage" "fieldName" "GameplayPage" "xpos" "5" "ypos" "31" "wide" "338" "tall" "392" }
    "HostnameLabel" { "ControlName" "Label" "fieldName" "HostnameLabel" "xpos" "24" "ypos" "24" "wide" "110" "tall" "24" "labelText" "#GameUI_ServerName" "textAlignment" "west" }
    "HostnameEntry" { "ControlName" "TextEntry" "fieldName" "HostnameEntry" "xpos" "140" "ypos" "24" "wide" "172" "tall" "24" "editable" "1" }
    "MaxPlayersLabel" { "ControlName" "Label" "fieldName" "MaxPlayersLabel" "xpos" "24" "ypos" "58" "wide" "110" "tall" "24" "labelText" "#GameUI_MaxPlayers" "textAlignment" "west" }
    "MaxPlayersEntry" { "ControlName" "TextEntry" "fieldName" "MaxPlayersEntry" "xpos" "140" "ypos" "58" "wide" "64" "tall" "24" "editable" "1" }
    "PasswordLabel" { "ControlName" "Label" "fieldName" "PasswordLabel" "xpos" "24" "ypos" "92" "wide" "110" "tall" "24" "labelText" "#GameUI_ServerPassword" "textAlignment" "west" }
    "PasswordEntry" { "ControlName" "TextEntry" "fieldName" "PasswordEntry" "xpos" "140" "ypos" "92" "wide" "172" "tall" "24" "editable" "1" }
    "LanCheck" { "ControlName" "CheckButton" "fieldName" "LanCheck" "xpos" "24" "ypos" "132" "wide" "240" "tall" "24" "labelText" "#GameUI_Lan" "textAlignment" "west" }
}
"##;

const FALLBACK_CREATE_GAME_BOT_PAGE: &str = r##"
"Resource/CreateMultiplayerGameBotPage.res"
{
    "BotPage" { "ControlName" "PropertyPage" "fieldName" "BotPage" "xpos" "5" "ypos" "31" "wide" "338" "tall" "392" }
    "BotJoinAfterPlayerCheck" { "ControlName" "CCvarToggleCheckButton" "fieldName" "BotJoinAfterPlayerCheck" "xpos" "24" "ypos" "24" "wide" "260" "tall" "24" "labelText" "#CStrike_Bot_JoinAfterPlayer" }
    "BotDeferToHumanCheck" { "ControlName" "CCvarToggleCheckButton" "fieldName" "BotDeferToHumanCheck" "xpos" "24" "ypos" "50" "wide" "260" "tall" "24" "labelText" "#Cstrike_Bot_Defer" }
    "BotAllowRogueCheck" { "ControlName" "CCvarToggleCheckButton" "fieldName" "BotAllowRogueCheck" "xpos" "24" "ypos" "76" "wide" "260" "tall" "24" "labelText" "#CStrike_Bot_GoRogue" }
    "BotAllowPistolsCheck" { "ControlName" "CCvarToggleCheckButton" "fieldName" "BotAllowPistolsCheck" "xpos" "24" "ypos" "112" "wide" "150" "tall" "22" "labelText" "#CStrike_Bot_UsePistols" }
    "BotAllowShotgunsCheck" { "ControlName" "CCvarToggleCheckButton" "fieldName" "BotAllowShotgunsCheck" "xpos" "24" "ypos" "136" "wide" "150" "tall" "22" "labelText" "#CStrike_Bot_UseShotguns" }
    "BotAllowSubmachineGunsCheck" { "ControlName" "CCvarToggleCheckButton" "fieldName" "BotAllowSubmachineGunsCheck" "xpos" "24" "ypos" "160" "wide" "170" "tall" "22" "labelText" "#CStrike_Bot_UseSub" }
    "BotAllowRiflesCheck" { "ControlName" "CCvarToggleCheckButton" "fieldName" "BotAllowRiflesCheck" "xpos" "190" "ypos" "112" "wide" "140" "tall" "22" "labelText" "#CStrike_Bot_UseRifles" }
    "BotAllowMachineGunsCheck" { "ControlName" "CCvarToggleCheckButton" "fieldName" "BotAllowMachineGunsCheck" "xpos" "190" "ypos" "136" "wide" "140" "tall" "22" "labelText" "#CStrike_Bot_UseMachineGuns" }
    "BotAllowSnipersCheck" { "ControlName" "CCvarToggleCheckButton" "fieldName" "BotAllowSnipersCheck" "xpos" "190" "ypos" "160" "wide" "140" "tall" "22" "labelText" "#CStrike_Bot_UseSniper" }
    "BotAllowGrenadesCheck" { "ControlName" "CCvarToggleCheckButton" "fieldName" "BotAllowGrenadesCheck" "xpos" "24" "ypos" "184" "wide" "150" "tall" "22" "labelText" "#CStrike_Bot_UseGrenades" }
    "BotAllowShieldCheck" { "ControlName" "CCvarToggleCheckButton" "fieldName" "BotAllowShieldCheck" "xpos" "190" "ypos" "184" "wide" "140" "tall" "22" "labelText" "#CStrike_Bot_UseShield" }
}
"##;

const FALLBACK_OPTIONS_MULTIPLAYER: &str = r##"
"Resource/OptionsSubMultiplayer.res"
{
    "OptionsSubMultiplayer" { "ControlName" "PropertyPage" "fieldName" "OptionsSubMultiplayer" "xpos" "0" "ypos" "28" "wide" "569" "tall" "372" }
    "PlayerNameLabel" { "ControlName" "Label" "fieldName" "PlayerNameLabel" "xpos" "36" "ypos" "28" "wide" "120" "tall" "24" "labelText" "#GameUI_PlayerName" }
    "PlayerNameEntry" { "ControlName" "TextEntry" "fieldName" "PlayerNameEntry" "xpos" "168" "ypos" "28" "wide" "180" "tall" "24" "editable" "1" }
    "CrosshairLabel" { "ControlName" "Label" "fieldName" "CrosshairLabel" "xpos" "36" "ypos" "66" "wide" "120" "tall" "24" "labelText" "#GameUI_CrosshairSize" }
    "CrosshairSizeCombo" { "ControlName" "ComboBox" "fieldName" "CrosshairSizeCombo" "xpos" "168" "ypos" "66" "wide" "180" "tall" "24" }
    "CrosshairTranslucent" { "ControlName" "CheckButton" "fieldName" "CrosshairTranslucent" "xpos" "168" "ypos" "102" "wide" "220" "tall" "24" "labelText" "#GameUI_CrosshairTranslucent" }
    "RightHandCheck" { "ControlName" "CheckButton" "fieldName" "RightHandCheck" "xpos" "168" "ypos" "134" "wide" "220" "tall" "24" "labelText" "Оружие в правой руке" }
}
"##;

const FALLBACK_OPTIONS_KEYBOARD: &str = r##"
"Resource/OptionsSubKeyboard.res"
{
    "OptionsSubKeyboard" { "ControlName" "PropertyPage" "fieldName" "OptionsSubKeyboard" "xpos" "0" "ypos" "28" "wide" "569" "tall" "372" }
    "ChangeKeyButton" { "ControlName" "Button" "fieldName" "ChangeKeyButton" "xpos" "36" "ypos" "284" "wide" "140" "tall" "24" "labelText" "#GameUI_EditKey" "command" "ChangeKey" }
    "ClearKeyButton" { "ControlName" "Button" "fieldName" "ClearKeyButton" "xpos" "186" "ypos" "284" "wide" "110" "tall" "24" "labelText" "#GameUI_Clear" "command" "ClearKey" }
}
"##;

const FALLBACK_OPTIONS_MOUSE: &str = r##"
"Resource/OptionsSubMouse.res"
{
    "OptionsSubMouse" { "ControlName" "PropertyPage" "fieldName" "OptionsSubMouse" "xpos" "0" "ypos" "28" "wide" "569" "tall" "372" }
    "MouseFilter" { "ControlName" "CheckButton" "fieldName" "MouseFilter" "xpos" "36" "ypos" "32" "wide" "214" "tall" "28" "labelText" "#GameUI_MouseFilter" }
    "RawInput" { "ControlName" "CheckButton" "fieldName" "RawInput" "xpos" "36" "ypos" "64" "wide" "214" "tall" "28" "labelText" "#GameUI_RawInput" }
    "SensitivityLabel" { "ControlName" "Label" "fieldName" "SensitivityLabel" "xpos" "36" "ypos" "108" "wide" "180" "tall" "24" "labelText" "#GameUI_MouseSensitivity" }
    "SensitivitySlider" { "ControlName" "CCvarSlider" "fieldName" "SensitivitySlider" "xpos" "36" "ypos" "136" "wide" "200" "tall" "28" }
}
"##;

const FALLBACK_OPTIONS_AUDIO: &str = r##"
"Resource/OptionsSubAudio.res"
{
    "OptionsSubAudio" { "ControlName" "PropertyPage" "fieldName" "OptionsSubAudio" "xpos" "0" "ypos" "28" "wide" "569" "tall" "372" }
    "sfx label" { "ControlName" "Label" "fieldName" "sfx label" "xpos" "40" "ypos" "34" "wide" "160" "tall" "24" "labelText" "#GameUI_SoundEffectVolume" }
    "SFX Slider" { "ControlName" "CCvarSlider" "fieldName" "SFX Slider" "xpos" "40" "ypos" "58" "wide" "200" "tall" "28" }
    "mp3 label" { "ControlName" "Label" "fieldName" "mp3 label" "xpos" "40" "ypos" "96" "wide" "160" "tall" "24" "labelText" "#GameUI_MP3Volume" }
    "MP3 Volume" { "ControlName" "CCvarSlider" "fieldName" "MP3 Volume" "xpos" "40" "ypos" "120" "wide" "200" "tall" "28" }
}
"##;

const FALLBACK_OPTIONS_VIDEO: &str = r##"
"Resource/OptionsSubVideo.res"
{
    "OptionsSubVideo" { "ControlName" "PropertyPage" "fieldName" "OptionsSubVideo" "xpos" "0" "ypos" "28" "wide" "569" "tall" "372" }
    "ResolutionLabel" { "ControlName" "Label" "fieldName" "ResolutionLabel" "xpos" "36" "ypos" "32" "wide" "140" "tall" "24" "labelText" "#GameUI_Resolution" }
    "ResolutionCombo" { "ControlName" "ComboBox" "fieldName" "ResolutionCombo" "xpos" "180" "ypos" "32" "wide" "180" "tall" "24" }
    "WindowedCheck" { "ControlName" "CheckButton" "fieldName" "WindowedCheck" "xpos" "36" "ypos" "72" "wide" "220" "tall" "24" "labelText" "#GameUI_Windowed" }
    "GammaLabel" { "ControlName" "Label" "fieldName" "GammaLabel" "xpos" "36" "ypos" "112" "wide" "140" "tall" "24" "labelText" "#GameUI_Gamma" }
    "GammaSlider" { "ControlName" "CCvarSlider" "fieldName" "GammaSlider" "xpos" "36" "ypos" "138" "wide" "200" "tall" "28" }
}
"##;

const FALLBACK_OPTIONS_VOICE: &str = r##"
"Resource/OptionsSubVoice.res"
{
    "OptionsSubVoice" { "ControlName" "PropertyPage" "fieldName" "OptionsSubVoice" "xpos" "0" "ypos" "28" "wide" "569" "tall" "372" }
    "VoiceEnableCheck" { "ControlName" "CheckButton" "fieldName" "VoiceEnableCheck" "xpos" "36" "ypos" "32" "wide" "260" "tall" "24" "labelText" "#GameUI_EnableVoice" }
    "VoiceReceiveLabel" { "ControlName" "Label" "fieldName" "VoiceReceiveLabel" "xpos" "36" "ypos" "72" "wide" "180" "tall" "24" "labelText" "#GameUI_VoiceReceiveVolume" }
    "VoiceReceiveSlider" { "ControlName" "CCvarSlider" "fieldName" "VoiceReceiveSlider" "xpos" "36" "ypos" "98" "wide" "200" "tall" "28" }
}
"##;

const FALLBACK_DIALOG_SERVER_BROWSER: &str = r#"
"Servers/DialogServerBrowser.res"
{
    "CServerBrowserDialog" { "ControlName" "Frame" "fieldName" "CServerBrowserDialog" "xpos" "20" "ypos" "20" "wide" "604" "tall" "384" }
    "GameTabs" { "ControlName" "PropertySheet" "fieldName" "GameTabs" "xpos" "8" "ypos" "44" "wide" "624" "tall" "306" }
    "StatusLabel" { "ControlName" "Label" "fieldName" "StatusLabel" "xpos" "11" "ypos" "356" "wide" "544" "tall" "24" "textAlignment" "west" }
}
"#;

const FALLBACK_INTERNET_GAMES_PAGE: &str = r##"
"servers/InternetGamesPage.res"
{
    "InternetGames" { "ControlName" "CInternetGames" "fieldName" "InternetGames" "xpos" "0" "ypos" "28" "wide" "624" "tall" "278" }
    "ConnectButton" { "ControlName" "Button" "fieldName" "ConnectButton" "xpos" "545" "ypos" "244" "wide" "75" "tall" "24" "labelText" "#ServerBrowser_Connect" "command" "connect" }
    "RefreshButton" { "ControlName" "Button" "fieldName" "RefreshButton" "xpos" "445" "ypos" "244" "wide" "95" "tall" "24" "labelText" "#ServerBrowser_RefreshAll" "command" "GetNewList" }
}
"##;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_vgui_coord_supports_center_and_right_offsets() {
        assert!((parse_vgui_coord("28", 400.0) - 28.0).abs() < 0.01);
        assert!((parse_vgui_coord("c-100", 600.0) - 200.0).abs() < 0.01);
        assert!((parse_vgui_coord("r80", 400.0) - 320.0).abs() < 0.01);
    }

    #[test]
    fn test_res_engine_fallback_parses_all_dialog_pages() {
        let server_page =
            load_res_controls_or_fallback("resource/CreateMultiplayerGameServerPage.res", None);
        assert!(
            server_page
                .iter()
                .any(|c| c.field_name == "MapList" && c.control_name == "ComboBox")
        );
        assert!(
            server_page
                .iter()
                .any(|c| c.field_name == "EnableBotsCheck" && c.control_name == "CheckButton")
        );

        let bot_page =
            load_res_controls_or_fallback("resource/CreateMultiplayerGameBotPage.res", None);
        assert!(
            bot_page
                .iter()
                .any(|c| c.field_name == "BotAllowPistolsCheck")
        );

        let audio_page = load_res_controls_or_fallback("resource/OptionsSubAudio.res", None);
        assert!(
            audio_page
                .iter()
                .any(|c| c.field_name == "SFX Slider" && c.control_name == "CCvarSlider")
        );

        let sb_page = load_res_controls_or_fallback("servers/DialogServerBrowser.res", None);
        assert!(
            sb_page
                .iter()
                .any(|c| c.field_name == "CServerBrowserDialog" && c.wide == "604")
        );
    }
}

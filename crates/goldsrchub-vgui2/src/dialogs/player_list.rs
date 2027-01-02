//! VGUI2 PlayerListDialog ("Текущие игроки").

use bevy::prelude::*;

use super::widgets::{SelectableRowKind, TrackerColors, VguiSelectableRow, spawn_scrollbar_track};
use super::{DialogButtonAction, VguiDialogsModel, spawn_dialog_button, spawn_vgui_dialog_shell};
use crate::contracts::{VguiDialogState, VguiMatchViewModel};
use crate::scheme::VguiSchemes;
use crate::{VguiWindowKind, spawn_vgui_bevel_borders};

pub const MAX_PLAYER_ROWS: usize = 10;

#[derive(Component)]
pub struct VguiPlayerListDialogRoot;

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiPlayerRowCell {
    pub row_idx: usize,
    pub col_idx: usize,
}

const PLAYER_COLS: &[(&str, f32)] = &[
    ("Игрок", 45.0),
    ("Команда", 20.0),
    ("Фраги", 15.0),
    ("Статус", 20.0),
];

#[allow(clippy::too_many_lines)]
pub(super) fn spawn_player_list_dialog(
    commands: &mut Commands,
    schemes: &VguiSchemes,
    font: Handle<Font>,
) {
    let c = TrackerColors::from_schemes(schemes);
    let (pl_root, pl_body) = spawn_vgui_dialog_shell(
        commands,
        schemes,
        font.clone(),
        VguiWindowKind::PlayerList,
        "Текущие игроки",
        Vec2::new(220.0, 140.0),
        Vec2::new(440.0, 320.0),
        Vec2::new(440.0, 320.0),
        97,
        false,
    );
    commands.entity(pl_root).insert(VguiPlayerListDialogRoot);

    commands.entity(pl_body).with_children(|body| {
        body.spawn((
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
                            for &(label, pct) in PLAYER_COLS {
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
                                            font_smoothing: bevy::text::FontSmoothing::AntiAliased,
                                        },
                                        TextColor(c.text),
                                    ));
                                });
                            }
                        });

                    for row_idx in 0..MAX_PLAYER_ROWS {
                        table
                            .spawn((
                                VguiSelectableRow {
                                    kind: SelectableRowKind::Player,
                                    index: row_idx,
                                },
                                Button,
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(20.0),
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(Color::NONE),
                            ))
                            .with_children(|row| {
                                for (col_idx, &(_, pct)) in PLAYER_COLS.iter().enumerate() {
                                    row.spawn(Node {
                                        width: Val::Percent(pct),
                                        height: Val::Percent(100.0),
                                        padding: UiRect::horizontal(Val::Px(6.0)),
                                        align_items: AlignItems::Center,
                                        overflow: Overflow::clip_x(),
                                        ..default()
                                    })
                                    .with_children(|cell| {
                                        cell.spawn((
                                            VguiPlayerRowCell { row_idx, col_idx },
                                            Text::new(""),
                                            TextFont {
                                                font: font.clone(),
                                                font_size: 11.0,
                                                font_smoothing:
                                                    bevy::text::FontSmoothing::AntiAliased,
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
                "Заглушить",
                DialogButtonAction::ToggleMuteSelectedPlayer,
            );
            spawn_dialog_button(
                row,
                schemes,
                font,
                "Закрыть",
                DialogButtonAction::ClosePlayerList,
            );
        });
    });
}

pub(super) fn handle_player_list_action(
    action: DialogButtonAction,
    model: &mut VguiDialogsModel,
    dialogs: &mut VguiDialogState,
    match_vm: &VguiMatchViewModel,
) -> Option<DialogButtonAction> {
    match action {
        DialogButtonAction::ToggleMuteSelectedPlayer => {
            if let Some(p) = match_vm.players.get(model.selected_player_idx) {
                if model.muted_player_ids.contains(&p.id) {
                    model.muted_player_ids.remove(&p.id);
                } else {
                    model.muted_player_ids.insert(p.id);
                }
            }
        }
        DialogButtonAction::ClosePlayerList => dialogs.player_list_open = false,
        other => return Some(other),
    }
    None
}

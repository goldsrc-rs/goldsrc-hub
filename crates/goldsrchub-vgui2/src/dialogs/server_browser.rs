//! VGUI2 ServerBrowserDialog ("Серверы").

use bevy::prelude::*;

use super::widgets::{
    CheckStateKey, SelectableRowKind, TabGroup, TrackerColors, VguiSelectableRow, VguiTabPane,
    spawn_check_button, spawn_scrollbar_track, spawn_tab_strip,
};
use super::{DialogButtonAction, VguiDialogsModel, spawn_dialog_button, spawn_vgui_dialog_shell};
use crate::contracts::{LoadMapRequestEvent, VguiDialogState, VguiSearchPaths};
use crate::res_engine::{load_res_controls_or_fallback, parse_vgui_coord};
use crate::scheme::VguiSchemes;
use crate::vdf::VguiLocalization;
use crate::{VguiWindowKind, spawn_vgui_bevel_borders};

pub const MAX_SERVER_ROWS: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ServerBrowserTab {
    #[default]
    Internet,
    Favorites,
    History,
    Lan,
    Friends,
}

impl ServerBrowserTab {
    #[must_use]
    pub const fn from_index(idx: usize) -> Self {
        match idx {
            1 => Self::Favorites,
            2 => Self::History,
            3 => Self::Lan,
            4 => Self::Friends,
            _ => Self::Internet,
        }
    }

    #[must_use]
    pub const fn to_index(self) -> usize {
        match self {
            Self::Internet => 0,
            Self::Favorites => 1,
            Self::History => 2,
            Self::Lan => 3,
            Self::Friends => 4,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ServerEntry {
    pub name: String,
    pub game: String,
    pub players: String,
    pub map: String,
    pub ping: u32,
    pub address: String,
}

#[derive(Component)]
pub struct VguiServerBrowserDialogRoot;

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiServerRowCell {
    pub row_idx: usize,
    pub col_idx: usize,
}

pub(super) fn default_sample_servers() -> Vec<ServerEntry> {
    vec![
        ServerEntry {
            name: "Local Listen Server (de_dust2)".into(),
            game: "Counter-Strike".into(),
            players: "1/16".into(),
            map: "de_dust2".into(),
            ping: 5,
            address: "127.0.0.1:27015".into(),
        },
        ServerEntry {
            name: "GoldSrcHub Public Classic".into(),
            game: "Counter-Strike".into(),
            players: "12/24".into(),
            map: "de_inferno".into(),
            ping: 28,
            address: "127.0.0.1:27016".into(),
        },
        ServerEntry {
            name: "Moscow Dust2 24/7 [1000 FPS]".into(),
            game: "Counter-Strike".into(),
            players: "18/32".into(),
            map: "de_dust2".into(),
            ping: 14,
            address: "192.168.1.10:27015".into(),
        },
        ServerEntry {
            name: "CSDM Warmup Arena".into(),
            game: "Counter-Strike".into(),
            players: "0/20".into(),
            map: "de_nuke".into(),
            ping: 35,
            address: "192.168.1.11:27015".into(),
        },
    ]
}

const COL_HEADERS: &[(&str, f32)] = &[
    ("Серверы", 34.0),
    ("IP-адрес", 20.0),
    ("Игра", 16.0),
    ("Игроки", 10.0),
    ("Карта", 12.0),
    ("Пинг", 8.0),
];

#[allow(clippy::too_many_lines)]
pub(super) fn spawn_server_browser_dialog(
    commands: &mut Commands,
    schemes: &VguiSchemes,
    loc: &VguiLocalization,
    search_paths: Option<&VguiSearchPaths>,
    font: Handle<Font>,
) {
    let c = TrackerColors::from_schemes(schemes);
    let browser_res =
        load_res_controls_or_fallback("servers/DialogServerBrowser.res", search_paths);
    let (frame_w, frame_h) = browser_res
        .iter()
        .find(|s| s.field_name == "CServerBrowserDialog")
        .map_or((640.0, 410.0), |s| {
            (
                parse_vgui_coord(&s.wide, 1024.0).max(620.0),
                parse_vgui_coord(&s.tall, 768.0).max(396.0),
            )
        });
    let (sb_root, sb_body) = spawn_vgui_dialog_shell(
        commands,
        schemes,
        font.clone(),
        VguiWindowKind::ServerBrowser,
        loc.resolve("#ServerBrowser_Servers"),
        Vec2::new(80.0, 60.0),
        Vec2::new(frame_w, frame_h),
        Vec2::new(560.0, 320.0),
        96,
        true,
    );
    commands.entity(sb_root).insert(VguiServerBrowserDialogRoot);

    commands.entity(sb_body).with_children(|body| {
        spawn_tab_strip(
            body,
            &c,
            &font,
            TabGroup::ServerBrowser,
            &[
                loc.resolve("#ServerBrowser_Internet"),
                loc.resolve("#ServerBrowser_Favorites"),
                loc.resolve("#ServerBrowser_History"),
                loc.resolve("#ServerBrowser_LAN"),
                loc.resolve("#ServerBrowser_Friends"),
            ],
        );

        // PropertySheet body seamlessly joined under tabs
        body.spawn((
            VguiTabPane {
                group: TabGroup::ServerBrowser,
                index: 0,
            },
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_direction: FlexDirection::Row,
                ..default()
            },
            BackgroundColor(c.list_bg),
        ))
        .with_children(|sheet| {
            spawn_vgui_bevel_borders(sheet, c.dark, c.bright);

            // Table column area (header + rows)
            sheet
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
                            for &(title, pct) in COL_HEADERS {
                                hdr.spawn((
                                    Node {
                                        width: Val::Percent(pct),
                                        height: Val::Percent(100.0),
                                        padding: UiRect::horizontal(Val::Px(6.0)),
                                        align_items: AlignItems::Center,
                                        overflow: Overflow::clip_x(),
                                        ..default()
                                    },
                                    BackgroundColor(c.ctrl_bg),
                                ))
                                .with_children(|cell| {
                                    spawn_vgui_bevel_borders(cell, c.bright, c.dark);
                                    cell.spawn((
                                        Text::new(title),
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

                    // Server rows pool
                    for row_idx in 0..MAX_SERVER_ROWS {
                        table
                            .spawn((
                                VguiSelectableRow {
                                    kind: SelectableRowKind::Server,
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
                                for (col_idx, &(_, pct)) in COL_HEADERS.iter().enumerate() {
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
                                            VguiServerRowCell { row_idx, col_idx },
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

            spawn_scrollbar_track(sheet, &c);
        });

        // Bottom bar: left ("Фильтры" + "Counter-Strike"), right (action buttons)
        body.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            flex_wrap: FlexWrap::Wrap,
            row_gap: Val::Px(4.0),
            margin: UiRect::vertical(Val::Px(6.0)),
            ..default()
        })
        .with_children(|bar| {
            bar.spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|left| {
                spawn_check_button(
                    left,
                    &c,
                    &font,
                    "Фильтры",
                    CheckStateKey::ServerFilterNonEmpty,
                    DialogButtonAction::ToggleFilterNonEmpty,
                );
                left.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(c.list_bg),
                ))
                .with_children(|badge| {
                    spawn_vgui_bevel_borders(badge, c.dark, c.bright);
                    badge.spawn((
                        Text::new("Counter-Strike"),
                        TextFont {
                            font: font.clone(),
                            font_size: 11.0,
                            font_smoothing: bevy::text::FontSmoothing::AntiAliased,
                        },
                        TextColor(c.text),
                    ));
                });
            });

            bar.spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|right| {
                spawn_dialog_button(
                    right,
                    schemes,
                    font.clone(),
                    "Добавить данный сервер",
                    DialogButtonAction::AddCurrentServerToFavorites,
                );
                spawn_dialog_button(
                    right,
                    schemes,
                    font.clone(),
                    "Добавить",
                    DialogButtonAction::AddFavoriteServer,
                );
                spawn_dialog_button(
                    right,
                    schemes,
                    font.clone(),
                    "Обновить",
                    DialogButtonAction::RefreshServers,
                );
                spawn_dialog_button(
                    right,
                    schemes,
                    font,
                    "Подкл.",
                    DialogButtonAction::ConnectSelectedServer,
                );
            });
        });
    });
}

#[must_use]
pub(super) fn filtered_servers(model: &VguiDialogsModel) -> Vec<(usize, &ServerEntry)> {
    model
        .browser_servers
        .iter()
        .enumerate()
        .filter(|(_, s)| !model.filter_non_empty || !s.players.starts_with("0/"))
        .collect()
}

pub(super) fn handle_server_browser_action(
    action: DialogButtonAction,
    model: &mut VguiDialogsModel,
    dialogs: &mut VguiDialogState,
    map_events: &mut EventWriter<LoadMapRequestEvent>,
) -> Option<DialogButtonAction> {
    match action {
        DialogButtonAction::SelectBrowserTab(tab) => model.browser_tab = tab,
        DialogButtonAction::RefreshServers => {
            model.browser_servers = default_sample_servers();
        }
        DialogButtonAction::AddCurrentServerToFavorites | DialogButtonAction::AddFavoriteServer => {
            model.browser_tab = ServerBrowserTab::Favorites;
        }
        DialogButtonAction::ToggleFilterNonEmpty => {
            model.filter_non_empty = !model.filter_non_empty;
        }
        DialogButtonAction::ConnectSelectedServer => {
            if let Some(srv) = model
                .selected_server_idx
                .and_then(|i| model.browser_servers.get(i))
            {
                map_events.send(LoadMapRequestEvent {
                    map_name: srv.map.clone(),
                    hostname: srv.name.clone(),
                    max_players: 16,
                    password: String::new(),
                    sv_lan: model.browser_tab == ServerBrowserTab::Lan,
                });
                dialogs.server_browser_open = false;
            }
        }
        DialogButtonAction::CloseServerBrowser => dialogs.server_browser_open = false,
        other => return Some(other),
    }
    None
}

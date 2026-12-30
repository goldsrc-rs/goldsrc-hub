//! CS 1.6 GameUI floating VGUI2 dialogs:
//! `OptionsDialog`, `CreateMultiplayerGameDialog`, `ServerBrowserDialog`, and `PlayerListDialog`.

use std::collections::HashSet;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use goldsrc_game_cstrike::CsTeam;

use crate::contracts::{
    BindChangeEvent, LiveCvarView, LoadMapRequestEvent, VguiAudioEvent, VguiDialogState,
    VguiFontResources, VguiMatchViewModel, VguiSearchPaths,
};
use crate::scheme::VguiSchemes;
use crate::{
    VguiCloseButton, VguiCloseIconSlot, VguiDraggableWindow, VguiResizeHandle, VguiResizerIconSlot,
    VguiSteamIconSlot, VguiTitleBar, VguiWindowKind, spawn_vgui_bevel_borders,
};

mod create_game;
mod options;
mod player_list;
mod server_browser;
pub mod widgets;

pub use create_game::VguiCreateGameDialogRoot;
pub use options::{
    KeyBindRowState, OptionsTab, VguiKeyBindCaptureHint, VguiKeyBindCell, VguiOptionsDialogRoot,
};
pub use player_list::{VguiPlayerListDialogRoot, VguiPlayerRowCell};
pub use server_browser::{
    ServerBrowserTab, ServerEntry, VguiServerBrowserDialogRoot, VguiServerRowCell,
};

use options::default_cs16_bind_rows;
use server_browser::{default_sample_servers, filtered_servers};
use widgets::{
    CheckStateKey, MAX_COMBO_VISIBLE_ROWS, SelectableRowKind, SliderKey, TabGroup, TextFieldKey,
    TrackerColors, VguiCheckBox, VguiCheckLabel, VguiCheckMark, VguiComboBoxAnchor,
    VguiComboDropdownItem, VguiComboDropdownItemLabel, VguiComboDropdownOverlay,
    VguiComboScrollBar, VguiComboScrollDown, VguiComboScrollThumb, VguiComboScrollTrack,
    VguiComboScrollUp, VguiRadioButton, VguiRadioDot, VguiSelectableRow, VguiSliderReadout,
    VguiSliderThumb, VguiSliderTrack, VguiTabBottomBorder, VguiTabButton, VguiTabLabel,
    VguiTabPane, VguiTextCaret, VguiTextEntry, VguiTextEntryLabel, VguiTextSelectionHighlight,
};

#[allow(clippy::struct_excessive_bools)]
#[derive(Resource, Debug, Clone)]
pub struct VguiDialogsModel {
    // Options
    pub options_tab: OptionsTab,
    pub player_name: String,
    pub key_binds: Vec<KeyBindRowState>,
    pub selected_bind_idx: usize,
    pub capturing_bind_idx: Option<usize>,
    pub voice_enabled: bool,
    pub voice_receive_volume: f32,
    // Create Game
    pub create_game_tab: usize,
    pub available_maps: Vec<String>,
    pub selected_map_idx: usize,
    pub create_bots_enabled: bool,
    pub create_bot_count: String,
    pub create_bot_difficulty: usize,
    pub create_hostname: String,
    pub create_max_players_text: String,
    pub create_password: String,
    pub create_sv_lan: bool,
    pub create_bot_flags: u16,
    // Server Browser
    pub browser_tab: ServerBrowserTab,
    pub browser_servers: Vec<ServerEntry>,
    pub selected_server_idx: Option<usize>,
    pub filter_non_empty: bool,
    // Player List
    pub selected_player_idx: usize,
    pub muted_player_ids: HashSet<u32>,
    // TextEntry focus, caret & selection
    pub focused_text_field: Option<TextFieldKey>,
    pub text_cursor_pos: usize,
    pub text_selection_anchor: Option<usize>,
    pub dragging_text_field: Option<TextFieldKey>,
    pub last_text_click_time: f64,
    pub last_text_click_field: Option<TextFieldKey>,
    pub last_text_edit_time: f64,
    // Shared floating ComboBox dropdown state
    pub open_combo: Option<TextFieldKey>,
    pub combo_scroll: usize,
    pub dragging_combo_scroll: bool,
}

impl Default for VguiDialogsModel {
    fn default() -> Self {
        Self {
            options_tab: OptionsTab::Keyboard,
            player_name: "Player".to_string(),
            key_binds: default_cs16_bind_rows(),
            selected_bind_idx: 0,
            capturing_bind_idx: None,
            voice_enabled: true,
            voice_receive_volume: 0.8,
            create_game_tab: 0,
            available_maps: vec![
                "de_dust2".to_string(),
                "de_inferno".to_string(),
                "de_nuke".to_string(),
                "cs_office".to_string(),
                "cs_assault".to_string(),
            ],
            selected_map_idx: 0,
            create_bots_enabled: true,
            create_bot_count: "6".to_string(),
            create_bot_difficulty: 1,
            create_hostname: "Counter-Strike 1.6 Server".to_string(),
            create_max_players_text: "16".to_string(),
            create_password: String::new(),
            create_sv_lan: true,
            create_bot_flags: 0x07FF,
            browser_tab: ServerBrowserTab::Internet,
            browser_servers: default_sample_servers(),
            selected_server_idx: Some(0),
            filter_non_empty: false,
            selected_player_idx: 0,
            muted_player_ids: HashSet::new(),
            focused_text_field: None,
            text_cursor_pos: 0,
            text_selection_anchor: None,
            dragging_text_field: None,
            last_text_click_time: -10.0,
            last_text_click_field: None,
            last_text_edit_time: 0.0,
            open_combo: None,
            combo_scroll: 0,
            dragging_combo_scroll: false,
        }
    }
}

#[derive(Component, Debug, Clone)]
pub enum DialogButtonAction {
    // Options
    SelectOptionsTab(OptionsTab),
    RebindSelectedAction,
    ClearSelectedBind,
    ToggleRawInput,
    ToggleMouseFilter,
    CycleResolution,
    ToggleFullscreen,
    ToggleRightHand,
    CycleCrosshairSize,
    ToggleCrosshairTranslucent,
    ToggleVoiceEnable,
    ApplyOptions,
    CloseOptions,
    // Create Game
    NextMap,
    ToggleEnableBots,
    SelectBotDifficulty(usize),
    ToggleLan,
    ToggleBotFlag(u8),
    StartNewGame,
    CancelCreateGame,
    // Server Browser
    SelectBrowserTab(ServerBrowserTab),
    RefreshServers,
    AddCurrentServerToFavorites,
    AddFavoriteServer,
    ToggleFilterNonEmpty,
    ConnectSelectedServer,
    CloseServerBrowser,
    // Shared ComboBox dropdown
    ToggleCombo(TextFieldKey),
    // Player List
    ToggleMuteSelectedPlayer,
    ClosePlayerList,
}

#[derive(Component, Debug, Clone)]
pub struct VguiDialogButton {
    pub action: DialogButtonAction,
    pub was_pressed: bool,
}

/// Scans `VguiSearchPaths` for `maps/*.bsp` files.
#[must_use]
pub fn scan_vfs_maps(search_paths: &VguiSearchPaths) -> Vec<String> {
    let mut maps = HashSet::new();
    for dir in &search_paths.0 {
        let maps_dir = dir.join("maps");
        if let Ok(entries) = std::fs::read_dir(maps_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("bsp"))
                    && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
                {
                    maps.insert(stem.to_string());
                }
            }
        }
    }
    let mut sorted: Vec<String> = maps.into_iter().collect();
    sorted.sort();
    sorted
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub(super) fn spawn_vgui_dialog_shell(
    commands: &mut Commands,
    schemes: &VguiSchemes,
    font: Handle<Font>,
    kind: VguiWindowKind,
    title: &str,
    pos: Vec2,
    size: Vec2,
    min_size: Vec2,
    z_index: i32,
    resizable: bool,
) -> (Entity, Entity) {
    let tracker = &schemes.tracker;
    let ctrl_bg = tracker.color("ControlBG", Color::srgba_u8(76, 88, 68, 255));
    let bright = tracker.color("BorderBright", Color::srgba_u8(136, 145, 128, 255));
    let dark = tracker.color("BorderDark", Color::srgba_u8(40, 46, 34, 255));
    let title_col = tracker.color("TitleTextColor", Color::srgba_u8(216, 222, 211, 255));

    let root = commands
        .spawn((
            kind,
            VguiDraggableWindow {
                min_size,
                resizable,
                ..default()
            },
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(pos.x),
                top: Val::Px(pos.y),
                width: Val::Px(size.x),
                height: Val::Px(size.y),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(8.0)),
                row_gap: Val::Px(6.0),
                ..default()
            },
            BackgroundColor(ctrl_bg),
            GlobalZIndex(z_index),
            Visibility::Hidden,
        ))
        .id();

    let mut body_slot = Entity::PLACEHOLDER;

    commands.entity(root).with_children(|win| {
        spawn_vgui_bevel_borders(win, bright, dark);

        // Title bar
        win.spawn((
            VguiTitleBar { window: root },
            Button,
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(24.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::horizontal(Val::Px(4.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|bar| {
            bar.spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|left| {
                left.spawn((
                    VguiSteamIconSlot,
                    ImageNode::default(),
                    Node {
                        width: Val::Px(16.0),
                        height: Val::Px(16.0),
                        ..default()
                    },
                    Visibility::Hidden,
                ));
                left.spawn((
                    Text::new(title),
                    TextFont {
                        font: font.clone(),
                        font_size: 13.0,
                        font_smoothing: bevy::text::FontSmoothing::AntiAliased,
                    },
                    TextColor(title_col),
                ));
            });

            bar.spawn((
                VguiCloseButton { window: root, kind },
                Button,
                Node {
                    width: Val::Px(18.0),
                    height: Val::Px(18.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(ctrl_bg),
            ))
            .with_children(|btn| {
                spawn_vgui_bevel_borders(btn, bright, dark);
                btn.spawn((
                    VguiCloseIconSlot,
                    ImageNode {
                        color: Color::srgb(2.2, 2.2, 2.2),
                        ..default()
                    },
                    Node {
                        width: Val::Px(16.0),
                        height: Val::Px(16.0),
                        ..default()
                    },
                    Visibility::Hidden,
                ));
            });
        });

        // Inner body container (transparent over Frame ControlBG, 0 row_gap so tabs fuse into PropertySheet)
        body_slot = win
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::ZERO,
                    row_gap: Val::Px(0.0),
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ))
            .id();

        if resizable {
            win.spawn((
                VguiResizeHandle { window: root },
                Button,
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(2.0),
                    bottom: Val::Px(2.0),
                    width: Val::Px(14.0),
                    height: Val::Px(14.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::NONE),
                ZIndex(3),
            ))
            .with_children(|grip| {
                grip.spawn((
                    VguiResizerIconSlot,
                    ImageNode::default(),
                    Node {
                        width: Val::Px(12.0),
                        height: Val::Px(12.0),
                        ..default()
                    },
                    Visibility::Hidden,
                ));
            });
        }
    });

    (root, body_slot)
}

pub(super) fn spawn_dialog_button(
    parent: &mut ChildBuilder,
    schemes: &VguiSchemes,
    font: Handle<Font>,
    label: &str,
    action: DialogButtonAction,
) {
    let tracker = &schemes.tracker;
    let ctrl_bg = tracker.color("ControlBG", Color::srgba_u8(76, 88, 68, 255));
    let bright = tracker.color("BorderBright", Color::srgba_u8(136, 145, 128, 255));
    let dark = tracker.color("BorderDark", Color::srgba_u8(40, 46, 34, 255));
    let text_col = tracker.color("LabelTextColor", Color::srgba_u8(216, 222, 211, 255));

    parent
        .spawn((
            VguiDialogButton {
                action,
                was_pressed: false,
            },
            Button,
            Node {
                padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(ctrl_bg),
        ))
        .with_children(|btn| {
            spawn_vgui_bevel_borders(btn, bright, dark);
            btn.spawn((
                Text::new(label),
                TextFont {
                    font,
                    font_size: 12.0,
                    font_smoothing: bevy::text::FontSmoothing::AntiAliased,
                },
                TextColor(text_col),
            ));
        });
}

pub fn spawn_vgui_dialogs_system(
    mut commands: Commands,
    schemes: Res<VguiSchemes>,
    loc: Res<crate::vdf::VguiLocalization>,
    fonts_opt: Option<Res<VguiFontResources>>,
    search_paths: Option<Res<VguiSearchPaths>>,
) {
    let font = fonts_opt
        .as_ref()
        .map_or_else(Handle::default, |f| f.regular.clone());

    let mut model = VguiDialogsModel::default();
    if let Some(sp) = search_paths.as_deref() {
        let scanned = scan_vfs_maps(sp);
        if !scanned.is_empty() {
            model.available_maps = scanned;
        }
    }
    commands.insert_resource(model);

    let sp_ref = search_paths.as_deref();
    options::spawn_options_dialog(&mut commands, &schemes, &loc, sp_ref, font.clone());
    create_game::spawn_create_game_dialog(&mut commands, &schemes, &loc, sp_ref, font.clone());
    server_browser::spawn_server_browser_dialog(
        &mut commands,
        &schemes,
        &loc,
        sp_ref,
        font.clone(),
    );
    player_list::spawn_player_list_dialog(&mut commands, &schemes, font.clone());
    spawn_combo_dropdown_overlay(&mut commands, &schemes, font);
}

#[allow(clippy::too_many_lines)]
fn spawn_combo_dropdown_overlay(
    commands: &mut Commands,
    schemes: &VguiSchemes,
    font: Handle<Font>,
) {
    let c = TrackerColors::from_schemes(schemes);
    commands
        .spawn((
            VguiComboDropdownOverlay,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Px(180.0),
                flex_direction: FlexDirection::Row,
                padding: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(c.ctrl_bg),
            GlobalZIndex(180),
            Visibility::Hidden,
        ))
        .with_children(|pop| {
            spawn_vgui_bevel_borders(pop, c.bright, c.dark);
            pop.spawn(Node {
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                overflow: Overflow::clip(),
                ..default()
            })
            .with_children(|list| {
                for row_idx in 0..MAX_COMBO_VISIBLE_ROWS {
                    list.spawn((
                        VguiComboDropdownItem {
                            row_idx,
                            was_pressed: false,
                        },
                        Button,
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(20.0),
                            padding: UiRect::horizontal(Val::Px(6.0)),
                            align_items: AlignItems::Center,
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            VguiComboDropdownItemLabel(row_idx),
                            Text::new(""),
                            TextFont {
                                font: font.clone(),
                                font_size: 12.0,
                                font_smoothing: bevy::text::FontSmoothing::AntiAliased,
                            },
                            TextColor(c.text),
                        ));
                    });
                }
            });
            // Right-side VGUI2 scrollbar matching original CS 1.6 ComboBox menu
            pop.spawn((
                VguiComboScrollBar,
                Node {
                    width: Val::Px(16.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Stretch,
                    ..default()
                },
                BackgroundColor(c.win_bg),
            ))
            .with_children(|sb| {
                spawn_vgui_bevel_borders(sb, c.dark, c.bright);
                sb.spawn((
                    VguiComboScrollUp { was_pressed: false },
                    Button,
                    Node {
                        width: Val::Px(16.0),
                        height: Val::Px(16.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(c.ctrl_bg),
                ))
                .with_children(|up| {
                    spawn_vgui_bevel_borders(up, c.bright, c.dark);
                    up.spawn((
                        crate::VguiUpIconSlot,
                        ImageNode::default(),
                        Node {
                            width: Val::Px(10.0),
                            height: Val::Px(10.0),
                            ..default()
                        },
                        Visibility::Hidden,
                    ));
                });
                sb.spawn((
                    VguiComboScrollTrack,
                    Button,
                    Node {
                        flex_grow: 1.0,
                        position_type: PositionType::Relative,
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ))
                .with_children(|track| {
                    track
                        .spawn((
                            VguiComboScrollThumb,
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(1.0),
                                right: Val::Px(1.0),
                                top: Val::Percent(0.0),
                                height: Val::Percent(35.0),
                                ..default()
                            },
                            BackgroundColor(c.ctrl_bg),
                        ))
                        .with_children(|thumb| {
                            spawn_vgui_bevel_borders(thumb, c.bright, c.dark);
                        });
                });
                sb.spawn((
                    VguiComboScrollDown { was_pressed: false },
                    Button,
                    Node {
                        width: Val::Px(16.0),
                        height: Val::Px(16.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(c.ctrl_bg),
                ))
                .with_children(|dn| {
                    spawn_vgui_bevel_borders(dn, c.bright, c.dark);
                    dn.spawn((
                        crate::VguiDownIconSlot,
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
        });
}

fn combo_items_for(key: TextFieldKey, model: &VguiDialogsModel) -> Vec<String> {
    match key {
        TextFieldKey::ComboMapName => model.available_maps.clone(),
        TextFieldKey::ComboResolution => vec![
            "800 x 600".to_string(),
            "1024 x 768".to_string(),
            "1280 x 720".to_string(),
            "1920 x 1080".to_string(),
        ],
        TextFieldKey::ComboCrosshairSize => vec![
            "Автоматически".to_string(),
            "Маленький".to_string(),
            "Средний".to_string(),
            "Большой".to_string(),
        ],
        _ => Vec::new(),
    }
}

fn combo_selected_idx(key: TextFieldKey, model: &VguiDialogsModel, cvars: &LiveCvarView) -> usize {
    match key {
        TextFieldKey::ComboMapName => model.selected_map_idx,
        TextFieldKey::ComboResolution => match (cvars.width, cvars.height) {
            (1024, 768) => 1,
            (1280, 720) => 2,
            (1920, 1080) => 3,
            _ => 0,
        },
        TextFieldKey::ComboCrosshairSize => match cvars.cl_crosshair_size.as_str() {
            "small" => 1,
            "medium" => 2,
            "large" => 3,
            _ => 0,
        },
        _ => 0,
    }
}

pub(crate) fn apply_combo_selection(
    key: TextFieldKey,
    idx: usize,
    model: &mut VguiDialogsModel,
    cvars: &mut LiveCvarView,
) {
    match key {
        TextFieldKey::ComboMapName => {
            if idx < model.available_maps.len() {
                model.selected_map_idx = idx;
            }
        }
        TextFieldKey::ComboResolution => {
            (cvars.width, cvars.height) = match idx {
                1 => (1024, 768),
                2 => (1280, 720),
                3 => (1920, 1080),
                _ => (800, 600),
            };
        }
        TextFieldKey::ComboCrosshairSize => {
            cvars.cl_crosshair_size = match idx {
                1 => "small".to_string(),
                2 => "medium".to_string(),
                3 => "large".to_string(),
                _ => "auto".to_string(),
            };
        }
        _ => {}
    }
}

#[allow(clippy::struct_field_names)]
#[derive(SystemParam)]
pub struct DialogInteractionQueries<'w, 's> {
    btn_q: Query<
        'w,
        's,
        (
            &'static Interaction,
            &'static mut VguiDialogButton,
            &'static mut BackgroundColor,
        ),
        (Without<VguiTabButton>, Without<VguiSelectableRow>),
    >,
    tab_q: Query<
        'w,
        's,
        (&'static Interaction, &'static mut VguiTabButton),
        (Without<VguiDialogButton>, Without<VguiSelectableRow>),
    >,
    check_q: Query<'w, 's, (&'static Interaction, &'static mut VguiCheckBox)>,
    radio_q: Query<'w, 's, (&'static Interaction, &'static mut VguiRadioButton)>,
    entry_q: Query<
        'w,
        's,
        (
            &'static Interaction,
            &'static VguiTextEntry,
            &'static GlobalTransform,
            &'static ComputedNode,
        ),
    >,
    row_q: Query<
        'w,
        's,
        (&'static Interaction, &'static VguiSelectableRow),
        Without<VguiDialogButton>,
    >,
    slider_q: Query<
        'w,
        's,
        (
            &'static Interaction,
            &'static VguiSliderTrack,
            &'static GlobalTransform,
            &'static ComputedNode,
        ),
    >,
    combo_item_q: Query<
        'w,
        's,
        (
            &'static Interaction,
            &'static mut VguiComboDropdownItem,
            &'static mut BackgroundColor,
        ),
        (
            Without<VguiDialogButton>,
            Without<VguiTabButton>,
            Without<VguiSelectableRow>,
        ),
    >,
    combo_up_q: Query<'w, 's, (&'static Interaction, &'static mut VguiComboScrollUp)>,
    combo_down_q: Query<'w, 's, (&'static Interaction, &'static mut VguiComboScrollDown)>,
    combo_track_q: Query<
        'w,
        's,
        (
            &'static Interaction,
            &'static GlobalTransform,
            &'static ComputedNode,
        ),
        With<VguiComboScrollTrack>,
    >,
}

fn dispatch_dialog_action(
    action: DialogButtonAction,
    model: &mut VguiDialogsModel,
    cvars: &mut LiveCvarView,
    dialogs: &mut VguiDialogState,
    bind_events: &mut EventWriter<BindChangeEvent>,
    map_events: &mut EventWriter<LoadMapRequestEvent>,
    match_vm: &VguiMatchViewModel,
) {
    if let DialogButtonAction::ToggleCombo(key) = action {
        if model.open_combo == Some(key) {
            model.open_combo = None;
        } else {
            model.open_combo = Some(key);
            model.combo_scroll = 0;
        }
        return;
    }
    let rem = options::handle_options_action(action, model, cvars, dialogs, bind_events);
    let rem =
        rem.and_then(|a| create_game::handle_create_game_action(a, model, dialogs, map_events));
    let rem = rem
        .and_then(|a| server_browser::handle_server_browser_action(a, model, dialogs, map_events));
    if let Some(a) = rem {
        let _ = player_list::handle_player_list_action(a, model, dialogs, match_vm);
    }
}

fn keycode_to_char(key: KeyCode, shift: bool) -> Option<char> {
    let ch = match key {
        KeyCode::KeyA => 'a',
        KeyCode::KeyB => 'b',
        KeyCode::KeyC => 'c',
        KeyCode::KeyD => 'd',
        KeyCode::KeyE => 'e',
        KeyCode::KeyF => 'f',
        KeyCode::KeyG => 'g',
        KeyCode::KeyH => 'h',
        KeyCode::KeyI => 'i',
        KeyCode::KeyJ => 'j',
        KeyCode::KeyK => 'k',
        KeyCode::KeyL => 'l',
        KeyCode::KeyM => 'm',
        KeyCode::KeyN => 'n',
        KeyCode::KeyO => 'o',
        KeyCode::KeyP => 'p',
        KeyCode::KeyQ => 'q',
        KeyCode::KeyR => 'r',
        KeyCode::KeyS => 's',
        KeyCode::KeyT => 't',
        KeyCode::KeyU => 'u',
        KeyCode::KeyV => 'v',
        KeyCode::KeyW => 'w',
        KeyCode::KeyX => 'x',
        KeyCode::KeyY => 'y',
        KeyCode::KeyZ => 'z',
        KeyCode::Digit0 => '0',
        KeyCode::Digit1 => '1',
        KeyCode::Digit2 => '2',
        KeyCode::Digit3 => '3',
        KeyCode::Digit4 => '4',
        KeyCode::Digit5 => '5',
        KeyCode::Digit6 => '6',
        KeyCode::Digit7 => '7',
        KeyCode::Digit8 => '8',
        KeyCode::Digit9 => '9',
        KeyCode::Space => ' ',
        KeyCode::Minus => {
            if shift {
                '_'
            } else {
                '-'
            }
        }
        KeyCode::Period => '.',
        _ => return None,
    };
    Some(if shift && ch.is_ascii_alphabetic() {
        ch.to_ascii_uppercase()
    } else {
        ch
    })
}

const TEXT_ENTRY_PAD_X: f32 = 6.0;
const TEXT_ENTRY_CHAR_W: f32 = 6.5;

fn text_field_str(model: &VguiDialogsModel, key: TextFieldKey) -> Option<&str> {
    match key {
        TextFieldKey::OptionsPlayerName => Some(&model.player_name),
        TextFieldKey::CreateBotCount => Some(&model.create_bot_count),
        TextFieldKey::CreateHostname => Some(&model.create_hostname),
        TextFieldKey::CreateMaxPlayers => Some(&model.create_max_players_text),
        TextFieldKey::CreatePassword => Some(&model.create_password),
        _ => None,
    }
}

fn char_to_byte_idx(s: &str, char_idx: usize) -> usize {
    s.char_indices().nth(char_idx).map_or(s.len(), |(b, _)| b)
}

fn text_entry_char_at_cursor(text: &str, cursor_x: f32, left_x: f32) -> usize {
    let rel = (cursor_x - left_x - TEXT_ENTRY_PAD_X).max(0.0);
    ((rel / TEXT_ENTRY_CHAR_W).round() as usize).min(text.chars().count())
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub fn update_vgui_dialogs_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    schemes: Res<VguiSchemes>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut dialogs: ResMut<VguiDialogState>,
    mut model: ResMut<VguiDialogsModel>,
    mut cvars: ResMut<LiveCvarView>,
    match_vm: Res<VguiMatchViewModel>,
    mut bind_events: EventWriter<BindChangeEvent>,
    mut map_events: EventWriter<LoadMapRequestEvent>,
    mut audio_events: EventWriter<VguiAudioEvent>,
    mut wheel_events: EventReader<bevy::input::mouse::MouseWheel>,
    mut vis_sets: ParamSet<(
        Query<&mut Visibility, With<VguiOptionsDialogRoot>>,
        Query<&mut Visibility, With<VguiCreateGameDialogRoot>>,
        Query<&mut Visibility, With<VguiServerBrowserDialogRoot>>,
        Query<&mut Visibility, With<VguiPlayerListDialogRoot>>,
    )>,
    mut ui: DialogInteractionQueries,
) {
    fn set_vis<F: bevy::ecs::query::QueryFilter>(q: &mut Query<&mut Visibility, F>, open: bool) {
        let target = if open {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        for mut v in q.iter_mut() {
            if *v != target {
                *v = target;
            }
        }
    }

    let c = TrackerColors::from_schemes(&schemes);
    set_vis(&mut vis_sets.p0(), dialogs.options_open);
    set_vis(&mut vis_sets.p1(), dialogs.create_game_open);
    set_vis(&mut vis_sets.p2(), dialogs.server_browser_open);
    set_vis(&mut vis_sets.p3(), dialogs.player_list_open);

    if !dialogs.any_open() {
        model.capturing_bind_idx = None;
        model.focused_text_field = None;
        model.text_selection_anchor = None;
        model.dragging_text_field = None;
        model.open_combo = None;
        model.dragging_combo_scroll = false;
        return;
    }

    let cursor_pos = windows.get_single().ok().and_then(Window::cursor_position);
    let now = time.elapsed_secs_f64();

    if !mouse.pressed(MouseButton::Left) {
        model.dragging_combo_scroll = false;
        if model.dragging_text_field.is_some() {
            model.dragging_text_field = None;
            if model.text_selection_anchor == Some(model.text_cursor_pos) {
                model.text_selection_anchor = None;
            }
        }
    }

    if let Some(open_key) = model.open_combo {
        let items = combo_items_for(open_key, &model);
        let max_scroll = items.len().saturating_sub(MAX_COMBO_VISIBLE_ROWS);
        for ev in wheel_events.read() {
            if ev.y < 0.0 {
                model.combo_scroll = (model.combo_scroll + 1).min(max_scroll);
            } else if ev.y > 0.0 {
                model.combo_scroll = model.combo_scroll.saturating_sub(1);
            }
        }
        for (interaction, mut up) in &mut ui.combo_up_q {
            if *interaction == Interaction::Pressed {
                if !up.was_pressed {
                    up.was_pressed = true;
                    model.combo_scroll = model.combo_scroll.saturating_sub(1);
                }
            } else {
                up.was_pressed = false;
            }
        }
        for (interaction, mut dn) in &mut ui.combo_down_q {
            if *interaction == Interaction::Pressed {
                if !dn.was_pressed {
                    dn.was_pressed = true;
                    model.combo_scroll = (model.combo_scroll + 1).min(max_scroll);
                }
            } else {
                dn.was_pressed = false;
            }
        }
        for (interaction, gt, computed) in &ui.combo_track_q {
            if *interaction == Interaction::Pressed {
                model.dragging_combo_scroll = true;
            }
            if model.dragging_combo_scroll
                && let Some(cursor) = cursor_pos
            {
                let inv = computed.inverse_scale_factor();
                let h = (computed.size().y * inv).max(1.0);
                let top_y = gt.translation().y * inv - h * 0.5;
                let t = ((cursor.y - top_y) / h).clamp(0.0, 1.0);
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                {
                    model.combo_scroll = (t * max_scroll as f32).round() as usize;
                }
            }
        }
        let selected = combo_selected_idx(open_key, &model, &cvars);
        for (interaction, mut item, mut bg) in &mut ui.combo_item_q {
            let abs_idx = model.combo_scroll + item.row_idx;
            match interaction {
                Interaction::Pressed => {
                    if !item.was_pressed {
                        item.was_pressed = true;
                        audio_events.send(VguiAudioEvent {
                            sound_path: "UI/buttonclick.wav".to_string(),
                        });
                        apply_combo_selection(open_key, abs_idx, &mut model, &mut cvars);
                        model.open_combo = None;
                        model.dragging_combo_scroll = false;
                    }
                    bg.0 = c.select_bg;
                }
                Interaction::Hovered => {
                    item.was_pressed = false;
                    bg.0 = c.select_bg;
                }
                Interaction::None => {
                    item.was_pressed = false;
                    bg.0 = if abs_idx == selected {
                        c.select_bg
                    } else {
                        Color::NONE
                    };
                }
            }
        }
    } else {
        wheel_events.clear();
        model.dragging_combo_scroll = false;
        for (_, mut item, _) in &mut ui.combo_item_q {
            item.was_pressed = false;
        }
    }

    // Key capture for Options Keyboard rebinding
    if dialogs.options_open
        && let Some(idx) = model.capturing_bind_idx
        && let Some(key) = keyboard.get_just_pressed().next().copied()
    {
        if key != KeyCode::Escape {
            let key_name = format!("{key:?}").replace("Key", "").replace("Digit", "");
            if let Some(row) = model.key_binds.get_mut(idx) {
                row.trigger.clone_from(&key_name);
                bind_events.send(BindChangeEvent {
                    context: row.context.clone(),
                    action: row.action.clone(),
                    trigger: key_name,
                });
            }
        }
        model.capturing_bind_idx = None;
    } else if let Some(field) = model.focused_text_field {
        let shift = keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight);
        let ctrl =
            keyboard.pressed(KeyCode::ControlLeft) || keyboard.pressed(KeyCode::ControlRight);
        let mut cursor = model.text_cursor_pos;
        let mut anchor = model.text_selection_anchor;
        let mut unfocus = false;
        let mut edited = false;

        let target_buf: Option<&mut String> = match field {
            TextFieldKey::OptionsPlayerName => Some(&mut model.player_name),
            TextFieldKey::CreateBotCount => Some(&mut model.create_bot_count),
            TextFieldKey::CreateHostname => Some(&mut model.create_hostname),
            TextFieldKey::CreateMaxPlayers => Some(&mut model.create_max_players_text),
            TextFieldKey::CreatePassword => Some(&mut model.create_password),
            _ => None,
        };
        if let Some(buf) = target_buf {
            let delete_selection =
                |b: &mut String, cur: &mut usize, anc: &mut Option<usize>| -> bool {
                    if let Some(a) = *anc
                        && a != *cur
                    {
                        let len = b.chars().count();
                        let lo = a.min(*cur).min(len);
                        let hi = a.max(*cur).min(len);
                        let lo_b = char_to_byte_idx(b, lo);
                        let hi_b = char_to_byte_idx(b, hi);
                        b.replace_range(lo_b..hi_b, "");
                        *cur = lo;
                        *anc = None;
                        return true;
                    }
                    *anc = None;
                    false
                };

            cursor = cursor.min(buf.chars().count());
            for &key in keyboard.get_just_pressed() {
                if ctrl && key == KeyCode::KeyA {
                    anchor = Some(0);
                    cursor = buf.chars().count();
                    edited = true;
                } else if key == KeyCode::ArrowLeft {
                    if shift {
                        if anchor.is_none() {
                            anchor = Some(cursor);
                        }
                        cursor = cursor.saturating_sub(1);
                    } else if let Some(a) = anchor
                        && a != cursor
                    {
                        cursor = a.min(cursor);
                        anchor = None;
                    } else {
                        anchor = None;
                        cursor = cursor.saturating_sub(1);
                    }
                    edited = true;
                } else if key == KeyCode::ArrowRight {
                    let len = buf.chars().count();
                    if shift {
                        if anchor.is_none() {
                            anchor = Some(cursor);
                        }
                        cursor = (cursor + 1).min(len);
                    } else if let Some(a) = anchor
                        && a != cursor
                    {
                        cursor = a.max(cursor).min(len);
                        anchor = None;
                    } else {
                        anchor = None;
                        cursor = (cursor + 1).min(len);
                    }
                    edited = true;
                } else if key == KeyCode::Home {
                    if shift && anchor.is_none() {
                        anchor = Some(cursor);
                    } else if !shift {
                        anchor = None;
                    }
                    cursor = 0;
                    edited = true;
                } else if key == KeyCode::End {
                    if shift && anchor.is_none() {
                        anchor = Some(cursor);
                    } else if !shift {
                        anchor = None;
                    }
                    cursor = buf.chars().count();
                    edited = true;
                } else if key == KeyCode::Backspace {
                    if !delete_selection(buf, &mut cursor, &mut anchor) && cursor > 0 {
                        let lo_b = char_to_byte_idx(buf, cursor - 1);
                        let hi_b = char_to_byte_idx(buf, cursor);
                        buf.replace_range(lo_b..hi_b, "");
                        cursor -= 1;
                    }
                    edited = true;
                } else if key == KeyCode::Delete {
                    if !delete_selection(buf, &mut cursor, &mut anchor)
                        && cursor < buf.chars().count()
                    {
                        let lo_b = char_to_byte_idx(buf, cursor);
                        let hi_b = char_to_byte_idx(buf, cursor + 1);
                        buf.replace_range(lo_b..hi_b, "");
                    }
                    edited = true;
                } else if key == KeyCode::Enter || key == KeyCode::Escape {
                    unfocus = true;
                    break;
                } else if !ctrl && let Some(ch) = keycode_to_char(key, shift) {
                    delete_selection(buf, &mut cursor, &mut anchor);
                    if buf.chars().count() < 32 {
                        let ins_b = char_to_byte_idx(buf, cursor);
                        buf.insert(ins_b, ch);
                        cursor += 1;
                        edited = true;
                    }
                }
            }
        }
        model.text_cursor_pos = cursor;
        model.text_selection_anchor = anchor;
        if edited {
            model.last_text_edit_time = now;
        }
        if unfocus {
            model.focused_text_field = None;
            model.text_selection_anchor = None;
        }
    }

    for (interaction, mut btn, mut bg) in &mut ui.btn_q {
        match interaction {
            Interaction::Pressed => {
                bg.0 = c.win_bg;
                if !btn.was_pressed {
                    btn.was_pressed = true;
                    audio_events.send(VguiAudioEvent {
                        sound_path: "UI/buttonclick.wav".to_string(),
                    });
                    dispatch_dialog_action(
                        btn.action.clone(),
                        &mut model,
                        &mut cvars,
                        &mut dialogs,
                        &mut bind_events,
                        &mut map_events,
                        &match_vm,
                    );
                }
            }
            Interaction::Hovered => {
                btn.was_pressed = false;
                bg.0 = c.armed_bg;
            }
            Interaction::None => {
                btn.was_pressed = false;
                bg.0 = c.ctrl_bg;
            }
        }
    }

    for (interaction, mut tab) in &mut ui.tab_q {
        if *interaction == Interaction::Pressed {
            if !tab.was_pressed {
                tab.was_pressed = true;
                audio_events.send(VguiAudioEvent {
                    sound_path: "UI/buttonclick.wav".to_string(),
                });
                match tab.group {
                    TabGroup::Options => model.options_tab = OptionsTab::from_index(tab.index),
                    TabGroup::CreateGame => model.create_game_tab = tab.index,
                    TabGroup::ServerBrowser => {
                        model.browser_tab = ServerBrowserTab::from_index(tab.index);
                    }
                }
                model.open_combo = None;
            }
        } else {
            tab.was_pressed = false;
        }
    }

    for (interaction, mut chk) in &mut ui.check_q {
        if *interaction == Interaction::Pressed {
            if !chk.was_pressed {
                chk.was_pressed = true;
                audio_events.send(VguiAudioEvent {
                    sound_path: "UI/buttonclick.wav".to_string(),
                });
                dispatch_dialog_action(
                    chk.action.clone(),
                    &mut model,
                    &mut cvars,
                    &mut dialogs,
                    &mut bind_events,
                    &mut map_events,
                    &match_vm,
                );
            }
        } else {
            chk.was_pressed = false;
        }
    }

    for (interaction, mut rad) in &mut ui.radio_q {
        if *interaction == Interaction::Pressed {
            if !rad.was_pressed {
                rad.was_pressed = true;
                audio_events.send(VguiAudioEvent {
                    sound_path: "UI/buttonclick.wav".to_string(),
                });
                dispatch_dialog_action(
                    rad.action.clone(),
                    &mut model,
                    &mut cvars,
                    &mut dialogs,
                    &mut bind_events,
                    &mut map_events,
                    &match_vm,
                );
            }
        } else {
            rad.was_pressed = false;
        }
    }

    let just_clicked_left = mouse.just_pressed(MouseButton::Left);
    for (interaction, entry, gt, computed) in &ui.entry_q {
        if !entry.editable {
            continue;
        }
        let inv = computed.inverse_scale_factor();
        let w = computed.size().x * inv;
        let left_x = gt.translation().x * inv - w * 0.5;
        let text_len = text_field_str(&model, entry.key).map_or(0, |s| s.chars().count());
        let clicked_idx = cursor_pos.map_or(text_len, |cp| {
            text_field_str(&model, entry.key)
                .map_or(0, |s| text_entry_char_at_cursor(s, cp.x, left_x))
        });

        if *interaction == Interaction::Pressed && just_clicked_left {
            let is_double = model.last_text_click_field == Some(entry.key)
                && (now - model.last_text_click_time) <= 0.35;
            model.focused_text_field = Some(entry.key);
            model.last_text_edit_time = now;
            if is_double {
                model.text_selection_anchor = Some(0);
                model.text_cursor_pos = text_len;
                model.dragging_text_field = None;
                model.last_text_click_time = -10.0;
            } else {
                model.text_cursor_pos = clicked_idx;
                model.text_selection_anchor = Some(clicked_idx);
                model.dragging_text_field = Some(entry.key);
                model.last_text_click_time = now;
                model.last_text_click_field = Some(entry.key);
            }
        } else if model.dragging_text_field == Some(entry.key) && mouse.pressed(MouseButton::Left) {
            model.text_cursor_pos = clicked_idx;
            model.last_text_edit_time = now;
        }
    }

    for (interaction, row) in &ui.row_q {
        if *interaction == Interaction::Pressed {
            match row.kind {
                SelectableRowKind::KeyBind => model.selected_bind_idx = row.index,
                SelectableRowKind::Server => {
                    let filtered = filtered_servers(&model);
                    if let Some(&(real_idx, _)) = filtered.get(row.index) {
                        model.selected_server_idx = Some(real_idx);
                    }
                }
                SelectableRowKind::Player => model.selected_player_idx = row.index,
            }
        }
    }

    if let Some(cursor) = cursor_pos {
        for (interaction, track, gt, computed) in &ui.slider_q {
            if *interaction == Interaction::Pressed {
                let inv = computed.inverse_scale_factor();
                let w = (computed.size().x * inv).max(1.0);
                let left_x = gt.translation().x * inv - w * 0.5;
                let t = ((cursor.x - left_x) / w).clamp(0.0, 1.0);
                let val = track.min + t * (track.max - track.min);
                match track.key {
                    SliderKey::Sensitivity => cvars.sensitivity = val,
                    SliderKey::Volume => cvars.volume = val,
                    SliderKey::MusicVolume => cvars.mp3volume = val,
                    SliderKey::Gamma => cvars.gamma = val,
                    SliderKey::VoiceReceive => model.voice_receive_volume = val,
                }
            }
        }
    }
}

#[allow(clippy::struct_field_names)]
#[derive(SystemParam)]
pub struct WidgetSyncQueries<'w, 's> {
    tab_btn_q: Query<
        'w,
        's,
        (
            &'static VguiTabButton,
            &'static mut BackgroundColor,
            &'static mut Node,
        ),
        (
            Without<VguiSelectableRow>,
            Without<VguiTabPane>,
            Without<VguiSliderThumb>,
            Without<VguiComboDropdownOverlay>,
            Without<VguiComboDropdownItem>,
        ),
    >,
    tab_label_q:
        Query<'w, 's, (&'static VguiTabLabel, &'static mut TextColor), Without<VguiCheckLabel>>,
    pane_q: Query<
        'w,
        's,
        (&'static VguiTabPane, &'static mut Node),
        (Without<VguiSliderThumb>, Without<VguiTabButton>),
    >,
    check_q: Query<
        'w,
        's,
        (
            &'static VguiCheckMark,
            &'static mut ImageNode,
            &'static mut Visibility,
        ),
        (Without<VguiRadioDot>, Without<VguiComboDropdownOverlay>),
    >,
    check_label_q: Query<
        'w,
        's,
        (&'static VguiCheckLabel, &'static mut TextColor),
        (
            Without<VguiTabLabel>,
            Without<VguiCheckMark>,
            Without<VguiTextEntryLabel>,
            Without<VguiSliderReadout>,
            Without<VguiKeyBindCell>,
            Without<VguiKeyBindCaptureHint>,
            Without<VguiServerRowCell>,
            Without<VguiPlayerRowCell>,
        ),
    >,
    radio_q: Query<'w, 's, (&'static VguiRadioDot, &'static mut Visibility)>,
    entry_label_q: Query<
        'w,
        's,
        (&'static VguiTextEntryLabel, &'static mut Text),
        (
            Without<VguiCheckMark>,
            Without<VguiSliderReadout>,
            Without<VguiKeyBindCell>,
            Without<VguiKeyBindCaptureHint>,
            Without<VguiServerRowCell>,
            Without<VguiPlayerRowCell>,
        ),
    >,
    slider_thumb_q:
        Query<'w, 's, (&'static VguiSliderThumb, &'static mut Node), Without<VguiTabPane>>,
    slider_readout_q: Query<
        'w,
        's,
        (&'static VguiSliderReadout, &'static mut Text),
        (
            Without<VguiCheckMark>,
            Without<VguiTextEntryLabel>,
            Without<VguiKeyBindCell>,
            Without<VguiKeyBindCaptureHint>,
            Without<VguiServerRowCell>,
            Without<VguiPlayerRowCell>,
        ),
    >,
    row_bg_q: Query<
        'w,
        's,
        (&'static VguiSelectableRow, &'static mut BackgroundColor),
        Without<VguiTabButton>,
    >,
    bind_cell_q: Query<
        'w,
        's,
        (&'static VguiKeyBindCell, &'static mut Text),
        (
            Without<VguiCheckMark>,
            Without<VguiTextEntryLabel>,
            Without<VguiSliderReadout>,
            Without<VguiKeyBindCaptureHint>,
            Without<VguiServerRowCell>,
            Without<VguiPlayerRowCell>,
        ),
    >,
    bind_hint_q: Query<
        'w,
        's,
        &'static mut Text,
        (
            With<VguiKeyBindCaptureHint>,
            Without<VguiCheckMark>,
            Without<VguiTextEntryLabel>,
            Without<VguiSliderReadout>,
            Without<VguiKeyBindCell>,
            Without<VguiServerRowCell>,
            Without<VguiPlayerRowCell>,
        ),
    >,
    server_cell_q: Query<
        'w,
        's,
        (&'static VguiServerRowCell, &'static mut Text),
        (
            Without<VguiCheckMark>,
            Without<VguiTextEntryLabel>,
            Without<VguiSliderReadout>,
            Without<VguiKeyBindCell>,
            Without<VguiKeyBindCaptureHint>,
            Without<VguiPlayerRowCell>,
        ),
    >,
    player_cell_q: Query<
        'w,
        's,
        (&'static VguiPlayerRowCell, &'static mut Text),
        (
            Without<VguiCheckMark>,
            Without<VguiTextEntryLabel>,
            Without<VguiSliderReadout>,
            Without<VguiKeyBindCell>,
            Without<VguiKeyBindCaptureHint>,
            Without<VguiServerRowCell>,
            Without<VguiComboDropdownItemLabel>,
        ),
    >,
    combo_overlay_q: Query<
        'w,
        's,
        (&'static mut Node, &'static mut Visibility),
        (
            With<VguiComboDropdownOverlay>,
            Without<VguiTabButton>,
            Without<VguiTabPane>,
            Without<VguiSliderThumb>,
            Without<VguiComboDropdownItem>,
            Without<VguiRadioDot>,
            Without<VguiCheckMark>,
        ),
    >,
    combo_anchor_q: Query<
        'w,
        's,
        (
            &'static VguiComboBoxAnchor,
            &'static GlobalTransform,
            &'static ComputedNode,
        ),
    >,
    combo_row_q: Query<
        'w,
        's,
        (&'static VguiComboDropdownItem, &'static mut Node),
        (
            Without<VguiComboDropdownOverlay>,
            Without<VguiTabButton>,
            Without<VguiTabPane>,
            Without<VguiSliderThumb>,
        ),
    >,
    combo_label_q: Query<
        'w,
        's,
        (&'static VguiComboDropdownItemLabel, &'static mut Text),
        (
            Without<VguiCheckMark>,
            Without<VguiTextEntryLabel>,
            Without<VguiSliderReadout>,
            Without<VguiKeyBindCell>,
            Without<VguiKeyBindCaptureHint>,
            Without<VguiServerRowCell>,
            Without<VguiPlayerRowCell>,
        ),
    >,
}

#[allow(clippy::too_many_lines)]
pub fn sync_vgui_dialog_widgets_system(
    dialogs: Res<VguiDialogState>,
    schemes: Res<VguiSchemes>,
    icons: Res<crate::VguiIcons>,
    model: Res<VguiDialogsModel>,
    cvars: Res<LiveCvarView>,
    match_vm: Res<VguiMatchViewModel>,
    mut q: WidgetSyncQueries,
) {
    if !dialogs.any_open() {
        for (_, mut vis) in &mut q.combo_overlay_q {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
        }
        return;
    }
    let c = TrackerColors::from_schemes(&schemes);

    for (tab, mut bg, mut node) in &mut q.tab_btn_q {
        let active = match tab.group {
            TabGroup::Options => model.options_tab.to_index() == tab.index,
            TabGroup::CreateGame => model.create_game_tab == tab.index,
            TabGroup::ServerBrowser => model.browser_tab.to_index() == tab.index,
        };
        bg.0 = c.ctrl_bg;
        node.margin.top = if active { Val::Px(0.0) } else { Val::Px(2.0) };
        node.padding.top = if active { Val::Px(5.0) } else { Val::Px(4.0) };
        node.padding.bottom = if active { Val::Px(5.0) } else { Val::Px(4.0) };
    }

    for (tab_lbl, mut color) in &mut q.tab_label_q {
        let active = match tab_lbl.group {
            TabGroup::Options => model.options_tab.to_index() == tab_lbl.index,
            TabGroup::CreateGame => model.create_game_tab == tab_lbl.index,
            TabGroup::ServerBrowser => model.browser_tab.to_index() == tab_lbl.index,
        };
        let next = if active { c.gold } else { c.text };
        if color.0 != next {
            color.0 = next;
        }
    }

    for (pane, mut node) in &mut q.pane_q {
        let active = match pane.group {
            TabGroup::Options => model.options_tab.to_index() == pane.index,
            TabGroup::CreateGame => model.create_game_tab == pane.index,
            TabGroup::ServerBrowser => true,
        };
        node.display = if active { Display::Flex } else { Display::None };
    }

    let check_state = |key: CheckStateKey| match key {
        CheckStateKey::RawInput => cvars.m_rawinput,
        CheckStateKey::MouseFilter => cvars.m_filter,
        CheckStateKey::Fullscreen => cvars.fullscreen,
        CheckStateKey::RightHand => cvars.cl_righthand,
        CheckStateKey::CrosshairTranslucent => cvars.cl_crosshair_translucent,
        CheckStateKey::VoiceEnable => model.voice_enabled,
        CheckStateKey::CreateEnableBots => model.create_bots_enabled,
        CheckStateKey::CreateSvLan => model.create_sv_lan,
        CheckStateKey::BotFlag(bit) => (model.create_bot_flags & (1u16 << bit)) != 0,
        CheckStateKey::ServerFilterNonEmpty => model.filter_non_empty,
    };

    for (chk, mut img, mut vis) in &mut q.check_q {
        if let Some(ref handle) = icons.check_icon
            && img.image != *handle
        {
            img.image = handle.clone();
        }
        let next = if check_state(chk.0) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *vis != next {
            *vis = next;
        }
    }

    for (lbl, mut color) in &mut q.check_label_q {
        let next = if check_state(lbl.0) { c.gold } else { c.text };
        if color.0 != next {
            color.0 = next;
        }
    }

    for (dot, mut vis) in &mut q.radio_q {
        let next = if model.create_bot_difficulty == dot.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *vis != next {
            *vis = next;
        }
    }

    for (lbl, mut txt) in &mut q.entry_label_q {
        let val: String = match lbl.0 {
            TextFieldKey::OptionsPlayerName => model.player_name.clone(),
            TextFieldKey::CreateBotCount => model.create_bot_count.clone(),
            TextFieldKey::CreateHostname => model.create_hostname.clone(),
            TextFieldKey::CreateMaxPlayers => model.create_max_players_text.clone(),
            TextFieldKey::CreatePassword => "*".repeat(model.create_password.len()),
            TextFieldKey::ComboMapName => model
                .available_maps
                .get(model.selected_map_idx)
                .cloned()
                .unwrap_or_else(|| "de_dust2".to_string()),
            TextFieldKey::ComboResolution => format!("{} x {}", cvars.width, cvars.height),
            TextFieldKey::ComboCrosshairSize => match cvars.cl_crosshair_size.as_str() {
                "small" => "Маленький".to_string(),
                "medium" => "Средний".to_string(),
                "large" => "Большой".to_string(),
                _ => "Авто-размер".to_string(),
            },
        };
        if **txt != val {
            (**txt) = val;
        }
    }

    let slider_pct = |key: SliderKey| -> (f32, String) {
        match key {
            SliderKey::Sensitivity => (
                ((cvars.sensitivity - 0.2) / 19.8).clamp(0.0, 1.0),
                format!("{:.1}", cvars.sensitivity),
            ),
            SliderKey::Volume => (
                cvars.volume.clamp(0.0, 1.0),
                format!("{:.0}%", cvars.volume * 100.0),
            ),
            SliderKey::MusicVolume => (
                cvars.mp3volume.clamp(0.0, 1.0),
                format!("{:.0}%", cvars.mp3volume * 100.0),
            ),
            SliderKey::Gamma => (
                ((cvars.gamma - 0.5) / 2.5).clamp(0.0, 1.0),
                format!("{:.2}", cvars.gamma),
            ),
            SliderKey::VoiceReceive => (
                model.voice_receive_volume.clamp(0.0, 1.0),
                format!("{:.0}%", model.voice_receive_volume * 100.0),
            ),
        }
    };

    for (thumb, mut node) in &mut q.slider_thumb_q {
        let (pct, _) = slider_pct(thumb.0);
        node.left = Val::Percent((pct * 94.0).clamp(0.0, 94.0));
    }
    for (ro, mut txt) in &mut q.slider_readout_q {
        let (_, s) = slider_pct(ro.0);
        if **txt != s {
            (**txt) = s;
        }
    }

    let filtered = filtered_servers(&model);
    for (row, mut bg) in &mut q.row_bg_q {
        let selected = match row.kind {
            SelectableRowKind::KeyBind => model.selected_bind_idx == row.index,
            SelectableRowKind::Server => filtered
                .get(row.index)
                .is_some_and(|(real_idx, _)| model.selected_server_idx == Some(*real_idx)),
            SelectableRowKind::Player => model.selected_player_idx == row.index,
        };
        bg.0 = if selected { c.select_bg } else { Color::NONE };
    }

    for (cell, mut txt) in &mut q.bind_cell_q {
        let val = model.key_binds.get(cell.row_idx).map_or("", |r| {
            if cell.is_key_col {
                if r.trigger.is_empty() {
                    "<нет>"
                } else {
                    r.trigger.as_str()
                }
            } else {
                r.label
            }
        });
        if **txt != val {
            (**txt) = val.to_string();
        }
    }

    let hint_str = if model.capturing_bind_idx.is_some() {
        "Нажмите клавишу (Esc — отмена)..."
    } else {
        ""
    };
    for mut txt in &mut q.bind_hint_q {
        if **txt != hint_str {
            (**txt) = hint_str.to_string();
        }
    }

    for (cell, mut txt) in &mut q.server_cell_q {
        let val = filtered
            .get(cell.row_idx)
            .map_or_else(String::new, |(_, srv)| match cell.col_idx {
                0 => srv.name.clone(),
                1 => srv.address.clone(),
                2 => srv.game.clone(),
                3 => srv.players.clone(),
                4 => srv.map.clone(),
                _ => srv.ping.to_string(),
            });
        if **txt != val {
            (**txt) = val;
        }
    }

    for (cell, mut txt) in &mut q.player_cell_q {
        let val = if match_vm.players.is_empty() && cell.row_idx == 0 {
            let name = if match_vm.local_player_name.is_empty() {
                "LocalPlayer"
            } else {
                match_vm.local_player_name.as_str()
            };
            let team = match match_vm.local_team {
                CsTeam::Terrorist => "T",
                CsTeam::CounterTerrorist => "CT",
                CsTeam::Spectator => "Spec",
                CsTeam::Unassigned => "-",
            };
            match cell.col_idx {
                0 => name.to_string(),
                1 => team.to_string(),
                2 => match_vm.local_frags.to_string(),
                _ => "Активен".to_string(),
            }
        } else {
            match_vm
                .players
                .get(cell.row_idx)
                .map_or_else(String::new, |p| {
                    let team = match p.team {
                        CsTeam::Terrorist => "T",
                        CsTeam::CounterTerrorist => "CT",
                        CsTeam::Spectator => "Spec",
                        CsTeam::Unassigned => "-",
                    };
                    let muted = model.muted_player_ids.contains(&p.id) || p.muted;
                    match cell.col_idx {
                        0 => p.name.clone(),
                        1 => team.to_string(),
                        2 => p.frags.to_string(),
                        _ => if muted {
                            "Заглушен"
                        } else {
                            "Активен"
                        }
                        .to_string(),
                    }
                })
        };
        if **txt != val {
            (**txt) = val;
        }
    }

    if let Some(open_key) = model.open_combo {
        let items = combo_items_for(open_key, &model);
        let anchor = q.combo_anchor_q.iter().find(|(a, _, _)| a.0 == open_key);
        for (mut node, mut vis) in &mut q.combo_overlay_q {
            if let Some((_, gt, computed)) = anchor {
                let inv = computed.inverse_scale_factor();
                let sz = computed.size() * inv;
                let center = gt.translation().truncate() * inv;
                node.left = Val::Px(center.x - sz.x * 0.5);
                node.top = Val::Px(center.y + sz.y * 0.5);
                node.width = Val::Px(sz.x.max(120.0));
                *vis = Visibility::Inherited;
            } else {
                *vis = Visibility::Hidden;
            }
        }
        for (item, mut node) in &mut q.combo_row_q {
            let abs_idx = model.combo_scroll + item.row_idx;
            node.display = if abs_idx < items.len() {
                Display::Flex
            } else {
                Display::None
            };
        }
        for (lbl, mut txt) in &mut q.combo_label_q {
            let abs_idx = model.combo_scroll + lbl.0;
            let next = items.get(abs_idx).map_or("", String::as_str);
            if **txt != next {
                (**txt) = next.to_string();
            }
        }
    } else {
        for (_, mut vis) in &mut q.combo_overlay_q {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
        }
    }
}

/// Syncs ComboBox scrollbar thumb geometry and TextEntry caret/selection visuals.
#[allow(clippy::too_many_arguments)]
pub fn sync_vgui_combo_scroll_and_text_fx_system(
    time: Res<Time>,
    dialogs: Res<VguiDialogState>,
    model: Res<VguiDialogsModel>,
    mut sb_q: Query<
        &mut Node,
        (
            With<VguiComboScrollBar>,
            Without<VguiComboScrollThumb>,
            Without<VguiTextCaret>,
            Without<VguiTextSelectionHighlight>,
        ),
    >,
    mut thumb_q: Query<
        &mut Node,
        (
            With<VguiComboScrollThumb>,
            Without<VguiComboScrollBar>,
            Without<VguiTextCaret>,
            Without<VguiTextSelectionHighlight>,
        ),
    >,
    mut caret_q: Query<
        (&VguiTextCaret, &mut Node, &mut Visibility),
        (
            Without<VguiComboScrollBar>,
            Without<VguiComboScrollThumb>,
            Without<VguiTextSelectionHighlight>,
            Without<VguiTabBottomBorder>,
        ),
    >,
    mut sel_q: Query<
        (&VguiTextSelectionHighlight, &mut Node, &mut Visibility),
        (
            Without<VguiComboScrollBar>,
            Without<VguiComboScrollThumb>,
            Without<VguiTextCaret>,
            Without<VguiTabBottomBorder>,
        ),
    >,
    mut tab_bottom_q: Query<
        (&VguiTabBottomBorder, &mut Visibility),
        (Without<VguiTextCaret>, Without<VguiTextSelectionHighlight>),
    >,
) {
    for (tb, mut vis) in &mut tab_bottom_q {
        let active = match tb.group {
            TabGroup::Options => model.options_tab.to_index() == tb.index,
            TabGroup::CreateGame => model.create_game_tab == tb.index,
            TabGroup::ServerBrowser => model.browser_tab.to_index() == tb.index,
        };
        let next = if active {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        if *vis != next {
            *vis = next;
        }
    }
    if let Some(open_key) = model.open_combo {
        let items = combo_items_for(open_key, &model);
        let needs_scroll = items.len() > MAX_COMBO_VISIBLE_ROWS;
        for mut sb_node in &mut sb_q {
            sb_node.display = if needs_scroll {
                Display::Flex
            } else {
                Display::None
            };
        }
        if needs_scroll {
            let total = items.len().max(1) as f32;
            let vis_f = MAX_COMBO_VISIBLE_ROWS as f32;
            let thumb_pct = ((vis_f / total) * 100.0).clamp(15.0, 100.0);
            let max_scroll = items.len().saturating_sub(MAX_COMBO_VISIBLE_ROWS);
            let scroll_frac = if max_scroll == 0 {
                0.0
            } else {
                (model.combo_scroll as f32 / max_scroll as f32).clamp(0.0, 1.0)
            };
            for mut thumb_node in &mut thumb_q {
                thumb_node.height = Val::Percent(thumb_pct);
                thumb_node.top = Val::Percent(scroll_frac * (100.0 - thumb_pct));
            }
        }
    }

    let now = time.elapsed_secs_f64();
    let caret_blink_on =
        (now - model.last_text_edit_time) < 0.5 || ((now * 2.0) as u64).is_multiple_of(2);

    for (caret, mut node, mut vis) in &mut caret_q {
        let active = dialogs.any_open() && model.focused_text_field == Some(caret.0);
        if active && caret_blink_on {
            let len = text_field_str(&model, caret.0).map_or(0, |s| s.chars().count());
            let pos = model.text_cursor_pos.min(len);
            node.left = Val::Px(TEXT_ENTRY_PAD_X + pos as f32 * TEXT_ENTRY_CHAR_W);
            *vis = Visibility::Inherited;
        } else if *vis != Visibility::Hidden {
            *vis = Visibility::Hidden;
        }
    }

    for (sel, mut node, mut vis) in &mut sel_q {
        let active = dialogs.any_open() && model.focused_text_field == Some(sel.0);
        if active
            && let Some(anchor) = model.text_selection_anchor
            && anchor != model.text_cursor_pos
        {
            let len = text_field_str(&model, sel.0).map_or(0, |s| s.chars().count());
            let lo = anchor.min(model.text_cursor_pos).min(len);
            let hi = anchor.max(model.text_cursor_pos).min(len);
            node.left = Val::Px(TEXT_ENTRY_PAD_X + lo as f32 * TEXT_ENTRY_CHAR_W);
            node.width = Val::Px(((hi - lo) as f32 * TEXT_ENTRY_CHAR_W).max(0.0));
            *vis = Visibility::Inherited;
        } else if *vis != Visibility::Hidden {
            *vis = Visibility::Hidden;
        }
    }
}

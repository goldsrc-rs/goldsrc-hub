//! Reusable VGUI2 TrackerScheme-styled widgets for CS 1.6 dialogs.

use bevy::prelude::*;
use bevy::ui::FocusPolicy;

use super::DialogButtonAction;
use crate::scheme::VguiSchemes;
use crate::{VguiDownIconSlot, VguiUpIconSlot, spawn_vgui_bevel_borders};

#[derive(Debug, Clone, Copy)]
pub(crate) struct TrackerColors {
    pub win_bg: Color,
    pub ctrl_bg: Color,
    pub armed_bg: Color,
    pub list_bg: Color,
    pub select_bg: Color,
    pub bright: Color,
    pub dark: Color,
    pub text: Color,
    pub gold: Color,
}

impl TrackerColors {
    pub(crate) fn from_schemes(schemes: &VguiSchemes) -> Self {
        let t = &schemes.tracker;
        Self {
            win_bg: t.color("WindowBgColor", Color::srgba_u8(62, 70, 55, 255)),
            ctrl_bg: t.color("ControlBG", Color::srgba_u8(76, 88, 68, 255)),
            armed_bg: t.color("ControlDarkBG", Color::srgba_u8(90, 106, 80, 255)),
            list_bg: Color::srgba_u8(46, 52, 40, 255),
            select_bg: Color::srgba_u8(149, 136, 49, 255),
            bright: t.color("BorderBright", Color::srgba_u8(136, 145, 128, 255)),
            dark: t.color("BorderDark", Color::srgba_u8(40, 46, 34, 255)),
            text: t.color("LabelTextColor", Color::srgba_u8(216, 222, 211, 255)),
            gold: Color::srgba_u8(192, 186, 80, 255),
        }
    }
}

#[derive(Component, Debug, Clone)]
pub struct VguiTabButton {
    pub group: TabGroup,
    pub index: usize,
    pub was_pressed: bool,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiTabLabel {
    pub group: TabGroup,
    pub index: usize,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiTabBottomBorder {
    pub group: TabGroup,
    pub index: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabGroup {
    Options,
    CreateGame,
    ServerBrowser,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiTabPane {
    pub group: TabGroup,
    pub index: usize,
}

#[derive(Component, Debug, Clone)]
pub struct VguiCheckBox {
    pub action: DialogButtonAction,
    pub was_pressed: bool,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStateKey {
    RawInput,
    MouseFilter,
    Fullscreen,
    RightHand,
    CrosshairTranslucent,
    VoiceEnable,
    CreateEnableBots,
    CreateSvLan,
    BotFlag(u8),
    ServerFilterNonEmpty,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiCheckMark(pub CheckStateKey);

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiCheckLabel(pub CheckStateKey);

#[derive(Component, Debug, Clone)]
pub struct VguiRadioButton {
    pub action: DialogButtonAction,
    pub difficulty_idx: usize,
    pub was_pressed: bool,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiRadioDot(pub usize);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextFieldKey {
    OptionsPlayerName,
    CreateBotCount,
    CreateHostname,
    CreateMaxPlayers,
    CreatePassword,
    ComboMapName,
    ComboResolution,
    ComboCrosshairSize,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiTextEntry {
    pub key: TextFieldKey,
    pub editable: bool,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiTextEntryLabel(pub TextFieldKey);

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiTextCaret(pub TextFieldKey);

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiTextSelectionHighlight(pub TextFieldKey);

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiComboScrollBar;

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiComboScrollUp {
    pub was_pressed: bool,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiComboScrollDown {
    pub was_pressed: bool,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiComboScrollTrack;

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiComboScrollThumb;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SliderKey {
    Sensitivity,
    Volume,
    MusicVolume,
    Gamma,
    VoiceReceive,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiSliderTrack {
    pub key: SliderKey,
    pub min: f32,
    pub max: f32,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiSliderThumb(pub SliderKey);

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiSliderReadout(pub SliderKey);

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiSelectableRow {
    pub kind: SelectableRowKind,
    pub index: usize,
}

/// Tags a ComboBox button node so the shared floating dropdown popup can anchor to it.
#[derive(Component, Debug, Clone, Copy)]
pub struct VguiComboBoxAnchor(pub TextFieldKey);

/// Root marker for the floating ComboBox dropdown popup overlay.
#[derive(Component, Debug, Clone, Copy)]
pub struct VguiComboDropdownOverlay;

/// Pre-allocated clickable row inside [`VguiComboDropdownOverlay`].
#[derive(Component, Debug, Clone)]
pub struct VguiComboDropdownItem {
    pub row_idx: usize,
    pub was_pressed: bool,
}

/// Label text inside a [`VguiComboDropdownItem`].
#[derive(Component, Debug, Clone, Copy)]
pub struct VguiComboDropdownItemLabel(pub usize);

pub const MAX_COMBO_VISIBLE_ROWS: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectableRowKind {
    KeyBind,
    Server,
    Player,
}

pub(super) fn spawn_tab_strip(
    parent: &mut ChildBuilder,
    c: &TrackerColors,
    font: &Handle<Font>,
    group: TabGroup,
    labels: &[&str],
) {
    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::FlexEnd,
                column_gap: Val::Px(1.0),
                margin: UiRect::bottom(Val::Px(-1.0)),
                ..default()
            },
            ZIndex(4),
        ))
        .with_children(|row| {
            for (idx, &label) in labels.iter().enumerate() {
                row.spawn((
                    VguiTabButton {
                        group,
                        index: idx,
                        was_pressed: false,
                    },
                    Button,
                    Node {
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                        margin: UiRect::top(Val::Px(2.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(c.ctrl_bg),
                ))
                .with_children(|tab| {
                    // Top, left, right bevels; bottom bright edge shown only on unselected tabs
                    tab.spawn((
                        BackgroundColor(c.bright),
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            right: Val::Px(0.0),
                            top: Val::Px(0.0),
                            height: Val::Px(1.0),
                            ..default()
                        },
                        FocusPolicy::Pass,
                    ));
                    tab.spawn((
                        VguiTabBottomBorder { group, index: idx },
                        BackgroundColor(c.bright),
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            right: Val::Px(0.0),
                            bottom: Val::Px(0.0),
                            height: Val::Px(1.0),
                            ..default()
                        },
                        FocusPolicy::Pass,
                    ));
                    tab.spawn((
                        BackgroundColor(c.bright),
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            top: Val::Px(0.0),
                            bottom: Val::Px(0.0),
                            width: Val::Px(1.0),
                            ..default()
                        },
                        FocusPolicy::Pass,
                    ));
                    tab.spawn((
                        BackgroundColor(c.dark),
                        Node {
                            position_type: PositionType::Absolute,
                            right: Val::Px(0.0),
                            top: Val::Px(0.0),
                            bottom: Val::Px(0.0),
                            width: Val::Px(1.0),
                            ..default()
                        },
                        FocusPolicy::Pass,
                    ));
                    tab.spawn((
                        VguiTabLabel { group, index: idx },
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
        });
}

pub(super) fn spawn_check_button(
    parent: &mut ChildBuilder,
    c: &TrackerColors,
    font: &Handle<Font>,
    label: &str,
    key: CheckStateKey,
    action: DialogButtonAction,
) {
    parent
        .spawn((
            VguiCheckBox {
                action,
                was_pressed: false,
            },
            Button,
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                padding: UiRect::vertical(Val::Px(2.0)),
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
            .with_children(|box_node| {
                spawn_vgui_bevel_borders(box_node, c.dark, c.bright);
                box_node.spawn((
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

#[allow(dead_code)]
pub(super) fn spawn_radio_button(
    parent: &mut ChildBuilder,
    c: &TrackerColors,
    font: &Handle<Font>,
    label: &str,
    difficulty_idx: usize,
    action: DialogButtonAction,
) {
    parent
        .spawn((
            VguiRadioButton {
                action,
                difficulty_idx,
                was_pressed: false,
            },
            Button,
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                padding: UiRect::vertical(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|row| {
            row.spawn((
                Node {
                    width: Val::Px(13.0),
                    height: Val::Px(13.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(c.list_bg),
            ))
            .with_children(|box_node| {
                spawn_vgui_bevel_borders(box_node, c.dark, c.bright);
                box_node.spawn((
                    VguiRadioDot(difficulty_idx),
                    Node {
                        width: Val::Px(5.0),
                        height: Val::Px(5.0),
                        ..default()
                    },
                    BackgroundColor(c.gold),
                    Visibility::Hidden,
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

#[allow(dead_code)]
pub(super) fn spawn_text_entry_row(
    parent: &mut ChildBuilder,
    c: &TrackerColors,
    font: &Handle<Font>,
    label: &str,
    key: TextFieldKey,
    editable: bool,
    field_width: f32,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            width: Val::Percent(100.0),
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Text::new(label),
                TextFont {
                    font: font.clone(),
                    font_size: 12.0,
                    font_smoothing: bevy::text::FontSmoothing::AntiAliased,
                },
                TextColor(c.text),
            ));
            let mut entry_cmd = row.spawn((
                VguiTextEntry { key, editable },
                Button,
                Node {
                    width: Val::Px(field_width),
                    height: Val::Px(22.0),
                    padding: UiRect::horizontal(Val::Px(6.0)),
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(c.list_bg),
            ));
            if editable {
                entry_cmd.insert(crate::VguiTextCursorZone);
            }
            entry_cmd.with_children(|entry| {
                spawn_vgui_bevel_borders(entry, c.dark, c.bright);
                entry.spawn((
                    VguiTextSelectionHighlight(key),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(6.0),
                        top: Val::Px(3.0),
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
                        top: Val::Px(3.0),
                        width: Val::Px(1.0),
                        height: Val::Px(16.0),
                        ..default()
                    },
                    BackgroundColor(c.text),
                    ZIndex(2),
                    Visibility::Hidden,
                ));
            });
        });
}

#[allow(dead_code)]
pub(super) fn spawn_combo_box_row(
    parent: &mut ChildBuilder,
    c: &TrackerColors,
    font: &Handle<Font>,
    label: &str,
    key: TextFieldKey,
    action: DialogButtonAction,
    field_width: f32,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            width: Val::Percent(100.0),
            column_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Text::new(label),
                TextFont {
                    font: font.clone(),
                    font_size: 12.0,
                    font_smoothing: bevy::text::FontSmoothing::AntiAliased,
                },
                TextColor(c.text),
            ));
            row.spawn((
                super::VguiDialogButton {
                    action,
                    was_pressed: false,
                },
                Button,
                Node {
                    width: Val::Px(field_width),
                    height: Val::Px(22.0),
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
                        height: Val::Px(20.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|arrow| {
                        arrow.spawn((
                            Text::new("▼"),
                            TextFont {
                                font: font.clone(),
                                font_size: 9.0,
                                font_smoothing: bevy::text::FontSmoothing::AntiAliased,
                            },
                            TextColor(c.text),
                        ));
                    });
            });
        });
}

#[allow(clippy::too_many_arguments)]
#[allow(dead_code)]
pub(super) fn spawn_slider_row(
    parent: &mut ChildBuilder,
    c: &TrackerColors,
    font: &Handle<Font>,
    label: &str,
    key: SliderKey,
    min: f32,
    max: f32,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            width: Val::Percent(100.0),
            ..default()
        })
        .with_children(|col| {
            col.spawn(Node {
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                width: Val::Percent(100.0),
                ..default()
            })
            .with_children(|hdr| {
                hdr.spawn((
                    Text::new(label),
                    TextFont {
                        font: font.clone(),
                        font_size: 12.0,
                        font_smoothing: bevy::text::FontSmoothing::AntiAliased,
                    },
                    TextColor(c.text),
                ));
                hdr.spawn((
                    VguiSliderReadout(key),
                    Text::new(""),
                    TextFont {
                        font: font.clone(),
                        font_size: 12.0,
                        font_smoothing: bevy::text::FontSmoothing::AntiAliased,
                    },
                    TextColor(c.gold),
                ));
            });

            col.spawn((
                VguiSliderTrack { key, min, max },
                Button,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(18.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ))
            .with_children(|track| {
                // Dark recessed bar
                track
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(6.0),
                            ..default()
                        },
                        BackgroundColor(c.list_bg),
                        FocusPolicy::Pass,
                    ))
                    .with_children(|bar| {
                        spawn_vgui_bevel_borders(bar, c.dark, c.bright);
                    });

                // Draggable thumb
                track
                    .spawn((
                        VguiSliderThumb(key),
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(30.0),
                            width: Val::Px(10.0),
                            height: Val::Px(16.0),
                            ..default()
                        },
                        BackgroundColor(c.ctrl_bg),
                        FocusPolicy::Pass,
                    ))
                    .with_children(|thumb| {
                        spawn_vgui_bevel_borders(thumb, c.bright, c.dark);
                    });
            });
        });
}

pub(super) fn spawn_scrollbar_track(parent: &mut ChildBuilder, c: &TrackerColors) {
    parent
        .spawn((
            Node {
                width: Val::Px(16.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            BackgroundColor(c.win_bg),
        ))
        .with_children(|sb| {
            spawn_vgui_bevel_borders(sb, c.dark, c.bright);
            // Up button
            sb.spawn((
                Node {
                    width: Val::Px(16.0),
                    height: Val::Px(16.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(c.ctrl_bg),
            ))
            .with_children(|btn| {
                spawn_vgui_bevel_borders(btn, c.bright, c.dark);
                btn.spawn((
                    VguiUpIconSlot,
                    ImageNode::default(),
                    Node {
                        width: Val::Px(10.0),
                        height: Val::Px(10.0),
                        ..default()
                    },
                    Visibility::Hidden,
                ));
            });

            // Thumb
            sb.spawn((
                Node {
                    width: Val::Px(14.0),
                    height: Val::Px(36.0),
                    align_self: AlignSelf::Center,
                    ..default()
                },
                BackgroundColor(c.ctrl_bg),
            ))
            .with_children(|thumb| {
                spawn_vgui_bevel_borders(thumb, c.bright, c.dark);
            });

            // Down button
            sb.spawn((
                Node {
                    width: Val::Px(16.0),
                    height: Val::Px(16.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(c.ctrl_bg),
            ))
            .with_children(|btn| {
                spawn_vgui_bevel_borders(btn, c.bright, c.dark);
                btn.spawn((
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

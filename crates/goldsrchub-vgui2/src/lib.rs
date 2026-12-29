//! GoldSrcHub VGUI2 desktop windowing, console, dialogs, and GameMenu crate.
//!
//! Implements 1:1 `TrackerScheme.res`, `ClientScheme.res`, `.res` layouts,
//! floating draggable/resizable windows, CS 1.6 `GameMenu`, Scoreboard,
//! Team/Class/Buy menus, and GameUI dialogs (`Options`, `CreateMultiplayerGame`,
//! `ServerBrowser`, `PlayerList`).

#![allow(clippy::needless_pass_by_value)]
#![allow(clippy::type_complexity)]

pub mod contracts;
pub mod dialogs;
pub mod game_menu;
pub mod ingame_menus;
pub mod res_engine;
pub mod res_layout;
pub mod scheme;
pub mod scoreboard;
pub mod vdf;

use bevy::prelude::*;
use bevy::ui::FocusPolicy;
use bevy::window::PrimaryWindow;

pub use contracts::{
    BindChangeEvent, ClassSelectRequestEvent, ConnectionState, LiveCvarView, LoadMapRequestEvent,
    TeamSelectRequestEvent, UiDisconnectEvent, UiFocusState, VguiAudioEvent, VguiBuyActionEvent,
    VguiBuyCategory, VguiBuyMenuBridge, VguiConsoleBridge, VguiDialogState, VguiFontResources,
    VguiMatchViewModel, VguiPlayerInfo, VguiRoundResetEvent, VguiSearchPaths,
};
pub use game_menu::VguiGameMenuState;
pub use ingame_menus::{VguiInGameActiveButtons, VguiTeamClassState};
pub use scheme::VguiSchemes;
pub use vdf::VguiLocalization;

/// Tracks the monotonically increasing `GlobalZIndex` for click-to-front and newly shown windows.
#[derive(Resource, Debug, Clone)]
pub struct VguiWindowZOrder {
    pub next_z: i32,
    pub bring_to_front: Option<VguiWindowKind>,
}

impl Default for VguiWindowZOrder {
    fn default() -> Self {
        Self {
            next_z: 120,
            bring_to_front: None,
        }
    }
}

/// Cached UI TGA icons loaded from `platform/resource/` or `cstrike/resource/`,
/// with crisp 1:1 procedural pixel fallbacks when `.tga` assets are absent.
#[derive(Resource, Debug, Default, Clone)]
pub struct VguiIcons {
    pub steam_icon: Option<Handle<Image>>,
    pub close_icon: Option<Handle<Image>>,
    pub resizer_icon: Option<Handle<Image>>,
    pub up_icon: Option<Handle<Image>>,
    pub down_icon: Option<Handle<Image>>,
    pub check_icon: Option<Handle<Image>>,
}

/// Identifies a floating VGUI2 window for dragging, closing, and resizing.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum VguiWindowKind {
    Console,
    Options,
    CreateGame,
    ServerBrowser,
    PlayerList,
}

#[derive(Component, Debug, Default)]
pub struct VguiDraggableWindow {
    pub dragging: bool,
    pub drag_offset: Vec2,
    /// Bitmask of active resize edges: 1=left, 2=right, 4=top, 8=bottom.
    pub resize_edges: u8,
    pub resize_start_cursor: Vec2,
    pub resize_start_rect: Vec4, // (left, top, width, height)
    pub min_size: Vec2,
    pub resizable: bool,
    pub prev_visible: bool,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiTitleBar {
    pub window: Entity,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiResizeHandle {
    pub window: Entity,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct VguiCloseButton {
    pub window: Entity,
    pub kind: VguiWindowKind,
}

#[derive(Component)]
pub struct VguiConsoleSubmitButton;

#[derive(Component)]
pub struct VguiCloseIconSlot;

#[derive(Component)]
pub struct VguiSteamIconSlot;

#[derive(Component)]
pub struct VguiResizerIconSlot;

#[derive(Component)]
pub struct VguiUpIconSlot;

#[derive(Component)]
pub struct VguiDownIconSlot;

/// Marker for editable/selectable text regions where the OS cursor should become an I-beam.
#[derive(Component)]
pub struct VguiTextCursorZone;

/// Spawns 1px VGUI2 3D bevel borders (`RaisedBorder` / `InsetBorder`) inside a container.
pub fn spawn_vgui_bevel_borders(parent: &mut ChildBuilder, top_left: Color, bottom_right: Color) {
    // Top 1px edge
    parent.spawn((
        BackgroundColor(top_left),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            top: Val::Px(0.0),
            height: Val::Px(1.0),
            ..default()
        },
        FocusPolicy::Pass,
        ZIndex(2),
    ));
    // Left 1px edge
    parent.spawn((
        BackgroundColor(top_left),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            bottom: Val::Px(0.0),
            width: Val::Px(1.0),
            ..default()
        },
        FocusPolicy::Pass,
        ZIndex(2),
    ));
    // Right 1px edge
    parent.spawn((
        BackgroundColor(bottom_right),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(0.0),
            top: Val::Px(0.0),
            bottom: Val::Px(0.0),
            width: Val::Px(1.0),
            ..default()
        },
        FocusPolicy::Pass,
        ZIndex(2),
    ));
    // Bottom 1px edge
    parent.spawn((
        BackgroundColor(bottom_right),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            bottom: Val::Px(0.0),
            height: Val::Px(1.0),
            ..default()
        },
        FocusPolicy::Pass,
        ZIndex(2),
    ));
}

pub struct Vgui2Plugin;

impl Plugin for Vgui2Plugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ConnectionState>()
            .init_resource::<VguiSearchPaths>()
            .init_resource::<VguiFontResources>()
            .init_resource::<VguiConsoleBridge>()
            .init_resource::<VguiBuyMenuBridge>()
            .init_resource::<VguiMatchViewModel>()
            .init_resource::<LiveCvarView>()
            .init_resource::<VguiDialogState>()
            .init_resource::<UiFocusState>()
            .init_resource::<VguiSchemes>()
            .init_resource::<VguiLocalization>()
            .init_resource::<VguiIcons>()
            .init_resource::<VguiWindowZOrder>()
            .init_resource::<VguiGameMenuState>()
            .init_resource::<VguiTeamClassState>()
            .init_resource::<VguiInGameActiveButtons>()
            .init_resource::<scoreboard::ScoreBoardLayoutSpec>()
            .add_event::<LoadMapRequestEvent>()
            .add_event::<UiDisconnectEvent>()
            .add_event::<BindChangeEvent>()
            .add_event::<TeamSelectRequestEvent>()
            .add_event::<ClassSelectRequestEvent>()
            .add_event::<VguiRoundResetEvent>()
            .add_event::<VguiAudioEvent>()
            .add_event::<VguiBuyActionEvent>()
            .add_event::<bevy::input::mouse::MouseWheel>()
            .add_systems(
                Startup,
                (
                    load_vgui2_resources_system,
                    game_menu::spawn_game_menu_system,
                    scoreboard::spawn_scoreboard_system,
                    ingame_menus::spawn_ingame_menus_system,
                    dialogs::spawn_vgui_dialogs_system,
                )
                    .chain(),
            )
            .add_systems(
                PostStartup,
                (bind_vgui_tga_icons_system, sync_vgui_text_fonts_system),
            )
            .add_systems(
                Update,
                (
                    reload_vgui2_on_search_paths_system,
                    game_menu::sync_background_layout_system
                        .after(reload_vgui2_on_search_paths_system),
                    sync_vgui_text_fonts_system,
                    sync_vgui_loc_labels_system.after(reload_vgui2_on_search_paths_system),
                    bind_vgui_tga_icons_system,
                    game_menu::update_game_menu_system,
                    dialogs::update_vgui_dialogs_system,
                    dialogs::sync_vgui_dialog_widgets_system
                        .after(dialogs::update_vgui_dialogs_system),
                    dialogs::sync_vgui_combo_scroll_and_text_fx_system
                        .after(dialogs::sync_vgui_dialog_widgets_system),
                    ingame_menus::update_ingame_menus_system,
                    ingame_menus::update_ingame_info_panel_system
                        .after(ingame_menus::update_ingame_menus_system),
                    vgui_click_to_front_system.before(vgui_window_drag_and_resize_system),
                    vgui_window_drag_and_resize_system,
                    bring_newly_shown_windows_to_front_system
                        .after(dialogs::update_vgui_dialogs_system),
                    vgui_close_button_system,
                    vgui_console_submit_button_system,
                    sync_ui_focus_state_system
                        .after(game_menu::update_game_menu_system)
                        .after(dialogs::update_vgui_dialogs_system),
                    scoreboard::update_scoreboard_system.after(sync_ui_focus_state_system),
                ),
            );
    }
}

fn sync_ui_focus_state_system(
    console: Res<VguiConsoleBridge>,
    menu: Res<VguiGameMenuState>,
    team_class: Res<VguiTeamClassState>,
    buy_menu: Res<VguiBuyMenuBridge>,
    dialogs: Res<VguiDialogState>,
    mut focus: ResMut<UiFocusState>,
) {
    focus.console_open = console.open;
    focus.game_menu_open = menu.open;
    focus.team_class_open = *team_class != VguiTeamClassState::Closed;
    focus.buy_menu_open = buy_menu.is_open();
    focus.dialog_open = dialogs.any_open();
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn bind_vgui_tga_icons_system(
    icons: Res<VguiIcons>,
    mut steam_q: Query<
        (&mut ImageNode, &mut Visibility),
        (
            With<VguiSteamIconSlot>,
            Without<VguiCloseIconSlot>,
            Without<VguiResizerIconSlot>,
            Without<VguiUpIconSlot>,
            Without<VguiDownIconSlot>,
        ),
    >,
    mut close_q: Query<
        (&mut ImageNode, &mut Visibility),
        (
            With<VguiCloseIconSlot>,
            Without<VguiSteamIconSlot>,
            Without<VguiResizerIconSlot>,
            Without<VguiUpIconSlot>,
            Without<VguiDownIconSlot>,
        ),
    >,
    mut resizer_q: Query<
        (&mut ImageNode, &mut Visibility),
        (
            With<VguiResizerIconSlot>,
            Without<VguiSteamIconSlot>,
            Without<VguiCloseIconSlot>,
            Without<VguiUpIconSlot>,
            Without<VguiDownIconSlot>,
        ),
    >,
    mut up_q: Query<
        (&mut ImageNode, &mut Visibility),
        (
            With<VguiUpIconSlot>,
            Without<VguiSteamIconSlot>,
            Without<VguiCloseIconSlot>,
            Without<VguiResizerIconSlot>,
            Without<VguiDownIconSlot>,
        ),
    >,
    mut down_q: Query<
        (&mut ImageNode, &mut Visibility),
        (
            With<VguiDownIconSlot>,
            Without<VguiSteamIconSlot>,
            Without<VguiCloseIconSlot>,
            Without<VguiResizerIconSlot>,
            Without<VguiUpIconSlot>,
        ),
    >,
) {
    if let Some(ref handle) = icons.steam_icon {
        for (mut img, mut vis) in &mut steam_q {
            if img.image != *handle {
                img.image = handle.clone();
            }
            if *vis != Visibility::Inherited {
                *vis = Visibility::Inherited;
            }
        }
    }
    if let Some(ref handle) = icons.close_icon {
        for (mut img, mut vis) in &mut close_q {
            if img.image != *handle {
                img.image = handle.clone();
            }
            if *vis != Visibility::Inherited {
                *vis = Visibility::Inherited;
            }
        }
    }
    if let Some(ref handle) = icons.resizer_icon {
        for (mut img, mut vis) in &mut resizer_q {
            if img.image != *handle {
                img.image = handle.clone();
            }
            if *vis != Visibility::Inherited {
                *vis = Visibility::Inherited;
            }
        }
    }
    if let Some(ref handle) = icons.up_icon {
        for (mut img, mut vis) in &mut up_q {
            if img.image != *handle {
                img.image = handle.clone();
            }
            if *vis != Visibility::Inherited {
                *vis = Visibility::Inherited;
            }
        }
    }
    if let Some(ref handle) = icons.down_icon {
        for (mut img, mut vis) in &mut down_q {
            if img.image != *handle {
                img.image = handle.clone();
            }
            if *vis != Visibility::Inherited {
                *vis = Visibility::Inherited;
            }
        }
    }
}

fn sync_vgui_text_fonts_system(
    fonts: Res<VguiFontResources>,
    mut text_fonts: Query<&mut TextFont>,
) {
    if fonts.regular == Handle::default() {
        return;
    }
    for mut tf in &mut text_fonts {
        if tf.font == Handle::default() {
            tf.font = fonts.regular.clone();
        }
    }
}

fn reload_vgui2_on_search_paths_system(
    search_paths: Res<VguiSearchPaths>,
    mut images: ResMut<Assets<Image>>,
    mut schemes: ResMut<VguiSchemes>,
    mut loc: ResMut<VguiLocalization>,
    mut icons: ResMut<VguiIcons>,
) {
    if !search_paths.is_changed() || search_paths.0.is_empty() {
        return;
    }
    *schemes = VguiSchemes::load(&search_paths);
    *loc = VguiLocalization::load(&search_paths, "russian");
    *icons = load_or_fallback_vgui_icons(&search_paths, &mut images);
}

fn sync_vgui_loc_labels_system(
    loc: Res<VguiLocalization>,
    mut q: Query<(&game_menu::VguiLocKey, &mut Text)>,
) {
    if !loc.is_changed() {
        return;
    }
    for (key, mut txt) in &mut q {
        let resolved = loc.resolve(&key.0);
        if resolved != key.0 && **txt != resolved {
            (**txt) = resolved.to_string();
        }
    }
}

fn load_vgui2_resources_system(
    search_paths: Option<Res<VguiSearchPaths>>,
    mut images: ResMut<Assets<Image>>,
    mut schemes: ResMut<VguiSchemes>,
    mut loc: ResMut<VguiLocalization>,
    mut icons: ResMut<VguiIcons>,
) {
    let empty = VguiSearchPaths::default();
    let sp = search_paths.as_deref().unwrap_or(&empty);
    if !sp.0.is_empty() {
        *schemes = VguiSchemes::load(sp);
        *loc = VguiLocalization::load(sp, "russian");
    }
    *icons = load_or_fallback_vgui_icons(sp, &mut images);
}

fn load_or_fallback_vgui_icons(sp: &VguiSearchPaths, images: &mut Assets<Image>) -> VguiIcons {
    VguiIcons {
        steam_icon: vdf::load_vgui_tga("resource/icon_steam.tga", sp, images)
            .or_else(|| Some(images.add(make_procedural_steam_icon()))),
        close_icon: vdf::load_vgui_tga("resource/icon_close.tga", sp, images)
            .or_else(|| Some(images.add(make_procedural_close_icon()))),
        resizer_icon: vdf::load_vgui_tga("resource/icon_resizer.tga", sp, images)
            .or_else(|| Some(images.add(make_procedural_resizer_icon()))),
        up_icon: vdf::load_vgui_tga("resource/icon_up.tga", sp, images)
            .or_else(|| Some(images.add(make_procedural_arrow_icon(true)))),
        down_icon: vdf::load_vgui_tga("resource/icon_down.tga", sp, images)
            .or_else(|| Some(images.add(make_procedural_arrow_icon(false)))),
        check_icon: Some(images.add(make_procedural_check_icon())),
    }
}

fn make_rgba_icon_image(width: u32, height: u32, rgba: Vec<u8>) -> Image {
    use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
    use bevy::render::render_asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

    let mut img = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        address_mode_w: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Nearest,
        ..default()
    });
    img
}

fn set_px(buf: &mut [u8], w: usize, x: usize, y: usize, color: [u8; 4]) {
    if x < w && y * w + x < buf.len() / 4 {
        let idx = (y * w + x) * 4;
        buf[idx..idx + 4].copy_from_slice(&color);
    }
}

/// Generates a crisp 12x12 `X` close icon fallback.
#[must_use]
pub fn make_procedural_close_icon() -> Image {
    let w = 12usize;
    let mut buf = vec![0u8; w * w * 4];
    let fg = [216, 222, 211, 255];
    for i in 2..=9 {
        set_px(&mut buf, w, i, i, fg);
        set_px(&mut buf, w, i + 1, i, fg);
        set_px(&mut buf, w, w - 1 - i, i, fg);
        set_px(&mut buf, w, w - 2 - i, i, fg);
    }
    make_rgba_icon_image(12, 12, buf)
}

/// Generates a crisp 12x12 bottom-right resize grip icon fallback.
#[must_use]
pub fn make_procedural_resizer_icon() -> Image {
    let w = 12usize;
    let mut buf = vec![0u8; w * w * 4];
    let hi = [216, 222, 211, 255];
    let sh = [40, 46, 34, 255];
    for d in [3usize, 6, 9] {
        for k in 0..=d {
            let x = 11 - k;
            let y = 11 - (d - k);
            set_px(&mut buf, w, x, y, hi);
            if x > 0 {
                set_px(&mut buf, w, x - 1, y, sh);
            }
        }
    }
    make_rgba_icon_image(12, 12, buf)
}

/// Generates a crisp 12x12 up/down scrollbar arrow icon fallback.
#[must_use]
pub fn make_procedural_arrow_icon(up: bool) -> Image {
    let w = 12usize;
    let mut buf = vec![0u8; w * w * 4];
    let fg = [216, 222, 211, 255];
    for row in 0..4usize {
        let y = if up { 4 + row } else { 7 - row };
        for x in (5 - row)..=(6 + row) {
            set_px(&mut buf, w, x, y, fg);
        }
    }
    make_rgba_icon_image(12, 12, buf)
}

/// Generates a crisp 10x10 VGUI2 checkmark icon matching CS 1.6 CheckButton.
#[must_use]
pub fn make_procedural_check_icon() -> Image {
    let w = 10usize;
    let mut buf = vec![0u8; w * w * 4];
    let fg = [255, 255, 255, 255]; // Crisp white checkmark
    let pts = [
        (1, 5),
        (2, 6),
        (3, 7),
        (4, 6),
        (5, 5),
        (6, 4),
        (7, 3),
        (8, 2),
        (1, 6),
        (2, 7),
        (3, 8),
        (4, 7),
        (5, 6),
        (6, 5),
        (7, 4),
        (8, 3),
    ];
    for (x, y) in pts {
        set_px(&mut buf, w, x, y, fg);
    }
    make_rgba_icon_image(10, 10, buf)
}

/// Generates a crisp 16x16 VGUI2 titlebar emblem fallback.
#[must_use]
pub fn make_procedural_steam_icon() -> Image {
    let w = 16usize;
    let mut buf = vec![0u8; w * w * 4];
    let fg = [216, 222, 211, 255];
    for y in 3..=12 {
        for x in 3..=12 {
            if x == 3
                || x == 12
                || y == 3
                || y == 12
                || ((6..=9).contains(&x) && (6..=9).contains(&y))
            {
                set_px(&mut buf, w, x, y, fg);
            }
        }
    }
    make_rgba_icon_image(16, 16, buf)
}

/// Returns the entity of the topmost visible window whose `(left, top, width, height)`
/// rectangle contains `cursor`, breaking ties by highest `GlobalZIndex`.
pub fn find_topmost_window_at_cursor<'a>(
    cursor: Vec2,
    windows: impl Iterator<Item = (Entity, &'a Node, Visibility, i32)>,
) -> Option<Entity> {
    let mut best: Option<(Entity, i32)> = None;
    for (ent, node, vis, z) in windows {
        if vis == Visibility::Hidden {
            continue;
        }
        let (Val::Px(l), Val::Px(t), Val::Px(w), Val::Px(h)) =
            (node.left, node.top, node.width, node.height)
        else {
            continue;
        };
        if cursor.x >= l
            && cursor.x <= l + w
            && cursor.y >= t
            && cursor.y <= t + h
            && best.is_none_or(|(_, bz)| z >= bz)
        {
            best = Some((ent, z));
        }
    }
    best.map(|(e, _)| e)
}

fn bring_newly_shown_windows_to_front_system(
    mut z_order: ResMut<VguiWindowZOrder>,
    mut win_q: Query<(
        &Visibility,
        &mut VguiDraggableWindow,
        &mut GlobalZIndex,
        Option<&VguiWindowKind>,
    )>,
) {
    let requested = z_order.bring_to_front.take();
    for (vis, mut drag, mut gz, kind_opt) in &mut win_q {
        let is_visible = *vis != Visibility::Hidden;
        let explicitly_requested = requested.is_some() && requested == kind_opt.copied();
        if (is_visible && !drag.prev_visible) || explicitly_requested {
            z_order.next_z += 1;
            gz.0 = z_order.next_z;
        }
        drag.prev_visible = is_visible;
    }
}

fn vgui_click_to_front_system(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut z_order: ResMut<VguiWindowZOrder>,
    mut win_q: Query<(Entity, &Node, &Visibility, &mut GlobalZIndex), With<VguiDraggableWindow>>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let Ok(win) = windows.get_single() else {
        return;
    };
    let Some(cursor) = win.cursor_position() else {
        return;
    };
    if let Some(top_entity) =
        find_topmost_window_at_cursor(cursor, win_q.iter().map(|(e, n, v, gz)| (e, n, *v, gz.0)))
        && let Ok((_, _, _, mut gz)) = win_q.get_mut(top_entity)
    {
        z_order.next_z += 1;
        gz.0 = z_order.next_z;
    }
}

/// Magnetic VGUI2 window snapping distance in pixels (`CFrame::OnMove`).
pub const SNAP_DIST: f32 = 10.0;

/// Snaps a dragged window's `(left, top)` to monitor edges `(0, sw, 0, sh)` and
/// all other visible windows' `(left, right, top, bottom)` edges within `snap_dist`.
#[must_use]
pub fn snap_window_position(
    pos: Vec2,
    size: Vec2,
    screen: Vec2,
    others: &[(Vec2, Vec2)],
    snap_dist: f32,
) -> Vec2 {
    let mut x_targets = Vec::with_capacity(2 + others.len() * 2);
    x_targets.push(0.0);
    x_targets.push(screen.x);
    let mut y_targets = Vec::with_capacity(2 + others.len() * 2);
    y_targets.push(0.0);
    y_targets.push(screen.y);

    for &(op, os) in others {
        x_targets.push(op.x);
        x_targets.push(op.x + os.x);
        y_targets.push(op.y);
        y_targets.push(op.y + os.y);
    }

    let mut best_dx: Option<f32> = None;
    for tx in x_targets {
        for cand in [tx - pos.x, tx - (pos.x + size.x)] {
            if cand.abs() <= snap_dist && best_dx.is_none_or(|b| cand.abs() < b.abs()) {
                best_dx = Some(cand);
            }
        }
    }

    let mut best_dy: Option<f32> = None;
    for ty in y_targets {
        for cand in [ty - pos.y, ty - (pos.y + size.y)] {
            if cand.abs() <= snap_dist && best_dy.is_none_or(|b| cand.abs() < b.abs()) {
                best_dy = Some(cand);
            }
        }
    }

    let nx = pos.x + best_dx.unwrap_or(0.0);
    let ny = pos.y + best_dy.unwrap_or(0.0);
    Vec2::new(
        nx.clamp(0.0, (screen.x - 100.0).max(0.0)),
        ny.clamp(0.0, (screen.y - 40.0).max(0.0)),
    )
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn vgui_window_drag_and_resize_system(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<(Entity, &Window), With<PrimaryWindow>>,
    title_q: Query<(&Interaction, &VguiTitleBar)>,
    resize_q: Query<(&Interaction, &VguiResizeHandle)>,
    text_cursor_q: Query<&Interaction, With<VguiTextCursorZone>>,
    mut win_q: Query<(Entity, &mut Node, &mut VguiDraggableWindow, &Visibility)>,
) {
    const EDGE_GRIP: f32 = 6.0;
    let Ok((win_ent, win)) = windows.get_single() else {
        return;
    };
    let Some(cursor) = win.cursor_position() else {
        for (_, _, mut drag, _) in &mut win_q {
            drag.dragging = false;
            drag.resize_edges = 0;
        }
        return;
    };

    let mut hover_edges: u8 = 0;
    for (_, node, drag, vis) in &win_q {
        if *vis == Visibility::Hidden || !drag.resizable {
            continue;
        }
        if drag.resize_edges != 0 {
            hover_edges = drag.resize_edges;
            break;
        }
        let Val::Px(left) = node.left else { continue };
        let Val::Px(top) = node.top else { continue };
        let Val::Px(width) = node.width else {
            continue;
        };
        let Val::Px(height) = node.height else {
            continue;
        };
        let in_x = cursor.x >= left - EDGE_GRIP && cursor.x <= left + width + EDGE_GRIP;
        let in_y = cursor.y >= top - EDGE_GRIP && cursor.y <= top + height + EDGE_GRIP;
        if in_x && in_y {
            let mut edges = 0u8;
            if (cursor.x - left).abs() <= EDGE_GRIP {
                edges |= 1;
            } else if (cursor.x - (left + width)).abs() <= EDGE_GRIP {
                edges |= 2;
            }
            if (cursor.y - top).abs() <= EDGE_GRIP {
                edges |= 4;
            } else if (cursor.y - (top + height)).abs() <= EDGE_GRIP {
                edges |= 8;
            }
            if edges != 0 {
                hover_edges = edges;
                break;
            }
        }
    }

    let hovering_text = text_cursor_q
        .iter()
        .any(|i| matches!(i, Interaction::Hovered | Interaction::Pressed));

    let cursor_icon = match hover_edges {
        1 | 2 => bevy::window::SystemCursorIcon::EwResize,
        4 | 8 => bevy::window::SystemCursorIcon::NsResize,
        5 | 10 => bevy::window::SystemCursorIcon::NwseResize,
        6 | 9 => bevy::window::SystemCursorIcon::NeswResize,
        _ if hovering_text => bevy::window::SystemCursorIcon::Text,
        _ => bevy::window::SystemCursorIcon::Default,
    };
    commands
        .entity(win_ent)
        .insert(bevy::winit::cursor::CursorIcon::System(cursor_icon));

    if mouse.just_pressed(MouseButton::Left) {
        let mut started_resize = false;
        for (_, node, mut drag, vis) in &mut win_q {
            if *vis == Visibility::Hidden || !drag.resizable {
                continue;
            }
            let left = match node.left {
                Val::Px(v) => v,
                _ => 40.0,
            };
            let top = match node.top {
                Val::Px(v) => v,
                _ => 40.0,
            };
            let width = match node.width {
                Val::Px(v) => v,
                _ => 560.0,
            };
            let height = match node.height {
                Val::Px(v) => v,
                _ => 400.0,
            };
            let in_x = cursor.x >= left - EDGE_GRIP && cursor.x <= left + width + EDGE_GRIP;
            let in_y = cursor.y >= top - EDGE_GRIP && cursor.y <= top + height + EDGE_GRIP;
            if in_x && in_y {
                let mut edges = 0u8;
                if (cursor.x - left).abs() <= EDGE_GRIP {
                    edges |= 1;
                } else if (cursor.x - (left + width)).abs() <= EDGE_GRIP {
                    edges |= 2;
                }
                if (cursor.y - top).abs() <= EDGE_GRIP {
                    edges |= 4;
                } else if (cursor.y - (top + height)).abs() <= EDGE_GRIP {
                    edges |= 8;
                }
                if edges != 0 {
                    drag.resize_edges = edges;
                    drag.resize_start_cursor = cursor;
                    drag.resize_start_rect = Vec4::new(left, top, width, height);
                    started_resize = true;
                    break;
                }
            }
        }
        if !started_resize {
            for (interaction, handle) in &resize_q {
                if *interaction == Interaction::Pressed
                    && let Ok((_, node, mut drag, _)) = win_q.get_mut(handle.window)
                    && drag.resizable
                {
                    let left = match node.left {
                        Val::Px(v) => v,
                        _ => 40.0,
                    };
                    let top = match node.top {
                        Val::Px(v) => v,
                        _ => 40.0,
                    };
                    let width = match node.width {
                        Val::Px(v) => v,
                        _ => 560.0,
                    };
                    let height = match node.height {
                        Val::Px(v) => v,
                        _ => 400.0,
                    };
                    drag.resize_edges = 2 | 8; // bottom-right
                    drag.resize_start_cursor = cursor;
                    drag.resize_start_rect = Vec4::new(left, top, width, height);
                    started_resize = true;
                }
            }
        }
        if !started_resize {
            for (interaction, title) in &title_q {
                if *interaction == Interaction::Pressed
                    && let Ok((_, node, mut drag, _)) = win_q.get_mut(title.window)
                {
                    let left = match node.left {
                        Val::Px(v) => v,
                        _ => 40.0,
                    };
                    let top = match node.top {
                        Val::Px(v) => v,
                        _ => 40.0,
                    };
                    drag.dragging = true;
                    drag.drag_offset = cursor - Vec2::new(left, top);
                }
            }
        }
    }

    if !mouse.pressed(MouseButton::Left) {
        for (_, _, mut drag, _) in &mut win_q {
            drag.dragging = false;
            drag.resize_edges = 0;
        }
        return;
    }

    let visible_rects: Vec<(Entity, Vec2, Vec2)> = win_q
        .iter()
        .filter_map(|(ent, node, _, vis)| {
            if *vis == Visibility::Hidden {
                return None;
            }
            let (Val::Px(l), Val::Px(t), Val::Px(w), Val::Px(h)) =
                (node.left, node.top, node.width, node.height)
            else {
                return None;
            };
            Some((ent, Vec2::new(l, t), Vec2::new(w, h)))
        })
        .collect();

    let screen = Vec2::new(win.width(), win.height());
    for (ent, mut node, drag, _) in &mut win_q {
        if drag.dragging {
            let next = cursor - drag.drag_offset;
            let size = Vec2::new(
                match node.width {
                    Val::Px(v) => v,
                    _ => 400.0,
                },
                match node.height {
                    Val::Px(v) => v,
                    _ => 300.0,
                },
            );
            let others: Vec<(Vec2, Vec2)> = visible_rects
                .iter()
                .filter(|(e, _, _)| *e != ent)
                .map(|(_, p, s)| (*p, *s))
                .collect();
            let snapped = snap_window_position(next, size, screen, &others, SNAP_DIST);
            node.left = Val::Px(snapped.x);
            node.top = Val::Px(snapped.y);
        } else if drag.resize_edges != 0 && drag.resizable {
            let delta = cursor - drag.resize_start_cursor;
            let min_w = drag.min_size.x.max(200.0);
            let min_h = drag.min_size.y.max(140.0);
            let mut l = drag.resize_start_rect.x;
            let mut t = drag.resize_start_rect.y;
            let mut w = drag.resize_start_rect.z;
            let mut h = drag.resize_start_rect.w;

            if (drag.resize_edges & 2) != 0 {
                w = (w + delta.x).clamp(min_w, win.width() - l);
            }
            if (drag.resize_edges & 1) != 0 {
                let max_dx = w - min_w;
                let dx = delta.x.clamp(-l, max_dx);
                l += dx;
                w -= dx;
            }
            if (drag.resize_edges & 8) != 0 {
                h = (h + delta.y).clamp(min_h, win.height() - t);
            }
            if (drag.resize_edges & 4) != 0 {
                let max_dy = h - min_h;
                let dy = delta.y.clamp(-t, max_dy);
                t += dy;
                h -= dy;
            }
            node.left = Val::Px(l);
            node.top = Val::Px(t);
            node.width = Val::Px(w);
            node.height = Val::Px(h);
        }
    }
}

fn vgui_close_button_system(
    schemes: Res<VguiSchemes>,
    mut btn_q: Query<(&Interaction, &VguiCloseButton, &mut BackgroundColor), Changed<Interaction>>,
    mut console_opt: Option<ResMut<VguiConsoleBridge>>,
    mut dialogs_opt: Option<ResMut<VguiDialogState>>,
) {
    let tracker = &schemes.tracker;
    let normal = tracker.color("BgColor", Color::srgba_u8(76, 88, 68, 255));
    let dark = tracker.color("WindowBgColor", Color::srgba_u8(62, 70, 55, 255));
    let armed = tracker.color("ControlDarkBG", Color::srgba_u8(90, 106, 80, 255));

    for (interaction, close_btn, mut bg) in &mut btn_q {
        match interaction {
            Interaction::Pressed => {
                bg.0 = dark;
                match close_btn.kind {
                    VguiWindowKind::Console => {
                        if let Some(ref mut c) = console_opt {
                            c.open = false;
                            c.pending_close = true;
                        }
                    }
                    VguiWindowKind::Options => {
                        if let Some(ref mut d) = dialogs_opt {
                            d.options_open = false;
                        }
                    }
                    VguiWindowKind::CreateGame => {
                        if let Some(ref mut d) = dialogs_opt {
                            d.create_game_open = false;
                        }
                    }
                    VguiWindowKind::ServerBrowser => {
                        if let Some(ref mut d) = dialogs_opt {
                            d.server_browser_open = false;
                        }
                    }
                    VguiWindowKind::PlayerList => {
                        if let Some(ref mut d) = dialogs_opt {
                            d.player_list_open = false;
                        }
                    }
                }
            }
            Interaction::Hovered => bg.0 = armed,
            Interaction::None => bg.0 = normal,
        }
    }
}

fn vgui_console_submit_button_system(
    schemes: Res<VguiSchemes>,
    mut btn_q: Query<
        (&Interaction, &mut BackgroundColor),
        (With<VguiConsoleSubmitButton>, Changed<Interaction>),
    >,
    mut console_opt: Option<ResMut<VguiConsoleBridge>>,
) {
    let tracker = &schemes.tracker;
    let normal = tracker.color("BgColor", Color::srgba_u8(76, 88, 68, 255));
    let dark = tracker.color("WindowBgColor", Color::srgba_u8(62, 70, 55, 255));
    let armed = tracker.color("ControlDarkBG", Color::srgba_u8(90, 106, 80, 255));

    for (interaction, mut bg) in &mut btn_q {
        match interaction {
            Interaction::Pressed => {
                bg.0 = dark;
                if let Some(ref mut c) = console_opt {
                    c.submit_requested = true;
                }
            }
            Interaction::Hovered => bg.0 = armed,
            Interaction::None => bg.0 = normal,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vgui2_plugin_schedules_without_b0001_conflicts() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.init_resource::<ButtonInput<KeyCode>>();
        app.init_resource::<ButtonInput<MouseButton>>();
        app.init_resource::<Assets<Image>>();
        app.add_plugins(Vgui2Plugin);
        // Initializes every Startup/PostStartup/Update schedule and panics immediately on any B0001 query conflict
        app.update();
    }

    #[test]
    fn test_ui_focus_state_blocks_movement_vs_buy_menu() {
        let mut focus = UiFocusState::default();
        assert!(!focus.any_blocking_ui());
        assert!(!focus.blocks_movement());

        focus.buy_menu_open = true;
        assert!(focus.any_blocking_ui());
        assert!(!focus.blocks_movement(), "buy menu allows buy-while-moving");

        focus.buy_menu_open = false;
        focus.console_open = true;
        assert!(focus.any_blocking_ui());
        assert!(focus.blocks_movement());
    }

    #[test]
    fn test_window_snapping_to_screen_and_sibling_edges() {
        let screen = Vec2::new(1024.0, 768.0);
        let size = Vec2::new(400.0, 300.0);

        // Snap left & top to screen (0, 0) within 10px
        let snapped = snap_window_position(Vec2::new(7.0, 8.0), size, screen, &[], SNAP_DIST);
        assert_eq!(snapped, Vec2::new(0.0, 0.0));

        // Snap right & bottom to screen (1024, 768)
        let snapped_br =
            snap_window_position(Vec2::new(618.0, 462.0), size, screen, &[], SNAP_DIST);
        assert_eq!(snapped_br, Vec2::new(1024.0 - 400.0, 768.0 - 300.0));

        // Snap left edge to sibling's right edge (100 + 250 = 350) and top to sibling's top (120)
        let sibling = (Vec2::new(100.0, 120.0), Vec2::new(250.0, 200.0));
        let snapped_sib =
            snap_window_position(Vec2::new(356.0, 125.0), size, screen, &[sibling], SNAP_DIST);
        assert_eq!(snapped_sib, Vec2::new(350.0, 120.0));
    }

    #[test]
    fn test_options_and_create_game_are_non_resizable() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.init_resource::<ButtonInput<KeyCode>>();
        app.init_resource::<ButtonInput<MouseButton>>();
        app.init_resource::<Assets<Image>>();
        app.add_plugins(Vgui2Plugin);
        app.update();

        let mut q = app
            .world_mut()
            .query::<(&VguiWindowKind, &VguiDraggableWindow)>();
        let mut found_options = false;
        let mut found_create_game = false;
        let mut found_server_browser = false;
        for (kind, drag) in q.iter(app.world()) {
            match kind {
                VguiWindowKind::Options => {
                    found_options = true;
                    assert!(!drag.resizable, "Options dialog must not be resizable");
                }
                VguiWindowKind::CreateGame => {
                    found_create_game = true;
                    assert!(!drag.resizable, "CreateGame dialog must not be resizable");
                }
                VguiWindowKind::PlayerList => {
                    assert!(!drag.resizable, "PlayerList dialog must not be resizable");
                }
                VguiWindowKind::ServerBrowser => {
                    found_server_browser = true;
                    assert!(drag.resizable, "ServerBrowser dialog must be resizable");
                }
                VguiWindowKind::Console => {}
            }
        }
        assert!(found_options && found_create_game && found_server_browser);
    }

    #[test]
    fn test_scoreboard_blocked_when_game_menu_open() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.init_resource::<ButtonInput<KeyCode>>();
        app.init_resource::<ButtonInput<MouseButton>>();
        app.init_resource::<Assets<Image>>();
        app.add_plugins(Vgui2Plugin);

        *app.world_mut().resource_mut::<ConnectionState>() = ConnectionState::Connected;
        app.world_mut().resource_mut::<VguiGameMenuState>().open = true;
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Tab);
        app.update();

        let mut sb_q = app
            .world_mut()
            .query_filtered::<&Visibility, With<scoreboard::VguiScoreBoardRoot>>();
        for vis in sb_q.iter(app.world()) {
            assert_eq!(
                *vis,
                Visibility::Hidden,
                "Scoreboard must remain hidden while Esc GameMenu is open"
            );
        }
    }

    #[test]
    fn test_click_to_front_and_show_brings_window_to_top_z_order() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.init_resource::<ButtonInput<KeyCode>>();
        app.init_resource::<ButtonInput<MouseButton>>();
        app.init_resource::<Assets<Image>>();
        app.add_plugins(Vgui2Plugin);
        app.update();

        // Open Options and ServerBrowser; both transition Hidden -> Inherited and get Z > 120.
        {
            let mut d = app.world_mut().resource_mut::<VguiDialogState>();
            d.options_open = true;
        }
        app.update();

        let z_after_options = {
            let mut q = app.world_mut().query::<(&VguiWindowKind, &GlobalZIndex)>();
            q.iter(app.world())
                .find(|(k, _)| **k == VguiWindowKind::Options)
                .map(|(_, gz)| gz.0)
                .unwrap()
        };
        assert!(z_after_options > 120);

        // Now open CreateGame; it must receive a higher GlobalZIndex than Options.
        {
            let mut d = app.world_mut().resource_mut::<VguiDialogState>();
            d.create_game_open = true;
        }
        app.update();

        let z_create = {
            let mut q = app.world_mut().query::<(&VguiWindowKind, &GlobalZIndex)>();
            q.iter(app.world())
                .find(|(k, _)| **k == VguiWindowKind::CreateGame)
                .map(|(_, gz)| gz.0)
                .unwrap()
        };
        assert!(z_create > z_after_options);

        // Verify find_topmost_window_at_cursor picks the highest Z window when overlapping.
        let mut q = app
            .world_mut()
            .query::<(Entity, &Node, &Visibility, &GlobalZIndex)>();
        let top = find_topmost_window_at_cursor(
            Vec2::new(200.0, 150.0),
            q.iter(app.world()).map(|(e, n, v, gz)| (e, n, *v, gz.0)),
        );
        let create_ent = {
            let mut q2 = app.world_mut().query::<(Entity, &VguiWindowKind)>();
            q2.iter(app.world())
                .find(|(_, k)| **k == VguiWindowKind::CreateGame)
                .map(|(e, _)| e)
                .unwrap()
        };
        assert_eq!(top, Some(create_ent));
    }

    #[test]
    fn test_procedural_close_icon_fallback_populated_without_game_files() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.init_resource::<ButtonInput<KeyCode>>();
        app.init_resource::<ButtonInput<MouseButton>>();
        app.init_resource::<Assets<Image>>();
        app.add_plugins(Vgui2Plugin);
        app.update();

        let icons = app.world().resource::<VguiIcons>();
        assert!(
            icons.close_icon.is_some(),
            "close_icon must have procedural fallback"
        );
        assert!(
            icons.steam_icon.is_some(),
            "steam_icon must have procedural fallback"
        );
        assert!(
            icons.resizer_icon.is_some(),
            "resizer_icon must have procedural fallback"
        );
        assert!(
            icons.up_icon.is_some(),
            "up_icon must have procedural fallback"
        );
        assert!(
            icons.down_icon.is_some(),
            "down_icon must have procedural fallback"
        );
        assert!(
            icons.check_icon.is_some(),
            "check_icon must have procedural fallback"
        );

        let images = app.world().resource::<Assets<Image>>();
        let close_img = images.get(icons.close_icon.as_ref().unwrap()).unwrap();
        assert_eq!(close_img.width(), 12);
        assert_eq!(close_img.height(), 12);
    }

    #[test]
    fn test_background_layout_reactive_reload_on_search_paths_change() {
        let tmp = std::env::temp_dir().join("goldsrchub_vgui2_bg_test");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("resource/background")).unwrap();

        // Write minimal valid 2x2 uncompressed 32-bit TGA tile
        let mut tga = vec![0u8; 18 + 2 * 2 * 4];
        tga[2] = 2; // uncompressed true-color
        tga[12] = 2; // width = 2
        tga[14] = 2; // height = 2
        tga[16] = 32; // bpp = 32
        std::fs::write(tmp.join("resource/background/800_1_a_loading.tga"), &tga).unwrap();
        std::fs::write(
            tmp.join("resource/BackgroundLayout.txt"),
            "resolution 800 600\nresource/background/800_1_a_loading.tga scaled 0 0\n",
        )
        .unwrap();

        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.init_resource::<ButtonInput<KeyCode>>();
        app.init_resource::<ButtonInput<MouseButton>>();
        app.init_resource::<Assets<Image>>();
        app.add_plugins(Vgui2Plugin);
        app.update();

        // Initially no tiles spawned
        let count_before = app
            .world_mut()
            .query::<&game_menu::VguiBackgroundTile>()
            .iter(app.world())
            .count();
        assert_eq!(count_before, 0);

        // Populate VguiSearchPaths -> reactive sync_background_layout_system spawns tile
        app.world_mut()
            .resource_mut::<VguiSearchPaths>()
            .0
            .push(tmp.clone());
        app.update();

        let count_after = app
            .world_mut()
            .query::<&game_menu::VguiBackgroundTile>()
            .iter(app.world())
            .count();
        assert_eq!(count_after, 1);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_esc_menu_auto_closes_on_connect_transition() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.init_resource::<ButtonInput<KeyCode>>();
        app.init_resource::<ButtonInput<MouseButton>>();
        app.init_resource::<Assets<Image>>();
        app.add_plugins(Vgui2Plugin);

        *app.world_mut().resource_mut::<ConnectionState>() = ConnectionState::Disconnected;
        app.world_mut().resource_mut::<VguiGameMenuState>().open = true;
        app.world_mut()
            .resource_mut::<VguiDialogState>()
            .create_game_open = true;
        app.update();

        assert!(app.world().resource::<VguiGameMenuState>().open);
        assert!(app.world().resource::<VguiDialogState>().any_open());

        // Transition Disconnected -> Connected: Esc menu and dialogs must auto-close
        *app.world_mut().resource_mut::<ConnectionState>() = ConnectionState::Connected;
        app.update();

        assert!(
            !app.world().resource::<VguiGameMenuState>().open,
            "Esc menu must auto-close when transitioning to Connected"
        );
        assert!(
            !app.world().resource::<VguiDialogState>().any_open(),
            "All dialogs must close when transitioning to Connected"
        );
    }

    #[test]
    fn test_combo_dropdown_selects_arbitrary_item() {
        let mut model = dialogs::VguiDialogsModel {
            available_maps: vec![
                "de_dust2".to_string(),
                "de_inferno".to_string(),
                "de_nuke".to_string(),
                "de_train".to_string(),
                "de_aztec".to_string(),
            ],
            selected_map_idx: 0,
            open_combo: Some(dialogs::widgets::TextFieldKey::ComboMapName),
            ..Default::default()
        };

        let mut cvars = LiveCvarView::default();
        dialogs::apply_combo_selection(
            dialogs::widgets::TextFieldKey::ComboMapName,
            3,
            &mut model,
            &mut cvars,
        );
        assert_eq!(model.selected_map_idx, 3);
    }

    #[test]
    fn test_bring_to_front_raises_already_open_window() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.init_resource::<ButtonInput<KeyCode>>();
        app.init_resource::<ButtonInput<MouseButton>>();
        app.init_resource::<Assets<Image>>();
        app.add_plugins(Vgui2Plugin);
        app.update();

        // Open Options first, then CreateGame on top of it
        app.world_mut()
            .resource_mut::<VguiDialogState>()
            .options_open = true;
        app.update();
        app.world_mut()
            .resource_mut::<VguiDialogState>()
            .create_game_open = true;
        app.update();

        // Now request bringing already-open Options back to front (simulating clicking GameMenu -> Options)
        app.world_mut()
            .resource_mut::<VguiWindowZOrder>()
            .bring_to_front = Some(VguiWindowKind::Options);
        app.update();

        let mut q = app.world_mut().query::<(&VguiWindowKind, &GlobalZIndex)>();
        let z_options = q
            .iter(app.world())
            .find(|(k, _)| **k == VguiWindowKind::Options)
            .map(|(_, gz)| gz.0)
            .unwrap();
        let z_create = q
            .iter(app.world())
            .find(|(k, _)| **k == VguiWindowKind::CreateGame)
            .map(|(_, gz)| gz.0)
            .unwrap();
        assert!(
            z_options > z_create,
            "Clicking menu button for already-open Options must raise it above CreateGame"
        );
    }
}

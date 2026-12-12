//! Full Valve KeyValues (VDF) tree parser for `.res` layouts, `.txt` localization, and `Scheme` files.
//!
//! Preserves exact sibling order and duplicate keys (`MenuItem`, `"1"`, `"Label4"`),
//! handles UTF-8 BOM, UTF-16LE BOM (`platform/resource/*.res`), quoted/unquoted tokens, and `//` comments.

use std::collections::HashMap;
use std::path::Path;

use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use goldsrc_formats::codecs::legacy::decode_tga;

use crate::contracts::VguiSearchPaths;

/// A single node in a parsed VDF / KeyValues tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VdfNode {
    pub key: String,
    pub value: VdfValue,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VdfValue {
    String(String),
    Block(Vec<VdfNode>),
}

impl VdfNode {
    #[must_use]
    pub fn as_block(&self) -> Option<&[Self]> {
        match &self.value {
            VdfValue::Block(children) => Some(children),
            VdfValue::String(_) => None,
        }
    }

    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        match &self.value {
            VdfValue::String(s) => Some(s.as_str()),
            VdfValue::Block(_) => None,
        }
    }

    /// Finds the first direct child matching `key` (case-insensitive), matching Valve `KeyValues::FindKey`.
    #[must_use]
    pub fn find(&self, key: &str) -> Option<&Self> {
        self.as_block()?
            .iter()
            .find(|n| n.key.eq_ignore_ascii_case(key))
    }

    #[must_use]
    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.find(key).and_then(Self::as_str)
    }

    #[must_use]
    pub fn get_last_str(&self, key: &str) -> Option<&str> {
        self.as_block()?
            .iter()
            .rfind(|n| n.key.eq_ignore_ascii_case(key))
            .and_then(Self::as_str)
    }

    #[must_use]
    pub fn get_i32(&self, key: &str) -> Option<i32> {
        self.get_str(key).and_then(|s| s.trim().parse::<i32>().ok())
    }

    #[must_use]
    pub fn get_bool(&self, key: &str) -> Option<bool> {
        self.get_str(key)
            .map(|s| s.trim() != "0" && !s.trim().is_empty())
    }
}

/// Decodes raw file bytes with UTF-8 BOM or UTF-16LE/BE BOM into a UTF-8 `String`.
#[must_use]
pub fn decode_vdf_bytes(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        let u16s: Vec<u16> = rest
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&u16s);
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        let u16s: Vec<u16> = rest
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&u16s);
    }
    let stripped = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    String::from_utf8_lossy(stripped).into_owned()
}

/// Maximum allowed `{ ... }` block nesting depth in VDF files to prevent stack overflow.
pub const MAX_VDF_DEPTH: usize = 64;

/// Errors returned when parsing a VDF / KeyValues document fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VdfParseError {
    /// Block nesting exceeded [`MAX_VDF_DEPTH`].
    MaxDepthExceeded { max_depth: usize },
}

impl std::fmt::Display for VdfParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MaxDepthExceeded { max_depth } => {
                write!(f, "VDF nesting depth exceeded maximum of {max_depth}")
            }
        }
    }
}

impl std::error::Error for VdfParseError {}

/// Parses a VDF / `.res` string into a list of top-level `VdfNode`s, returning an error
/// if block nesting exceeds [`MAX_VDF_DEPTH`].
pub fn try_parse_vdf(input: &str) -> Result<Vec<VdfNode>, VdfParseError> {
    let tokens = tokenize_vdf(input);
    let mut idx = 0;
    parse_block(&tokens, &mut idx, false, 0)
}

/// Parses a VDF / `.res` string into a list of top-level `VdfNode`s.
#[must_use]
pub fn parse_vdf(input: &str) -> Vec<VdfNode> {
    match try_parse_vdf(input) {
        Ok(nodes) => nodes,
        Err(err) => {
            tracing::warn!(%err, "Failed to parse VDF document");
            Vec::new()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    LBrace,
    RBrace,
    Atom(String),
}

fn tokenize_vdf(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        // `//` line comment
        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if ch == '{' {
            tokens.push(Token::LBrace);
            i += 1;
            continue;
        }
        if ch == '}' {
            tokens.push(Token::RBrace);
            i += 1;
            continue;
        }
        if ch == '"' {
            i += 1;
            let mut s = String::new();
            while i < chars.len() {
                let c = chars[i];
                if c == '"' {
                    i += 1;
                    break;
                }
                if c == '\\' && i + 1 < chars.len() {
                    let next = chars[i + 1];
                    match next {
                        'n' => {
                            s.push('\n');
                            i += 2;
                            continue;
                        }
                        't' => {
                            s.push('\t');
                            i += 2;
                            continue;
                        }
                        '\\' | '"' => {
                            s.push(next);
                            i += 2;
                            continue;
                        }
                        _ => {}
                    }
                }
                s.push(c);
                i += 1;
            }
            tokens.push(Token::Atom(s));
            continue;
        }
        // Unquoted token: stops at whitespace, `{`, `}`, `"`, or `//`
        let mut s = String::new();
        while i < chars.len() {
            let c = chars[i];
            if c.is_whitespace() || c == '{' || c == '}' || c == '"' {
                break;
            }
            if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
                break;
            }
            s.push(c);
            i += 1;
        }
        if !s.is_empty() {
            tokens.push(Token::Atom(s));
        }
    }

    tokens
}

fn parse_block(
    tokens: &[Token],
    idx: &mut usize,
    stop_at_rbrace: bool,
    depth: usize,
) -> Result<Vec<VdfNode>, VdfParseError> {
    if depth > MAX_VDF_DEPTH {
        return Err(VdfParseError::MaxDepthExceeded {
            max_depth: MAX_VDF_DEPTH,
        });
    }
    let mut nodes = Vec::new();
    while *idx < tokens.len() {
        match &tokens[*idx] {
            Token::RBrace => {
                if stop_at_rbrace {
                    *idx += 1;
                }
                break;
            }
            Token::LBrace => {
                // Unexpected leading brace; consume block cleanly
                *idx += 1;
                let _ = parse_block(tokens, idx, true, depth + 1)?;
            }
            Token::Atom(key) => {
                *idx += 1;
                if *idx >= tokens.len() {
                    break;
                }
                match &tokens[*idx] {
                    Token::LBrace => {
                        *idx += 1;
                        let children = parse_block(tokens, idx, true, depth + 1)?;
                        nodes.push(VdfNode {
                            key: key.clone(),
                            value: VdfValue::Block(children),
                        });
                    }
                    Token::Atom(val) => {
                        // Conditional tags like `[$WIN32]` after a value are skipped if present
                        *idx += 1;
                        if let Some(Token::Atom(maybe_cond)) = tokens.get(*idx)
                            && maybe_cond.starts_with('[')
                            && maybe_cond.ends_with(']')
                        {
                            *idx += 1;
                        }
                        nodes.push(VdfNode {
                            key: key.clone(),
                            value: VdfValue::String(val.clone()),
                        });
                    }
                    Token::RBrace => {
                        // Orphan key before closing brace
                        if stop_at_rbrace {
                            *idx += 1;
                        }
                        break;
                    }
                }
            }
        }
    }
    Ok(nodes)
}

/// Resolves a relative game resource path across `search_paths` and sibling `platform/` directory.
#[must_use]
pub fn resolve_vgui_file(
    rel_path: &str,
    search_paths: &VguiSearchPaths,
) -> Option<std::path::PathBuf> {
    let clean = rel_path.replace('\\', "/");
    for dir in &search_paths.0 {
        let direct = Path::new(dir).join(&clean);
        if direct.is_file() {
            return Some(direct);
        }
        if let Some(parent) = Path::new(dir).parent() {
            let plat = parent.join("platform").join(&clean);
            if plat.is_file() {
                return Some(plat);
            }
        }
    }
    None
}

/// Loads a `.tga` VGUI icon or background texture into Bevy `Assets<Image>`.
pub fn load_vgui_tga(
    rel_path: &str,
    search_paths: &VguiSearchPaths,
    images: &mut Assets<Image>,
) -> Option<Handle<Image>> {
    let with_ext = if rel_path.to_ascii_lowercase().ends_with(".tga") {
        rel_path.to_string()
    } else {
        format!("{rel_path}.tga")
    };
    let path = resolve_vgui_file(&with_ext, search_paths)?;
    let bytes = std::fs::read(path).ok()?;
    let tga = decode_tga(&bytes).ok()?;
    let mut img = Image::new(
        Extent3d {
            width: tga.width,
            height: tga.height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        tga.rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    let filter = if tga.width <= 32 && tga.height <= 32 {
        ImageFilterMode::Nearest
    } else {
        ImageFilterMode::Linear
    };
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        address_mode_w: ImageAddressMode::ClampToEdge,
        mag_filter: filter,
        min_filter: filter,
        ..default()
    });
    Some(images.add(img))
}

/// Unified VGUI2 localization dictionary (`gameui_*.txt` + `valve_*.txt` + `cstrike_*.txt`).
#[derive(Resource, Debug, Clone)]
pub struct VguiLocalization {
    tokens: HashMap<String, String>,
}

impl Default for VguiLocalization {
    fn default() -> Self {
        let mut loc = Self {
            tokens: HashMap::new(),
        };
        loc.insert_russian_fallbacks();
        loc
    }
}

impl VguiLocalization {
    fn insert_russian_fallbacks(&mut self) {
        const FALLBACKS: &[(&str, &str)] = &[
            ("gameui_gamemenu_resumegame", "Продолжить игру"),
            ("gameui_gamemenu_disconnect", "Отключиться"),
            ("gameui_gamemenu_playerlist", "Список игроков"),
            ("gameui_gamemenu_newgame", "Новая игра"),
            ("gameui_gamemenu_findservers", "Найти серверы"),
            ("gameui_gamemenu_options", "Настройки"),
            ("gameui_gamemenu_quit", "Выход"),
            ("gameui_gamemenu_servers", "Серверы"),
            ("gameui_console", "Консоль"),
            // Common Buttons
            ("gameui_ok", "OK"),
            ("gameui_cancel", "Отмена"),
            ("gameui_apply", "Применить"),
            ("gameui_close", "Закрыть"),
            // Options Dialog Tabs
            ("gameui_options", "Настройки"),
            ("gameui_multiplayer", "Мультиплеер"),
            ("gameui_keyboard", "Клавиатура"),
            ("gameui_mouse", "Мышь"),
            ("gameui_audio", "Звук"),
            ("gameui_video", "Видео"),
            ("gameui_voice", "Голос"),
            // Options Controls
            ("gameui_playername", "Имя игрока"),
            ("gameui_spraypaintimage", "Спрей"),
            ("gameui_crosshairappearance", "Вид прицела"),
            ("gameui_crosshaircolor", "Цвет"),
            ("gameui_crosshairsize", "Размер"),
            ("gameui_crosshairtranslucent", "Прозрачный"),
            ("gameui_usekey", "Использовать клавишу"),
            ("gameui_editkey", "Изменить клавишу"),
            ("gameui_clear", "Очистить"),
            ("gameui_usedefaults", "По умолчанию"),
            ("gameui_reversemouse", "Инверсия мыши"),
            ("gameui_mouselook", "Обзор мышью"),
            ("gameui_mousefilter", "Фильтрация мыши"),
            ("gameui_rawinput", "Прямой ввод"),
            ("gameui_mousesensitivity", "Чувствительность мыши"),
            ("gameui_soundeffectvolume", "Громкость эффектов"),
            ("gameui_mp3volume", "Громкость MP3"),
            ("gameui_soundhighquality", "Высокое качество звука"),
            ("gameui_renderer", "Рендерер"),
            ("gameui_resolution", "Разрешение"),
            ("gameui_displaymode", "Режим экрана"),
            ("gameui_windowed", "В окне"),
            ("gameui_brightness", "Яркость"),
            ("gameui_gamma", "Гамма"),
            ("gameui_enablevoice", "Включить голос в игре"),
            ("gameui_voicetransmitvolume", "Громкость передачи"),
            ("gameui_voicereceivevolume", "Громкость приема"),
            // CreateMultiplayerGameDialog
            ("gameui_createmultiplayergame", "Новая игра"),
            ("gameui_start", "Запуск"),
            ("cstrike_listen_mapname", "Карта"),
            ("cstrike_listen_mapfilter", "Фильтр карт"),
            ("cstrike_listen_maplocation", "Расположение"),
            ("cstrike_bot_includebots", "Включить ботов в эту игру"),
            ("cstrike_bot_numberofbots", "Число ботов"),
            ("cstrike_bot_difficulty", "Сложность"),
            ("cstrike_bot_difficulty0", "Легкая"),
            ("cstrike_bot_difficulty1", "Средняя"),
            ("cstrike_bot_difficulty2", "Тяжелая"),
            ("cstrike_bot_difficulty3", "Эксперт"),
            ("cstrike_bot_prefix", "Префикс"),
            ("cstrike_bot_jointeam", "Команда ботов"),
            ("cstrike_bot_chatter", "Радиообмен ботов"),
            ("cstrike_bot_joinafterplayer", "Боты заходят после игрока"),
            ("cstrike_bot_defer", "Боты уступают людям"),
            ("cstrike_bot_gorogue", "Боты действуют сами по себе"),
            ("cstrike_bot_usepistols", "Пистолеты"),
            ("cstrike_bot_useshotguns", "Дробовики"),
            ("cstrike_bot_usesub", "Пистолеты-пулеметы"),
            ("cstrike_bot_userifles", "Винтовки"),
            ("cstrike_bot_usemachineguns", "Пулеметы"),
            ("cstrike_bot_usesniper", "Снайперские винтовки"),
            ("cstrike_bot_usegrenades", "Гранаты"),
            ("cstrike_bot_useshield", "Щит"),
            ("gameui_servername", "Имя сервера"),
            ("gameui_maxplayers", "Макс. игроков"),
            ("gameui_serverpassword", "Пароль"),
            ("gameui_lan", "Локальная сеть"),
            // ServerBrowserDialog
            ("serverbrowser_servers", "Серверы"),
            ("serverbrowser_internet", "Интернет"),
            ("serverbrowser_favorites", "Избранное"),
            ("serverbrowser_history", "История"),
            ("serverbrowser_lan", "Локальная сеть"),
            ("serverbrowser_friends", "Друзья"),
            ("serverbrowser_connect", "Подкл."),
            ("serverbrowser_refreshall", "Обновить"),
            ("serverbrowser_refreshquick", "Быстрое обн."),
            ("serverbrowser_addserver", "Добавить сервер"),
            ("serverbrowser_addcurrentserver", "Добавить текущий"),
            ("serverbrowser_servername", "Сервер"),
            ("serverbrowser_game", "Игра"),
            ("serverbrowser_players", "Игроки"),
            ("serverbrowser_map", "Карта"),
            ("serverbrowser_ping", "Пинг"),
        ];
        for &(k, v) in FALLBACKS {
            self.tokens.insert(k.to_string(), v.to_string());
        }
    }

    #[must_use]
    pub fn load(search_paths: &VguiSearchPaths, lang: &str) -> Self {
        let mut loc = Self::default();
        let files = [
            format!("resource/gameui_{lang}.txt"),
            "resource/gameui_english.txt".to_string(),
            format!("resource/valve_{lang}.txt"),
            "resource/valve_english.txt".to_string(),
            format!("resource/cstrike_{lang}.txt"),
            "resource/cstrike_english.txt".to_string(),
            format!("resource/vgui_{lang}.txt"),
            "resource/vgui_english.txt".to_string(),
            format!("resource/serverbrowser_{lang}.txt"),
            "resource/serverbrowser_english.txt".to_string(),
            format!("servers/serverbrowser_{lang}.txt"),
            "servers/serverbrowser_english.txt".to_string(),
        ];
        // Load English defaults first, then overlay `lang` if different
        for rel in files.iter().rev() {
            if let Some(path) = resolve_vgui_file(rel, search_paths)
                && let Ok(bytes) = std::fs::read(path)
            {
                let text = decode_vdf_bytes(&bytes);
                loc.ingest_tokens_vdf(&text);
            }
        }
        loc
    }

    pub fn ingest_tokens_vdf(&mut self, text: &str) {
        let roots = parse_vdf(text);
        for root in roots {
            if let Some(tokens_node) = root.find("Tokens")
                && let Some(children) = tokens_node.as_block()
            {
                for child in children {
                    if let Some(val) = child.as_str() {
                        // Strip VGUI2 `&` hotkey mnemonic markers (`&1 Terrorists` -> `1 Terrorists`)
                        let cleaned = val.replace("&&", "\0").replace('&', "").replace('\0', "&");
                        self.tokens.insert(child.key.to_ascii_lowercase(), cleaned);
                    }
                }
            }
        }
    }

    /// Resolves `#TokenName` against loaded localization files, returning the original string if unmapped.
    #[must_use]
    pub fn resolve<'a>(&'a self, text: &'a str) -> &'a str {
        let Some(key) = text.strip_prefix('#') else {
            return text;
        };
        self.tokens
            .get(&key.to_ascii_lowercase())
            .map_or(text, String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vdf_preserves_duplicate_keys_and_order() {
        let vdf = r#"
        // comment
        "GameMenu"
        {
            "1" { "label" "Resume" "command" "ResumeGame" }
            "1" { "label" "DuplicateKey" "command" "Test" }
            Colors
            {
                BaseText "216 222 211 255"
            }
        }
        "#;
        let nodes = parse_vdf(vdf);
        assert_eq!(nodes.len(), 1);
        let menu = nodes[0].as_block().unwrap();
        assert_eq!(menu.len(), 3);
        assert_eq!(menu[0].key, "1");
        assert_eq!(menu[1].key, "1");
        assert_eq!(menu[1].get_str("label"), Some("DuplicateKey"));
        assert_eq!(
            nodes[0].find("Colors").unwrap().get_str("BaseText"),
            Some("216 222 211 255")
        );
    }

    #[test]
    fn test_decode_utf16le_bom() {
        let text = "\"Test\" \"OK\"";
        let mut bytes = vec![0xFF, 0xFE];
        for code in text.encode_utf16() {
            bytes.extend_from_slice(&code.to_le_bytes());
        }
        assert_eq!(decode_vdf_bytes(&bytes), text);
    }
}

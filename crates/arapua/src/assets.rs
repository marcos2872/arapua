//! Assets do app: os SVGs de ícone embutidos no binário.
//!
//! O GPUI rasteriza o SVG e **tinge com a cor de texto** do elemento, então todo ícone aqui é
//! desenhado em preto e ganha a cor no `ui::icon`.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

/// Fonte de assets do app.
#[derive(Debug, Default)]
pub struct Assets;

const MENU: &[u8] = include_bytes!("../assets/icons/menu.svg");
const MINIMIZE: &[u8] = include_bytes!("../assets/icons/minimize.svg");
const MAXIMIZE: &[u8] = include_bytes!("../assets/icons/maximize.svg");
const RESTORE: &[u8] = include_bytes!("../assets/icons/restore.svg");
const CLOSE: &[u8] = include_bytes!("../assets/icons/close.svg");
const BRANCH: &[u8] = include_bytes!("../assets/icons/branch.svg");
const WORKTREE: &[u8] = include_bytes!("../assets/icons/worktree.svg");
const PLUS: &[u8] = include_bytes!("../assets/icons/plus.svg");
const SPLIT_RIGHT: &[u8] = include_bytes!("../assets/icons/split-right.svg");
const SPLIT_DOWN: &[u8] = include_bytes!("../assets/icons/split-down.svg");
const PIN: &[u8] = include_bytes!("../assets/icons/pin.svg");
const ARCHIVE: &[u8] = include_bytes!("../assets/icons/archive.svg");
const TRASH: &[u8] = include_bytes!("../assets/icons/trash.svg");
const INFO: &[u8] = include_bytes!("../assets/icons/info.svg");
const COG: &[u8] = include_bytes!("../assets/icons/cog.svg");
const CHEVRON_LEFT: &[u8] = include_bytes!("../assets/icons/chevron-left.svg");
const EXTERNAL_LINK: &[u8] = include_bytes!("../assets/icons/external-link.svg");

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let bytes: &'static [u8] = match path {
            "icons/menu.svg" => MENU,
            "icons/minimize.svg" => MINIMIZE,
            "icons/maximize.svg" => MAXIMIZE,
            "icons/restore.svg" => RESTORE,
            "icons/close.svg" => CLOSE,
            "icons/branch.svg" => BRANCH,
            "icons/worktree.svg" => WORKTREE,
            "icons/plus.svg" => PLUS,
            "icons/split-right.svg" => SPLIT_RIGHT,
            "icons/split-down.svg" => SPLIT_DOWN,
            "icons/pin.svg" => PIN,
            "icons/archive.svg" => ARCHIVE,
            "icons/trash.svg" => TRASH,
            "icons/info.svg" => INFO,
            "icons/cog.svg" => COG,
            "icons/chevron-left.svg" => CHEVRON_LEFT,
            "icons/external-link.svg" => EXTERNAL_LINK,
            _ => return Ok(None),
        };

        Ok(Some(Cow::Borrowed(bytes)))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

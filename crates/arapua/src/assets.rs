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
const PLAY: &[u8] = include_bytes!("../assets/icons/play.svg");
const SPLIT_RIGHT: &[u8] = include_bytes!("../assets/icons/split-right.svg");
const SPLIT_DOWN: &[u8] = include_bytes!("../assets/icons/split-down.svg");
const PIN: &[u8] = include_bytes!("../assets/icons/pin.svg");
const ARCHIVE: &[u8] = include_bytes!("../assets/icons/archive.svg");
const TRASH: &[u8] = include_bytes!("../assets/icons/trash.svg");
const INFO: &[u8] = include_bytes!("../assets/icons/info.svg");
const COG: &[u8] = include_bytes!("../assets/icons/cog.svg");
const CHEVRON_LEFT: &[u8] = include_bytes!("../assets/icons/chevron-left.svg");
const CHEVRON_DOWN: &[u8] = include_bytes!("../assets/icons/chevron-down.svg");
const CHEVRON_RIGHT: &[u8] = include_bytes!("../assets/icons/chevron-right.svg");
const ELLIPSIS: &[u8] = include_bytes!("../assets/icons/ellipsis.svg");
const COPY: &[u8] = include_bytes!("../assets/icons/copy.svg");
const CLIPBOARD: &[u8] = include_bytes!("../assets/icons/clipboard.svg");
const EXTERNAL_LINK: &[u8] = include_bytes!("../assets/icons/external-link.svg");
const AGENT_CLAUDE: &[u8] = include_bytes!("../assets/icons/agent-claude.svg");
const AGENT_CODEX: &[u8] = include_bytes!("../assets/icons/agent-codex.svg");
const AGENT_OPENCODE: &[u8] = include_bytes!("../assets/icons/agent-opencode.svg");
const AGENT_PI: &[u8] = include_bytes!("../assets/icons/agent-pi.svg");
const GITHUB: &[u8] = include_bytes!("../assets/icons/github.svg");
const SPINNER: &[u8] = include_bytes!("../assets/icons/spinner.svg");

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
            "icons/play.svg" => PLAY,
            "icons/split-right.svg" => SPLIT_RIGHT,
            "icons/split-down.svg" => SPLIT_DOWN,
            "icons/pin.svg" => PIN,
            "icons/archive.svg" => ARCHIVE,
            "icons/trash.svg" => TRASH,
            "icons/info.svg" => INFO,
            "icons/cog.svg" => COG,
            "icons/chevron-left.svg" => CHEVRON_LEFT,
            "icons/chevron-down.svg" => CHEVRON_DOWN,
            "icons/chevron-right.svg" => CHEVRON_RIGHT,
            "icons/ellipsis.svg" => ELLIPSIS,
            "icons/copy.svg" => COPY,
            "icons/clipboard.svg" => CLIPBOARD,
            "icons/external-link.svg" => EXTERNAL_LINK,
            "icons/agent-claude.svg" => AGENT_CLAUDE,
            "icons/agent-codex.svg" => AGENT_CODEX,
            "icons/agent-opencode.svg" => AGENT_OPENCODE,
            "icons/agent-pi.svg" => AGENT_PI,
            "icons/github.svg" => GITHUB,
            "icons/spinner.svg" => SPINNER,
            _ => return Ok(None),
        };

        Ok(Some(Cow::Borrowed(bytes)))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

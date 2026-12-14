use std::path::PathBuf;

use git_forker::i18n::Language;
use git_forker::tr;
use serde::{Deserialize, Serialize};

/// 最近提交说明最多保留的条数。
const MAX_RECENT_MESSAGES: usize = 20;

/// 跨启动保留的界面状态。
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppState {
    pub repositories: Vec<PathBuf>,
    pub open_tabs: Vec<PathBuf>,
    pub active_tab: usize,
    pub recent_messages: Vec<String>,
    pub language: Language,
    pub appearance: Appearance,
    pub preferences: Preferences,
    /// 所有仓库共用的一套面板尺寸。拖动任一仓库的分割条都会改这一份。
    pub panes: PaneSizes,
}

/// 本地更改里文件的排列方式，对应 View as Tree / List / Combined List。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ChangesLayout {
    List,
    #[default]
    Tree,
    Combined,
}

/// 设置窗口里除语言和外观以外的选项。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    /// 启动时重新打开上次的仓库标签页。
    pub restore_tabs: bool,
    /// 窗口重新获得焦点时刷新当前仓库。
    pub refresh_on_focus: bool,
    /// git 可执行文件路径；为空时使用 PATH 里的 git。
    pub git_path: String,
    /// 新打开的仓库页默认使用的差异上下文行数。
    pub context_lines: u32,
    pub ignore_whitespace: bool,
    pub wrap_lines: bool,
    /// 按文件类型给差异里的代码上色。
    pub syntax_highlighting: bool,
    /// 「在终端中打开」使用的程序；为空时使用系统默认终端。
    pub terminal: String,
    /// 本地更改的文件排列方式。未保存过时使用树状。
    pub changes_layout: ChangesLayout,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            restore_tabs: true,
            refresh_on_focus: true,
            git_path: String::new(),
            context_lines: 3,
            ignore_whitespace: false,
            wrap_lines: false,
            syntax_highlighting: true,
            terminal: String::new(),
            changes_layout: ChangesLayout::Tree,
        }
    }
}

/// 用户拖过的面板尺寸，全局只有一份，不按仓库分开记。
/// 缺省值与界面里原来的默认宽度一致。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PaneSizes {
    /// 最左侧仓库列表。
    pub repositories: f32,
    /// 分支、提交等所在的侧栏。
    pub sidebar: f32,
    /// 本地更改里的文件列表。
    pub changes: f32,
    /// 文件树里的文件列表。
    pub tree: f32,
    /// 提交详情里的文件列表。
    pub commit_files: f32,
    /// 历史视图底部详情区的高度。没有拖过时按窗口高度的比例。
    pub details: Option<f32>,
    /// 未暂存区和已暂存区的高度比例。
    pub changes_split: f32,
}

impl Default for PaneSizes {
    fn default() -> Self {
        Self {
            repositories: 220.0,
            sidebar: 250.0,
            changes: 360.0,
            tree: 340.0,
            commit_files: 300.0,
            details: None,
            changes_split: 0.55,
        }
    }
}

impl PaneSizes {
    /// 丢掉非数字和过小的值，避免坏掉的配置把面板压没。
    pub fn restored(saved: f32, fallback: f32) -> f32 {
        if saved.is_finite() && saved >= 1.0 {
            saved
        } else {
            fallback
        }
    }

    pub fn details_height(&self, available: f32) -> f32 {
        match self.details {
            Some(height) if height.is_finite() && height >= 1.0 => height,
            _ => available * 0.48,
        }
    }

    pub fn changes_split(&self) -> f32 {
        if self.changes_split.is_finite() {
            self.changes_split.clamp(0.05, 0.95)
        } else {
            0.55
        }
    }
}

/// 把 `from` 移到删除它之前的下标 `insert_at`。`insert_at == len` 表示移到末尾。
/// 位置没有变化时返回 false。
pub fn move_index<T>(items: &mut Vec<T>, from: usize, insert_at: usize) -> bool {
    if from >= items.len() {
        return false;
    }
    let insert_at = insert_at.min(items.len());
    let dest = if insert_at > from {
        insert_at - 1
    } else {
        insert_at
    };
    if dest == from {
        return false;
    }
    let item = items.remove(from);
    items.insert(dest, item);
    true
}

/// 根据指针纵坐标，决定拖动行应插到完整列表的哪个下标（先删除被拖行）。
/// `rows` 是可见行的 `(完整列表下标, 顶边, 底边)`，按从上到下排列。
pub fn list_insert_at(rows: &[(usize, f32, f32)], pointer_y: f32) -> Option<usize> {
    if rows.is_empty() {
        return None;
    }
    for &(index, top, bottom) in rows {
        let mid = (top + bottom) * 0.5;
        if pointer_y < mid {
            return Some(index);
        }
    }
    rows.last().map(|(index, _, _)| index + 1)
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

impl AppState {
    fn file() -> Option<PathBuf> {
        Some(dirs::config_dir()?.join("git-forker").join("state.json"))
    }

    /// 改名之前的配置文件。新文件不存在时从这里读取一次。
    fn legacy_file() -> Option<PathBuf> {
        Some(dirs::config_dir()?.join("git-fork").join("state.json"))
    }

    pub fn load() -> Self {
        let bytes = Self::file()
            .and_then(|file| std::fs::read(file).ok())
            .or_else(|| Self::legacy_file().and_then(|file| std::fs::read(file).ok()));
        bytes
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        let file = Self::file().ok_or(tr!("找不到配置目录"))?;
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        let json = serde_json::to_vec_pretty(self).map_err(|err| err.to_string())?;
        let temp = file.with_extension("json.tmp");
        std::fs::write(&temp, json).map_err(|err| err.to_string())?;
        std::fs::rename(temp, file).map_err(|err| err.to_string())
    }

    pub fn remember_repository(&mut self, path: &PathBuf) {
        if !self.repositories.contains(path) {
            self.repositories.push(path.clone());
        }
    }

    /// 按拖放结果重排仓库。`insert_at` 是删除被拖行之前的目标下标。
    pub fn reorder_repository(&mut self, from: usize, insert_at: usize) -> bool {
        move_index(&mut self.repositories, from, insert_at)
    }

    pub fn remember_message(&mut self, message: &str) {
        let message = message.trim();
        if message.is_empty() {
            return;
        }
        self.recent_messages.retain(|existing| existing != message);
        self.recent_messages.insert(0, message.to_string());
        self.recent_messages.truncate(MAX_RECENT_MESSAGES);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_layout_defaults_to_tree_and_survives_restart() {
        assert_eq!(Preferences::default().changes_layout, ChangesLayout::Tree);

        let mut state = AppState::default();
        state.preferences.changes_layout = ChangesLayout::List;
        let restored: AppState =
            serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
        assert_eq!(restored.preferences.changes_layout, ChangesLayout::List);

        let legacy = r#"{"preferences":{"restore_tabs":true}}"#;
        let restored: AppState = serde_json::from_str(legacy).unwrap();
        assert_eq!(restored.preferences.changes_layout, ChangesLayout::Tree);
    }

    #[test]
    fn pane_sizes_survive_restart_and_old_files_keep_defaults() {
        let mut state = AppState::default();
        state.panes.repositories = 280.0;
        state.panes.sidebar = 310.0;
        state.panes.changes_split = 0.4;
        state.panes.details = Some(260.0);
        let restored: AppState =
            serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
        assert_eq!(restored.panes.repositories, 280.0);
        assert_eq!(restored.panes.sidebar, 310.0);
        assert_eq!(restored.panes.changes_split, 0.4);
        assert_eq!(restored.panes.details, Some(260.0));

        let legacy = r#"{"repositories":[]}"#;
        let restored: AppState = serde_json::from_str(legacy).unwrap();
        assert_eq!(restored.panes, PaneSizes::default());
    }

    #[test]
    fn repository_drag_reorders_visible_rows() {
        let mut items = vec!["a", "b", "c", "d", "e", "f"];
        let rows = [(0, 0.0, 10.0), (2, 10.0, 20.0), (5, 20.0, 30.0)];

        assert_eq!(list_insert_at(&rows, 4.0), Some(0));
        assert_eq!(list_insert_at(&rows, 16.0), Some(5));
        assert_eq!(list_insert_at(&rows, 40.0), Some(6));
        assert_eq!(list_insert_at(&[], 0.0), None);

        assert!(move_index(&mut items, 0, 5));
        assert_eq!(items, vec!["b", "c", "d", "e", "a", "f"]);

        assert!(move_index(&mut items, 5, 0));
        assert_eq!(items, vec!["f", "b", "c", "d", "e", "a"]);

        let before = items.clone();
        assert!(!move_index(&mut items, 2, 2));
        assert!(!move_index(&mut items, 2, 3));
        assert_eq!(items, before);
        assert!(!move_index(&mut items, 9, 0));

        let len = items.len();
        assert!(move_index(&mut items, 0, len));
        assert_eq!(items, vec!["b", "c", "d", "e", "a", "f"]);
    }
}

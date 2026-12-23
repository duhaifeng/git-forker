use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Theme, Visuals,
};

use super::icons::Icon;

/// 系统强调色（macOS 蓝）。
pub fn accent() -> Color32 {
    Color32::from_rgb(10, 132, 255)
}

pub fn accent_hovered() -> Color32 {
    Color32::from_rgb(48, 152, 255)
}

pub fn accent_pressed() -> Color32 {
    Color32::from_rgb(0, 112, 230)
}

/// 浅强调底色：暂存这类常用操作，以及打开的开关。
pub fn accent_tint(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(28, 62, 104)
    } else {
        Color32::from_rgb(221, 235, 255)
    }
}

/// 浅强调底色上的文字色。
pub fn accent_label(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(140, 196, 255)
    } else {
        Color32::from_rgb(0, 92, 204)
    }
}

/// 放弃、删除等破坏性操作的文字色。
pub fn danger_label(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(255, 130, 124)
    } else {
        Color32::from_rgb(200, 38, 38)
    }
}

/// 操作按钮描边：比面板分隔线和输入框边框更亮，让按钮从背景里分出来。
pub fn button_border(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(98, 98, 103)
    } else {
        Color32::from_rgb(180, 180, 186)
    }
}

/// 工具栏等窗口铬区底色。
pub fn chrome_fill(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(40, 40, 42)
    } else {
        Color32::from_rgb(236, 236, 238)
    }
}

/// 仓库管理器侧栏底色：与铬区同色温，略深一层。
pub fn manager_fill(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(32, 32, 34)
    } else {
        Color32::from_rgb(230, 230, 232)
    }
}

/// 工具栏按钮平时的底色。
pub fn toolbar_button_fill(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(54, 54, 57)
    } else {
        Color32::from_rgb(248, 248, 250)
    }
}

/// 工具栏图标按功能上色：同步是蓝色，贮藏是橙色，分支是绿色，命令面板是紫色。
/// 其余图标跟随文字颜色。
pub fn toolbar_icon(icon: Icon, dark: bool) -> Option<Color32> {
    let (on_dark, on_light) = match icon {
        Icon::Fetch | Icon::Pull | Icon::Push => ((92, 172, 255), (0, 104, 220)),
        Icon::Stash => ((247, 178, 78), (190, 112, 0)),
        Icon::Branch => ((98, 208, 138), (24, 134, 70)),
        Icon::QuickLaunch => ((190, 150, 255), (122, 70, 210)),
        _ => return None,
    };
    let (r, g, b) = if dark { on_dark } else { on_light };
    Some(Color32::from_rgb(r, g, b))
}

/// 列表行、侧栏行选中和悬停底色的圆角。
pub const ROW_RADIUS: f32 = 6.0;

/// 次要选中底色：当前仓库、侧栏里的引用等，只表示位置，不抢焦点。
pub fn neutral_selection(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(58, 58, 62)
    } else {
        Color32::from_rgb(212, 212, 217)
    }
}

/// 主要选中底色：当前视图、选中的文件和提交。
pub fn row_selection(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(38, 79, 140)
    } else {
        Color32::from_rgb(196, 218, 250)
    }
}

/// 提交历史选中行：与列表选中同一套语言。
pub fn history_selection(dark: bool) -> Color32 {
    row_selection(dark)
}

/// 工具栏中央状态框底色。
pub fn status_box_fill(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(52, 52, 54)
    } else {
        Color32::from_rgb(246, 246, 248)
    }
}

/// 自定义弹层（丢弃确认等）底色。
pub fn dialog_fill(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(44, 44, 46)
    } else {
        Color32::from_rgb(242, 242, 247)
    }
}

/// 次要按钮底色。
pub fn secondary_button_fill(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(72, 72, 74)
    } else {
        Color32::from_rgb(227, 227, 232)
    }
}

/// 次要说明文字色。
pub fn secondary_label(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(199, 199, 204)
    } else {
        Color32::from_rgb(110, 110, 115)
    }
}

fn panel_fill(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(30, 30, 32)
    } else {
        Color32::from_rgb(250, 250, 250)
    }
}

fn extreme_fill(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(22, 22, 24)
    } else {
        Color32::WHITE
    }
}

fn faint_fill(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(36, 36, 38)
    } else {
        Color32::from_rgb(244, 244, 246)
    }
}

fn window_fill(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(42, 42, 44)
    } else {
        Color32::from_rgb(246, 246, 248)
    }
}

fn text_color(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(230, 230, 232)
    } else {
        Color32::from_rgb(28, 28, 30)
    }
}

fn border_color(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(58, 58, 60)
    } else {
        Color32::from_rgb(200, 200, 204)
    }
}

pub fn apply(ctx: &egui::Context) {
    install_fonts(ctx);
    ctx.set_visuals_of(Theme::Dark, visuals(true));
    ctx.set_visuals_of(Theme::Light, visuals(false));
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(6.0, 4.0);
        style.spacing.button_padding = egui::vec2(8.0, 3.0);
        style.spacing.interact_size.y = 22.0;
        style.text_styles.insert(
            egui::TextStyle::Body,
            egui::FontId::new(13.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Button,
            egui::FontId::new(13.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Monospace,
            egui::FontId::new(12.5, FontFamily::Monospace),
        );
    });
}

fn visuals(dark: bool) -> Visuals {
    let mut visuals = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    visuals.panel_fill = panel_fill(dark);
    visuals.window_fill = window_fill(dark);
    visuals.extreme_bg_color = extreme_fill(dark);
    visuals.faint_bg_color = faint_fill(dark);
    visuals.override_text_color = Some(text_color(dark));
    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.menu_corner_radius = CornerRadius::same(7);
    let accent = accent();
    visuals.selection.bg_fill = row_selection(dark);
    visuals.selection.stroke = Stroke::new(1.0, if dark { Color32::WHITE } else { Color32::BLACK });
    visuals.hyperlink_color = accent;
    let border = border_color(dark);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, border);
    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = CornerRadius::same(6);
    }
    if dark {
        visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(66, 66, 69);
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(66, 66, 69);
        visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(80, 80, 84);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(80, 80, 84);
        visuals.widgets.active.weak_bg_fill = Color32::from_rgb(92, 92, 96);
    } else {
        visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(240, 240, 242);
        visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(222, 222, 224);
        visuals.widgets.active.weak_bg_fill = Color32::from_rgb(210, 210, 212);
    }
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, border);
    visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    visuals
}

/// 优先使用系统界面字体，找不到时保留 egui 自带字体；图标字体总是随程序内置。
fn install_fonts(ctx: &egui::Context) {
    let candidates: &[&str] = if cfg!(target_os = "macos") {
        &[
            "/System/Library/Fonts/SFNS.ttf",
            "/System/Library/Fonts/Helvetica.ttc",
        ]
    } else if cfg!(target_os = "windows") {
        &["C:\\Windows\\Fonts\\segoeui.ttf"]
    } else {
        &[
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ]
    };
    let cjk_candidates: &[&str] = if cfg!(target_os = "macos") {
        &[
            "/System/Library/Fonts/PingFang.ttc",
            "/System/Library/Fonts/STHeiti Light.ttc",
            "/System/Library/Fonts/Hiragino Sans GB.ttc",
        ]
    } else if cfg!(target_os = "windows") {
        &[
            "C:\\Windows\\Fonts\\msyh.ttc",
            "C:\\Windows\\Fonts\\simhei.ttf",
        ]
    } else {
        &[
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        ]
    };
    let mut fonts = FontDefinitions::default();
    if let Some(bytes) = candidates.iter().find_map(|path| std::fs::read(path).ok()) {
        fonts
            .font_data
            .insert("system-ui".into(), Arc::new(FontData::from_owned(bytes)));
        if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
            family.insert(0, "system-ui".into());
        }
    }
    if let Some(bytes) = cjk_candidates
        .iter()
        .find_map(|path| std::fs::read(path).ok())
    {
        fonts
            .font_data
            .insert("system-cjk".into(), Arc::new(FontData::from_owned(bytes)));
        if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
            // 放在系统 UI 字体之后：缺字时回退到中日韩字体。
            let insert_at = if family.first().is_some_and(|name| name == "system-ui") {
                1
            } else {
                0
            };
            family.insert(insert_at, "system-cjk".into());
        }
    }
    super::icons::install(&mut fonts);
    ctx.set_fonts(fonts);
}

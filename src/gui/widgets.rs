use chrono::{Local, TimeZone};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Stroke, Ui, Vec2, epaint,
};
use git_forker::tr;
use git_forker::{ChangeKind, EdgeKind, GraphRow, RefKind, RefLabel};

use super::icons::{self, Icon};
use super::theme;

/// 面板标题旁操作按钮的最小尺寸。
pub const ACTION_SIZE: Vec2 = Vec2::new(0.0, 22.0);

pub const ROW_HEIGHT: f32 = 24.0;
pub const LANE_WIDTH: f32 = 11.0;

const LANE_COLORS: [Color32; 8] = [
    Color32::from_rgb(0xf0, 0x8c, 0x2e),
    Color32::from_rgb(0x3a, 0x9b, 0xf0),
    Color32::from_rgb(0xb0, 0x6c, 0xe8),
    Color32::from_rgb(0x4c, 0xbf, 0x6e),
    Color32::from_rgb(0xe8, 0x56, 0x8a),
    Color32::from_rgb(0x2c, 0xc0, 0xc0),
    Color32::from_rgb(0xe0, 0xc0, 0x30),
    Color32::from_rgb(0xe0, 0x50, 0x48),
];

pub const ADDED_BG: Color32 = Color32::from_rgba_unmultiplied_const(60, 170, 90, 45);
pub const REMOVED_BG: Color32 = Color32::from_rgba_unmultiplied_const(220, 70, 80, 45);
pub const SELECTED_LINE_BG: Color32 = Color32::from_rgba_unmultiplied_const(70, 130, 240, 90);

pub fn lane_color(index: usize) -> Color32 {
    LANE_COLORS[index % LANE_COLORS.len()]
}

pub fn format_time(seconds: i64) -> String {
    Local
        .timestamp_opt(seconds, 0)
        .single()
        .map(|time| time.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_default()
}

/// 今天、昨天的提交只显示时刻，其余显示完整日期。
pub fn relative_time(seconds: i64) -> String {
    let Some(time) = Local.timestamp_opt(seconds, 0).single() else {
        return String::new();
    };
    let today = Local::now().date_naive();
    let date = time.date_naive();
    if date == today {
        time.format(tr!("今天 %H:%M")).to_string()
    } else if today.pred_opt() == Some(date) {
        time.format(tr!("昨天 %H:%M")).to_string()
    } else {
        time.format("%Y/%m/%d %H:%M").to_string()
    }
}

/// 按文字取一个固定的颜色，同一个人或仓库每次颜色都一样。
fn identity_color(key: &str) -> Color32 {
    const COLORS: [Color32; 8] = [
        Color32::from_rgb(0x5b, 0x8d, 0xd9),
        Color32::from_rgb(0xd9, 0x7b, 0x5b),
        Color32::from_rgb(0x6c, 0xb0, 0x6c),
        Color32::from_rgb(0xa8, 0x72, 0xd0),
        Color32::from_rgb(0xd0, 0x6c, 0x92),
        Color32::from_rgb(0x4f, 0xaa, 0xb0),
        Color32::from_rgb(0xc2, 0x9a, 0x3e),
        Color32::from_rgb(0x74, 0x7c, 0xd8),
    ];
    let hash = key.to_lowercase().bytes().fold(0u32, |hash, byte| {
        hash.wrapping_mul(43).wrapping_add(byte as u32)
    });
    // 取模只看低位，先混入高位，减少撞色。
    COLORS[((hash >> 16) ^ hash) as usize % COLORS.len()]
}

/// 仓库标识：圆角色块里画名称首字母，`joy-desk` 这样的名字取两个词的首字母。
pub fn paint_repository_tile(painter: &egui::Painter, rect: Rect, name: &str, exists: bool) {
    let fade = if exists { 1.0 } else { 0.4 };
    let fill = identity_color(name).gamma_multiply(fade);
    painter.rect_filled(rect, CornerRadius::same(7), fill);
    let initials: String = name
        .split(|c: char| !c.is_alphanumeric())
        .filter_map(|word| word.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect();
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        initials,
        FontId::proportional(12.5),
        Color32::WHITE.gamma_multiply(fade),
    );
}

/// 不联网的头像：按邮箱取色，画出姓名首字母。
pub fn paint_avatar(painter: &egui::Painter, center: Pos2, radius: f32, name: &str, email: &str) {
    let key = if email.is_empty() { name } else { email };
    painter.circle_filled(center, radius, identity_color(key));
    let initials: String = name
        .split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect();
    painter.text(
        center,
        Align2::CENTER_CENTER,
        if initials.is_empty() {
            "?".into()
        } else {
            initials
        },
        FontId::proportional(radius * 0.9),
        Color32::WHITE,
    );
}

/// 圆角分段控件，类似 macOS 的 NSSegmentedControl。
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) {
    let visuals = ui.visuals().clone();
    let font = FontId::proportional(12.5);
    let widths: Vec<f32> = options
        .iter()
        .map(|(_, text)| {
            ui.painter()
                .layout_no_wrap(text.to_string(), font.clone(), Color32::WHITE)
                .size()
                .x
                + 28.0
        })
        .collect();
    let total = widths.iter().sum::<f32>();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(total, 22.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(6), visuals.extreme_bg_color);
    painter.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0, visuals.widgets.noninteractive.bg_stroke.color),
        egui::StrokeKind::Inside,
    );
    let mut left = rect.left();
    for ((option, text), width) in options.iter().zip(widths) {
        let segment = Rect::from_min_size(Pos2::new(left, rect.top()), Vec2::new(width, 22.0));
        let response = ui.interact(segment, ui.scope_id().with(text), egui::Sense::click());
        let selected = *value == *option;
        if selected {
            ui.painter().rect_filled(
                segment.shrink(2.0),
                CornerRadius::same(5),
                visuals.widgets.active.weak_bg_fill,
            );
        }
        let color = if selected {
            visuals.strong_text_color()
        } else {
            visuals.text_color()
        };
        ui.painter().text(
            segment.center(),
            Align2::CENTER_CENTER,
            *text,
            font.clone(),
            color,
        );
        if response.clicked() {
            *value = *option;
        }
        left += width;
    }
}

/// 操作按钮的轻重层级。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ActionStyle {
    /// 实心强调色，一块区域里只用一个，例如提交。
    Primary,
    /// 浅强调色，常用的正向操作，例如暂存。
    Accent,
    Normal,
    /// 红色文字，放弃更改等不可恢复的操作。
    Danger,
}

/// 按层级着色的操作按钮。不可用时一律退回普通样式，避免看起来还能点。
pub fn action_button(
    ui: &mut Ui,
    enabled: bool,
    text: &str,
    style: ActionStyle,
    min_size: Vec2,
) -> egui::Response {
    let dark = ui.visuals().dark_mode;
    let style = if enabled { style } else { ActionStyle::Normal };
    let color = match style {
        ActionStyle::Primary => Color32::WHITE,
        ActionStyle::Accent => theme::accent_label(dark),
        ActionStyle::Normal => ui.visuals().text_color(),
        ActionStyle::Danger => theme::danger_label(dark),
    };
    // 直接改当前界面的样式再还原。包一层子界面的话，按钮在可换行的一行里就不会换行。
    let saved = ui.visuals().widgets.clone();
    {
        let widgets = &mut ui.visuals_mut().widgets;
        let border = Stroke::new(1.0, theme::button_border(dark));
        widgets.inactive.bg_stroke = border;
        widgets.hovered.bg_stroke = border;
        if style == ActionStyle::Primary {
            widgets.inactive.weak_bg_fill = theme::accent();
            widgets.hovered.weak_bg_fill = theme::accent_hovered();
            widgets.active.weak_bg_fill = theme::accent_pressed();
            widgets.inactive.bg_stroke = Stroke::NONE;
            widgets.hovered.bg_stroke = Stroke::NONE;
        } else if style == ActionStyle::Accent {
            let border = Stroke::new(1.0, theme::accent().gamma_multiply(0.7));
            widgets.inactive.weak_bg_fill = theme::accent_tint(dark);
            widgets.hovered.weak_bg_fill = theme::row_selection(dark);
            widgets.active.weak_bg_fill = theme::row_selection(dark);
            widgets.inactive.bg_stroke = border;
            widgets.hovered.bg_stroke = border;
        }
    }
    let button = egui::Button::new(egui::RichText::new(text).size(12.5).color(color));
    let response = ui.add_enabled(enabled, button.small().min_size(min_size));
    ui.visuals_mut().widgets = saved;
    response
}

pub fn change_color(kind: ChangeKind) -> Color32 {
    match kind {
        ChangeKind::Added | ChangeKind::Untracked => Color32::from_rgb(0x4c, 0xb7, 0x82),
        ChangeKind::Deleted => Color32::from_rgb(0xe8, 0x5d, 0x75),
        ChangeKind::Renamed | ChangeKind::TypeChange => Color32::from_rgb(0xa3, 0x71, 0xf7),
        ChangeKind::Conflicted => Color32::from_rgb(0xf2, 0x6b, 0x3a),
        ChangeKind::Modified => Color32::from_rgb(0xf2, 0xa9, 0x3b),
    }
}

pub fn change_name(kind: ChangeKind) -> &'static str {
    match kind {
        ChangeKind::Added => tr!("新增"),
        ChangeKind::Modified => tr!("修改"),
        ChangeKind::Deleted => tr!("删除"),
        ChangeKind::Renamed => tr!("重命名"),
        ChangeKind::TypeChange => tr!("类型变更"),
        ChangeKind::Untracked => tr!("未跟踪"),
        ChangeKind::Conflicted => tr!("冲突"),
    }
}

/// 画出文件状态徽标。
pub fn paint_change_badge(ui: &Ui, rect: Rect, kind: ChangeKind) {
    icons::paint_change(ui.painter(), rect.center(), kind, change_color(kind));
}

/// 在一行里画出提交图。
pub fn paint_graph_row(ui: &Ui, rect: Rect, row: &GraphRow, merge: bool, is_head: bool) {
    let painter = ui.painter().with_clip_rect(rect);
    let x = |column: usize| rect.left() + LANE_WIDTH * column as f32 + LANE_WIDTH / 2.0;
    let top = rect.top();
    let mid = rect.center().y;
    let bottom = rect.bottom();
    let width = 1.2;

    for edge in &row.edges {
        let stroke = Stroke::new(width, lane_color(edge.color));
        let (start, end) = match edge.kind {
            EdgeKind::Through => (Pos2::new(x(edge.from), top), Pos2::new(x(edge.to), bottom)),
            EdgeKind::TopToNode => (Pos2::new(x(edge.from), top), Pos2::new(x(edge.to), mid)),
            EdgeKind::NodeToBottom => (Pos2::new(x(edge.from), mid), Pos2::new(x(edge.to), bottom)),
        };
        if (start.x - end.x).abs() < 0.5 {
            painter.line_segment([start, end], stroke);
        } else {
            let half = (end.y - start.y) / 2.0;
            let curve = epaint::CubicBezierShape::from_points_stroke(
                [
                    start,
                    Pos2::new(start.x, start.y + half),
                    Pos2::new(end.x, end.y - half),
                    end,
                ],
                false,
                Color32::TRANSPARENT,
                stroke,
            );
            painter.add(curve);
        }
    }

    let center = Pos2::new(x(row.node), mid);
    let color = lane_color(row.color);
    if merge {
        painter.circle(
            center,
            3.0,
            ui.visuals().panel_fill,
            Stroke::new(1.2, color),
        );
    } else {
        painter.circle(
            center,
            3.4,
            color,
            Stroke::new(1.0, ui.visuals().panel_fill),
        );
    }
    if is_head {
        painter.circle_stroke(center, 5.5, Stroke::new(1.0, color));
    }
}

/// 从 `left` 开始画引用标签（描边、图标、跟随泳道颜色），返回标签之后的横坐标。
pub fn paint_ref_labels(
    ui: &Ui,
    clip: Rect,
    mut left: f32,
    labels: &[RefLabel],
    lane: Color32,
) -> f32 {
    let painter = ui.painter().with_clip_rect(clip);
    let text_color = ui.visuals().strong_text_color();
    for label in labels {
        let (icon, color) = match label.kind {
            RefKind::Head => (Some(Icon::Check), lane),
            RefKind::LocalBranch => (None, lane),
            RefKind::RemoteBranch => (Some(Icon::Remote), lane.gamma_multiply(0.75)),
            RefKind::Tag => (Some(Icon::Tag), Color32::from_rgb(0x9a, 0x9a, 0x9a)),
            RefKind::Stash => (Some(Icon::Stash), Color32::from_rgb(0x9a, 0x9a, 0x9a)),
        };
        let galley = painter.layout_no_wrap(
            middle_ellipsis(&label.name, MAX_LABEL_CHARS),
            FontId::proportional(11.5),
            text_color,
        );
        let icon_w = if icon.is_some() { 13.0 } else { 0.0 };
        let size = Vec2::new(galley.size().x + icon_w + 10.0, 17.0);
        let chip = Rect::from_min_size(Pos2::new(left, clip.center().y - size.y / 2.0), size);
        painter.rect_filled(chip, CornerRadius::same(4), color.gamma_multiply(0.35));
        painter.rect_stroke(
            chip,
            CornerRadius::same(4),
            Stroke::new(1.0, color),
            egui::StrokeKind::Inside,
        );
        if let Some(icon) = icon {
            let center = Pos2::new(chip.left() + 5.0 + icons::SMALL / 2.0, chip.center().y);
            icons::paint(&painter, center, icons::SMALL, icon, text_color);
        }
        let text_pos = Pos2::new(
            chip.left() + 5.0 + icon_w,
            chip.center().y - galley.size().y / 2.0,
        );
        painter.galley(text_pos, galley, text_color);
        left = chip.right() + 4.0;
        if left > clip.right() {
            break;
        }
    }
    left + 2.0
}

/// 引用标签最多显示的字符数，更长的名字从中间省略。
const MAX_LABEL_CHARS: usize = 30;

fn middle_ellipsis(text: &str, max: usize) -> String {
    let count = text.chars().count();
    if count <= max {
        return text.to_string();
    }
    let head = max / 2;
    let tail = max - head - 1;
    let start: String = text.chars().take(head).collect();
    let end: String = text.chars().skip(count - tail).collect();
    format!("{start}…{end}")
}

/// 只画单行文本，超出 `rect` 的部分被裁掉。
pub fn paint_clipped_text(
    ui: &Ui,
    rect: Rect,
    text: &str,
    font: FontId,
    color: Color32,
    align_right: bool,
) {
    let painter = ui.painter().with_clip_rect(rect);
    let (pos, align) = if align_right {
        (
            Pos2::new(rect.right(), rect.center().y),
            Align2::RIGHT_CENTER,
        )
    } else {
        (Pos2::new(rect.left(), rect.center().y), Align2::LEFT_CENTER)
    };
    painter.text(pos, align, text, font, color);
}

fn pane_resize_id(ui: &Ui, salt: &str) -> egui::Id {
    ui.scope_id().with(salt).with("__resize")
}

/// 上一帧这根分割条正在被拖，或刚刚松开。这时不要用保存的尺寸覆盖它。
pub fn pane_resize_busy(ui: &Ui, salt: &str) -> bool {
    ui.ctx()
        .read_response(pane_resize_id(ui, salt))
        .is_some_and(|response| response.dragged() || response.drag_stopped())
}

/// 把全局尺寸写进面板状态。正在拖动时不写，避免把拖动弹回去。
fn apply_saved_span(ui: &Ui, salt: &str, size: f32, axis: usize) {
    if !size.is_finite() || size < 1.0 || pane_resize_busy(ui, salt) {
        return;
    }
    let id = ui.scope_id().with(salt);
    ui.data_mut(|data| {
        let existing = data.get_persisted::<egui::PanelState>(id);
        if existing.is_some_and(|state| (state.outer_rect.size()[axis] - size).abs() < 0.5) {
            return;
        }
        let mut rect = existing
            .map(|state| state.outer_rect)
            .unwrap_or_else(|| Rect::from_min_size(Pos2::ZERO, Vec2::splat(size)));
        let mut new_size = rect.size();
        new_size[axis] = size;
        rect = Rect::from_min_size(rect.min, new_size);
        data.insert_persisted(id, egui::PanelState { outer_rect: rect });
    });
}

/// 内容至少占满面板已经分到的宽度。否则只有一行标题时，分割条会缩回最小宽度。
pub fn fill_allocated_width(ui: &mut Ui) {
    ui.set_min_width(ui.available_width());
}

/// 内容至少占满面板已经分到的高度。
pub fn fill_allocated_height(ui: &mut Ui) {
    ui.set_min_height(ui.available_height());
}

pub fn paint_loading(ui: &mut Ui) {
    ui.centered_and_justified(|ui| {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(tr!("正在读取仓库…"));
        });
    });
}

pub fn apply_saved_width(ui: &Ui, salt: &str, width: f32) {
    apply_saved_span(ui, salt, width, 0);
}

pub fn apply_saved_height(ui: &Ui, salt: &str, height: f32) {
    apply_saved_span(ui, salt, height, 1);
}

/// 上一帧松开了这个面板的分割条时，返回松开后的外尺寸。
///
/// 拖动过程中不记，避免每一帧都落盘；窗口被挤窄时分割条没有被拖过，也不会覆盖用户定好的尺寸。
pub fn released_pane_size(ui: &Ui, salt: &str, size: f32) -> Option<f32> {
    if !size.is_finite() || size < 1.0 {
        return None;
    }
    let stopped = ui
        .ctx()
        .read_response(pane_resize_id(ui, salt))
        .is_some_and(|response| response.drag_stopped());
    stopped.then_some(size)
}

//! 单位状态视觉与只读战斗反馈的 egui 绘制（表现层，贴合真实模型包围盒）。

use w3_render::display_hints;

use crate::hud::{HudModel, HudUnit, to_color};

/// 绘制单个单位的只读状态视觉：血条、选中绿圈 / 框、英雄蓝条与等级徽章。
///
/// 所有几何以 `unit.bounds_*`（真实模型投影包围盒）为锚点，贴合 3D 实体；
/// 2.5px 队伍色点仅对选中 / 编组 / 调试态显示，消除全场紫点（R13.6）。
pub(super) fn draw_unit_status(
    painter: &egui::Painter,
    model: &HudModel,
    unit: &HudUnit,
    show_group_dot: bool,
) {
    if !unit.visible && unit.owner != model.local_player {
        return;
    }
    let hints = display_hints(
        model.team_palette.color_index(unit.owner),
        unit.hp,
        unit.max_hp,
        unit.selected,
    );
    let team_color = to_color(hints.team_color);
    let center = egui::pos2(unit.screen[0], unit.screen[1]);
    if unit.selected || show_group_dot {
        painter.circle_filled(center, 2.5, team_color);
    }
    let mut frame = egui::Rect::from_min_max(
        egui::pos2(unit.bounds_min[0], unit.bounds_min[1]),
        egui::pos2(unit.bounds_max[0], unit.bounds_max[1]),
    );
    if frame.width() < 12.0 || frame.height() < 12.0 {
        frame = egui::Rect::from_center_size(center, egui::vec2(12.0, 12.0));
    }
    if let Some(ring) = hints.selection_ring {
        // 选中绿圈贴合模型包围盒底部中心，并加贴边选框。
        let ring_center = egui::pos2(frame.center().x, frame.max.y - frame.height() * 0.15);
        let radius = (frame.width().max(12.0) * 0.55).min(48.0);
        painter.circle_stroke(ring_center, radius, egui::Stroke::new(2.0, to_color(ring)));
        painter.rect_stroke(
            frame,
            egui::CornerRadius::ZERO,
            egui::Stroke::new(1.5, to_color(ring)),
            egui::StrokeKind::Outside,
        );
    }
    // 血条：受伤 / 选中 / 己方单位常显，贴合真实模型顶边。
    let show_hp = unit.selected || unit.hp < unit.max_hp || unit.owner == model.local_player;
    if show_hp {
        let bar = egui::Rect::from_min_size(
            egui::pos2(frame.min.x, frame.min.y - 7.0),
            egui::vec2(frame.width().max(14.0), 3.0),
        );
        painter.rect_filled(bar, egui::CornerRadius::ZERO, egui::Color32::DARK_RED);
        let filled =
            egui::Rect::from_min_size(bar.min, egui::vec2(bar.width() * hints.hp_fraction, 3.0));
        painter.rect_filled(
            filled,
            egui::CornerRadius::ZERO,
            egui::Color32::from_rgb(72, 200, 72),
        );
    }
    if unit.hero_level.is_some() || unit.max_mana > 0 {
        let mana_fraction = (unit.mana as f32 / unit.max_mana.max(1) as f32).clamp(0.0, 1.0);
        let bar = egui::Rect::from_min_size(
            egui::pos2(frame.min.x, frame.min.y - 11.0),
            egui::vec2(frame.width().max(14.0), 3.0),
        );
        painter.rect_filled(
            bar,
            egui::CornerRadius::ZERO,
            egui::Color32::from_rgb(20, 28, 72),
        );
        let filled =
            egui::Rect::from_min_size(bar.min, egui::vec2(bar.width() * mana_fraction, 3.0));
        painter.rect_filled(
            filled,
            egui::CornerRadius::ZERO,
            egui::Color32::from_rgb(72, 132, 236),
        );
    }
    if let Some(level) = unit.hero_level {
        let badge = egui::pos2(frame.min.x - 4.0, frame.min.y - 12.0);
        painter.circle_filled(badge, 6.0, egui::Color32::from_rgb(28, 46, 28));
        painter.circle_stroke(
            badge,
            6.0,
            egui::Stroke::new(1.0, egui::Color32::from_rgb(212, 180, 72)),
        );
        painter.text(
            badge,
            egui::Align2::CENTER_CENTER,
            level.to_string(),
            egui::FontId::proportional(8.0),
            egui::Color32::from_rgb(240, 228, 176),
        );
    }
}

/// 绘制只读战斗表现反馈（光环 / 施法弹道 / 命中闪光）；纯表现层派生。
pub(super) fn draw_combat_feedback_overlay(painter: &egui::Painter, model: &HudModel) {
    let feedback = &model.combat_feedback;
    for aura in &feedback.auras {
        if let Some(unit) = model.units.iter().find(|unit| unit.id == aura.source) {
            let center = egui::pos2(unit.screen[0], unit.screen[1]);
            painter.circle_stroke(
                center,
                aura.radius_world.min(64.0).max(8.0),
                egui::Stroke::new(
                    1.2,
                    egui::Color32::from_rgba_unmultiplied(160, 120, 240, 160),
                ),
            );
        }
    }
    for projectile in &feedback.projectiles {
        if let (Some(from), Some(to)) = (
            model.units.iter().find(|unit| unit.id == projectile.source),
            model.units.iter().find(|unit| unit.id == projectile.target),
        ) {
            painter.line_segment(
                [
                    egui::pos2(from.screen[0], from.screen[1]),
                    egui::pos2(to.screen[0], to.screen[1]),
                ],
                egui::Stroke::new(
                    1.5,
                    egui::Color32::from_rgba_unmultiplied(240, 200, 96, 200),
                ),
            );
        }
    }
    for hit in &feedback.hits {
        if let Some(unit) = model.units.iter().find(|unit| unit.id == hit.entity) {
            painter.circle_stroke(
                egui::pos2(unit.screen[0], unit.screen[1]),
                7.0,
                egui::Stroke::new(
                    1.5,
                    egui::Color32::from_rgba_unmultiplied(255, 120, 80, 210),
                ),
            );
        }
    }
}

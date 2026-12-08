//! 前置菜单的 egui 绘制层：只读消费 [`MenuState`]，只产出 [`MenuAction`]。
//!
//! 不持有窗口 / GPU / 网络句柄、不改权威状态；UI 文案来自 i18n（ASCII），
//! MUST NOT 进日志、权威状态或状态哈希（CODEBUDDY.md §3 / ADR 0002）。

use super::state::{
    GameSpeed, Handicap, MenuAction, MenuScreen, MenuState, ObserverMode, PlayerColor,
    ResourceLevel, SlotKind,
};
use crate::i18n::MENU;
use crate::melee::Race;

const RACES: [(Race, &str); 4] = [
    (Race::Human, "Human"),
    (Race::Orc, "Orc"),
    (Race::Undead, "Undead"),
    (Race::NightElf, "Night Elf"),
];

const TEAMS: [(u8, &str); 5] = [
    (0, "None"),
    (1, "Team 1"),
    (2, "Team 2"),
    (3, "Team 3"),
    (4, "Team 4"),
];

/// 绘制当前屏并收集本帧动作；调用方按序 `MenuState::apply`。
pub fn draw(ctx: &egui::Context, state: &MenuState) -> Vec<MenuAction> {
    let mut actions = Vec::new();
    // egui 0.37 的 CentralPanel::show 接 `&mut Ui`；菜单用铺满整窗的无标题
    // Window 作为根容器，内容仍是普通 `Ui`，不加载字体资产（ADR 0001）。
    egui::Window::new("w3_menu_root")
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .fixed_rect(ctx.viewport_rect())
        .show(ctx, |ui| match state.screen {
            MenuScreen::Main => draw_main(ui, &mut actions),
            MenuScreen::Lan => draw_lan(ui, state, &mut actions),
            MenuScreen::CreateGame => draw_create(ui, state, &mut actions),
            MenuScreen::Room => draw_room(ui, state, &mut actions),
        });
    actions
}

fn draw_main(ui: &mut egui::Ui, actions: &mut Vec<MenuAction>) {
    ui.vertical_centered(|ui| {
        ui.add_space(72.0);
        ui.heading(MENU.main_title);
        ui.add_space(48.0);
        ui.add_enabled(false, egui::Button::new(MENU.main_single_player));
        ui.label(MENU.main_single_player_hint);
        if ui.button(MENU.main_lan).clicked() {
            actions.push(MenuAction::OpenLan);
        }
        ui.add_enabled(false, egui::Button::new(MENU.main_options));
        if ui.button(MENU.main_exit).clicked() {
            actions.push(MenuAction::Quit);
        }
    });
}

/// 单行输入框：值变化立刻产出一个 Set 动作，由状态机回写。
fn named_field(
    ui: &mut egui::Ui,
    label: &str,
    value: &str,
    action: fn(String) -> MenuAction,
    actions: &mut Vec<MenuAction>,
) {
    ui.label(label);
    let mut buffer = value.to_owned();
    if ui.text_edit_singleline(&mut buffer).changed() {
        actions.push(action(buffer));
    }
}

fn draw_lan(ui: &mut egui::Ui, state: &MenuState, actions: &mut Vec<MenuAction>) {
    ui.heading(MENU.lan_title);
    ui.horizontal(|ui| {
        named_field(
            ui,
            MENU.player_name,
            &state.player_name,
            MenuAction::SetPlayerName,
            actions,
        );
    });
    ui.separator();
    ui.label(MENU.lan_games);
    egui::Grid::new("lan_rooms").striped(true).show(ui, |ui| {
        ui.label(MENU.lan_column_game);
        ui.label(MENU.lan_column_map);
        ui.label(MENU.lan_column_host);
        ui.label(MENU.lan_column_slots);
        ui.end_row();
        if state.rooms.is_empty() {
            ui.label(MENU.lan_no_games);
            ui.end_row();
        }
        for (index, room) in state.rooms.iter().enumerate() {
            let selected = state.selected_room == Some(index);
            let row = format!(
                "{}   {}   {}   {}/{}",
                room.game_name, room.map_name, room.host, room.players, room.capacity
            );
            if ui.selectable_label(selected, row).clicked() {
                actions.push(MenuAction::SelectRoom(index));
            }
            ui.end_row();
        }
    });
    ui.separator();
    ui.horizontal(|ui| {
        if ui.button(MENU.lan_create).clicked() {
            actions.push(MenuAction::CreateGame);
        }
        let selected = state.selected_room;
        if ui
            .add_enabled(selected.is_some(), egui::Button::new(MENU.lan_join))
            .clicked()
        {
            if let Some(index) = selected {
                actions.push(MenuAction::JoinRoom(index));
            }
        }
        if ui.button(MENU.lan_refresh).clicked() {
            actions.push(MenuAction::RefreshRooms);
        }
        if ui.button(MENU.back).clicked() {
            actions.push(MenuAction::Back);
        }
        if ui.button(MENU.quit).clicked() {
            actions.push(MenuAction::Quit);
        }
    });
}

fn draw_create(ui: &mut egui::Ui, state: &MenuState, actions: &mut Vec<MenuAction>) {
    ui.heading(MENU.create_title);
    egui::Grid::new("create_fields")
        .striped(true)
        .show(ui, |ui| {
            named_field(
                ui,
                MENU.game_name,
                &state.settings.game_name,
                MenuAction::SetGameName,
                actions,
            );
            ui.end_row();
            named_field(
                ui,
                MENU.map,
                &state.settings.map_name,
                MenuAction::SetMapName,
                actions,
            );
            ui.end_row();
            named_field(
                ui,
                MENU.map_dir,
                &state.settings.map_dir,
                MenuAction::SetMapDir,
                actions,
            );
            ui.end_row();
            named_field(
                ui,
                MENU.defs_dir,
                &state.settings.defs_dir,
                MenuAction::SetDefsDir,
                actions,
            );
            ui.end_row();
            named_field(
                ui,
                MENU.relay,
                &state.settings.relay,
                MenuAction::SetRelay,
                actions,
            );
            ui.end_row();
            named_field(
                ui,
                MENU.bind,
                &state.settings.bind,
                MenuAction::SetBind,
                actions,
            );
            ui.end_row();
            named_field(
                ui,
                MENU.session,
                &state.settings.session,
                MenuAction::SetSession,
                actions,
            );
            ui.end_row();
        });
    ui.separator();
    ui.label(MENU.map_options);
    draw_map_options(ui, state, actions, true);
    ui.separator();
    ui.horizontal(|ui| {
        if ui.button(MENU.lan_create).clicked() {
            actions.push(MenuAction::EnterRoom);
        }
        if ui.button(MENU.back).clicked() {
            actions.push(MenuAction::Back);
        }
    });
}

/// 稳定候选项下拉；只在值变化时产出动作。
fn combo<T, F>(
    ui: &mut egui::Ui,
    label: &str,
    current: T,
    options: Vec<(T, &'static str)>,
    action: F,
    actions: &mut Vec<MenuAction>,
) where
    T: PartialEq + Copy,
    F: Fn(T) -> MenuAction,
{
    let mut selected = current;
    let text = options
        .iter()
        .find(|(value, _)| *value == current)
        .map(|(_, label)| *label)
        .unwrap_or("");
    egui::ComboBox::from_label(label)
        .selected_text(text)
        .show_ui(ui, |ui| {
            for (value, label) in &options {
                ui.selectable_value(&mut selected, *value, *label);
            }
        });
    if selected != current {
        actions.push(action(selected));
    }
}

/// 房间选项：已接线开关可编辑，未接线档位显式禁用并标注边界。
fn draw_map_options(
    ui: &mut egui::Ui,
    state: &MenuState,
    actions: &mut Vec<MenuAction>,
    editable: bool,
) {
    let options = state.settings.options;
    let mut revealed = options.revealed;
    let mut teams_together = options.teams_together;
    let mut lock_teams = options.lock_teams;
    if ui
        .add_enabled(
            editable,
            egui::Checkbox::new(&mut revealed, MENU.option_revealed),
        )
        .changed()
    {
        actions.push(MenuAction::SetRevealed(revealed));
    }
    if ui
        .add_enabled(
            editable,
            egui::Checkbox::new(&mut teams_together, MENU.option_teams_together),
        )
        .changed()
    {
        actions.push(MenuAction::SetTeamsTogether(teams_together));
    }
    if ui
        .add_enabled(
            editable,
            egui::Checkbox::new(&mut lock_teams, MENU.option_lock_teams),
        )
        .changed()
    {
        actions.push(MenuAction::SetLockTeams(lock_teams));
    }
    // 三个档位当前权威结算不消费：UI 显式禁用，不冒充已实现。
    ui.add_enabled_ui(false, |ui| {
        combo(
            ui,
            MENU.option_resources,
            options.starting_resources,
            ResourceLevel::ALL
                .iter()
                .map(|value| (*value, value.label()))
                .collect(),
            MenuAction::SetStartingResources,
            actions,
        );
        combo(
            ui,
            MENU.option_speed,
            options.game_speed,
            GameSpeed::ALL
                .iter()
                .map(|value| (*value, value.label()))
                .collect(),
            MenuAction::SetGameSpeed,
            actions,
        );
        combo(
            ui,
            MENU.option_observers,
            options.observers,
            ObserverMode::ALL
                .iter()
                .map(|value| (*value, value.label()))
                .collect(),
            MenuAction::SetObserverMode,
            actions,
        );
    });
    ui.label(MENU.option_not_wired);
}

fn draw_room(ui: &mut egui::Ui, state: &MenuState, actions: &mut Vec<MenuAction>) {
    ui.heading(MENU.room_title);
    ui.label(format!(
        "{}  |  {}",
        state.settings.game_name, state.settings.map_name
    ));
    ui.separator();
    ui.label(MENU.room_slots);
    for (index, slot) in state.settings.slots.iter().enumerate() {
        // War3 房间口径：房主可改全部槽位，加入方只能改本席设置；槽位类型
        // Open / Closed / Computer 是房主专属权限。
        let editable = state.host || index == state.local_slot;
        ui.horizontal(|ui| {
            ui.label(format!("Slot {}", index + 1));
            ui.add_enabled_ui(editable, |ui| {
                combo(
                    ui,
                    MENU.slot_race,
                    slot.race,
                    RACES.to_vec(),
                    |value| MenuAction::SetSlotRace(index, value),
                    actions,
                );
                combo(
                    ui,
                    MENU.slot_color,
                    slot.color,
                    PlayerColor::ALL
                        .iter()
                        .map(|color| (*color, color.label()))
                        .collect(),
                    |value| MenuAction::SetSlotColor(index, value),
                    actions,
                );
                combo(
                    ui,
                    MENU.slot_team,
                    slot.team,
                    TEAMS.to_vec(),
                    |value| MenuAction::SetSlotTeam(index, value),
                    actions,
                );
                combo(
                    ui,
                    MENU.slot_handicap,
                    slot.handicap,
                    Handicap::ALL
                        .iter()
                        .map(|value| (*value, percent_label(*value)))
                        .collect(),
                    |value| MenuAction::SetSlotHandicap(index, value),
                    actions,
                );
                ui.add_enabled_ui(state.host, |ui| {
                    combo(
                        ui,
                        MENU.slot_kind,
                        slot.kind,
                        vec![
                            (SlotKind::Open, MENU.slot_open),
                            (SlotKind::Closed, MENU.slot_closed),
                            (SlotKind::Computer, MENU.slot_computer),
                        ],
                        |value| MenuAction::SetSlotKind(index, value),
                        actions,
                    );
                });
            });
        });
    }
    ui.separator();
    // 两端各自的本机导出目录 / 绑定地址是会话参数（ADR 0001 / ADR 0004）：
    // 加入方不经过「新建游戏」屏，须在房间屏同样可编辑。
    egui::Grid::new("room_local_paths")
        .striped(true)
        .show(ui, |ui| {
            named_field(
                ui,
                MENU.map_dir,
                &state.settings.map_dir,
                MenuAction::SetMapDir,
                actions,
            );
            ui.end_row();
            named_field(
                ui,
                MENU.defs_dir,
                &state.settings.defs_dir,
                MenuAction::SetDefsDir,
                actions,
            );
            ui.end_row();
            named_field(
                ui,
                MENU.bind,
                &state.settings.bind,
                MenuAction::SetBind,
                actions,
            );
            ui.end_row();
        });
    ui.separator();
    ui.label(MENU.map_options);
    draw_map_options(ui, state, actions, state.host);
    if state.countdown > 0 {
        ui.label(format!(
            "{} {}s  |  {} {}/{}",
            MENU.countdown,
            state.countdown,
            MENU.loading,
            state.loaded_slots.len(),
            state.settings.slots.len(),
        ));
    }
    ui.separator();
    // 房间聊天：消息走 TCP 星型会话，房主广播后统一回写 `chat_log`。
    ui.label(MENU.chat);
    egui::ScrollArea::vertical()
        .id_salt("room_chat_log")
        .max_height(140.0)
        .show(ui, |ui| {
            for line in &state.chat_log {
                ui.label(format!("{}: {}", line.sender, line.text));
            }
        });
    ui.horizontal(|ui| {
        let mut draft = state.chat_draft.clone();
        let input = ui.add(
            egui::TextEdit::singleline(&mut draft)
                .hint_text(MENU.chat_hint)
                .desired_width(320.0),
        );
        if input.changed() {
            actions.push(MenuAction::SetChatDraft(draft.clone()));
        }
        let send = ui.button(MENU.chat_send);
        if send.clicked() || (input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
            if !draft.trim().is_empty() {
                actions.push(MenuAction::SendChat(draft));
            }
        }
    });
    ui.label(if state.host {
        MENU.host_hint
    } else {
        MENU.waiting_host
    });
    ui.horizontal(|ui| {
        if ui
            .add_enabled(state.can_start(), egui::Button::new(MENU.start_game))
            .clicked()
        {
            actions.push(MenuAction::StartGame);
        }
        if ui.button(MENU.back).clicked() {
            actions.push(MenuAction::Back);
        }
    });
}

fn percent_label(value: Handicap) -> &'static str {
    match value {
        Handicap::Full => "100%",
        Handicap::SeventyFive => "75%",
        Handicap::Fifty => "50%",
    }
}

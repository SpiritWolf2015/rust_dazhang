//! 前置菜单的 egui 绘制层：只读消费 [`MenuState`]，只产出 [`MenuAction`]。
//!
//! 不持有窗口 / GPU / 网络句柄、不改权威状态；UI 文案来自 i18n（中文 / 缺源
//! ASCII 回落），MUST NOT 进日志、权威状态或状态哈希
//! （CODEBUDDY.md §3 / ADR 0002）。经典皮肤只替换同一个 `Ui` 的控件外观与
//! 背景贴图，动作产出链路逐字段不变（设计 D3）。

use super::skin::MenuSkin;
use super::state::{
    GameSpeed, Handicap, MenuAction, MenuScreen, MenuState, ObserverMode, PlayerColor,
    ResourceLevel, SlotKind,
};
use crate::i18n::{MENU, MenuTexts};
use crate::melee::Race;
use w3_core::AiDifficulty;

const RACES: [(Race, &str); 5] = [
    (Race::Human, "Human"),
    (Race::Orc, "Orc"),
    (Race::Undead, "Undead"),
    (Race::NightElf, "Night Elf"),
    (Race::Random, "Random"),
];

const TEAMS: [(u8, &str); 5] = [
    (0, "None"),
    (1, "Team 1"),
    (2, "Team 2"),
    (3, "Team 3"),
    (4, "Team 4"),
];

/// 绘制当前屏并收集本帧动作；调用方按序 `MenuState::apply`。
///
/// 无皮肤基线：经典皮肤由宿主经 [`draw_with_texts`] 注入，两个入口共用
/// 同一个绘制函数与同一个动作产出链路。
pub fn draw(ctx: &egui::Context, state: &MenuState) -> Vec<MenuAction> {
    draw_with_texts(ctx, state, &MenuSkin::degraded(), &MENU)
}

/// 带经典皮肤与 i18n 文案档位的绘制入口（窗口宿主使用）。
pub fn draw_with_texts(
    ctx: &egui::Context,
    state: &MenuState,
    skin: &MenuSkin,
    texts: &MenuTexts,
) -> Vec<MenuAction> {
    let mut actions = Vec::new();
    // egui 0.37 的 CentralPanel::show 接 `&mut Ui`；菜单用铺满整窗的无标题
    // Window 作为根容器，内容仍是普通 `Ui`；皮肤只改外观、不新开呈现管线。
    egui::Window::new("w3_menu_root")
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .fixed_rect(ctx.viewport_rect())
        .show(ctx, |ui| {
            skin.apply(ui);
            match state.screen {
                MenuScreen::Main => draw_main(ui, texts, &mut actions),
                MenuScreen::Lan => draw_lan(ui, state, texts, &mut actions),
                MenuScreen::CreateGame => draw_create(ui, state, texts, &mut actions),
                MenuScreen::Room => draw_room(ui, state, texts, &mut actions),
            }
        });
    actions
}

fn draw_main(ui: &mut egui::Ui, texts: &MenuTexts, actions: &mut Vec<MenuAction>) {
    ui.vertical_centered(|ui| {
        ui.add_space(72.0);
        ui.heading(texts.main_title);
        ui.add_space(48.0);
        ui.add_enabled(false, egui::Button::new(texts.main_single_player));
        ui.label(texts.main_single_player_hint);
        if ui.button(texts.main_lan).clicked() {
            actions.push(MenuAction::OpenLan);
        }
        ui.add_enabled(false, egui::Button::new(texts.main_options));
        if ui.button(texts.main_exit).clicked() {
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

fn draw_lan(
    ui: &mut egui::Ui,
    state: &MenuState,
    texts: &MenuTexts,
    actions: &mut Vec<MenuAction>,
) {
    ui.heading(texts.lan_title);
    ui.horizontal(|ui| {
        named_field(
            ui,
            texts.player_name,
            &state.player_name,
            MenuAction::SetPlayerName,
            actions,
        );
    });
    ui.separator();
    ui.label(texts.lan_games);
    egui::Grid::new("lan_rooms").striped(true).show(ui, |ui| {
        ui.label(texts.lan_column_game);
        ui.label(texts.lan_column_map);
        ui.label(texts.lan_column_host);
        ui.label(texts.lan_column_slots);
        ui.end_row();
        if state.rooms.is_empty() {
            ui.label(texts.lan_no_games);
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
        if ui.button(texts.lan_create).clicked() {
            actions.push(MenuAction::CreateGame);
        }
        let selected = state.selected_room;
        if ui
            .add_enabled(selected.is_some(), egui::Button::new(texts.lan_join))
            .clicked()
        {
            if let Some(index) = selected {
                actions.push(MenuAction::JoinRoom(index));
            }
        }
        if ui.button(texts.lan_refresh).clicked() {
            actions.push(MenuAction::RefreshRooms);
        }
        if ui.button(texts.back).clicked() {
            actions.push(MenuAction::Back);
        }
        if ui.button(texts.quit).clicked() {
            actions.push(MenuAction::Quit);
        }
    });
}

fn draw_create(
    ui: &mut egui::Ui,
    state: &MenuState,
    texts: &MenuTexts,
    actions: &mut Vec<MenuAction>,
) {
    ui.heading(texts.create_title);
    egui::Grid::new("create_fields")
        .striped(true)
        .show(ui, |ui| {
            named_field(
                ui,
                texts.game_name,
                &state.settings.game_name,
                MenuAction::SetGameName,
                actions,
            );
            ui.end_row();
            named_field(
                ui,
                texts.map,
                &state.settings.map_name,
                MenuAction::SetMapName,
                actions,
            );
            ui.end_row();
            named_field(
                ui,
                texts.map_dir,
                &state.settings.map_dir,
                MenuAction::SetMapDir,
                actions,
            );
            ui.end_row();
            named_field(
                ui,
                texts.defs_dir,
                &state.settings.defs_dir,
                MenuAction::SetDefsDir,
                actions,
            );
            ui.end_row();
            named_field(
                ui,
                texts.relay,
                &state.settings.relay,
                MenuAction::SetRelay,
                actions,
            );
            ui.end_row();
            named_field(
                ui,
                texts.bind,
                &state.settings.bind,
                MenuAction::SetBind,
                actions,
            );
            ui.end_row();
            named_field(
                ui,
                texts.session,
                &state.settings.session,
                MenuAction::SetSession,
                actions,
            );
            ui.end_row();
        });
    ui.separator();
    ui.label(texts.map_options);
    draw_map_options(ui, state, texts, actions, true);
    ui.separator();
    ui.horizontal(|ui| {
        if ui.button(texts.lan_create).clicked() {
            actions.push(MenuAction::EnterRoom);
        }
        if ui.button(texts.back).clicked() {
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
    texts: &MenuTexts,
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
            egui::Checkbox::new(&mut revealed, texts.option_revealed),
        )
        .changed()
    {
        actions.push(MenuAction::SetRevealed(revealed));
    }
    if ui
        .add_enabled(
            editable,
            egui::Checkbox::new(&mut teams_together, texts.option_teams_together),
        )
        .changed()
    {
        actions.push(MenuAction::SetTeamsTogether(teams_together));
    }
    if ui
        .add_enabled(
            editable,
            egui::Checkbox::new(&mut lock_teams, texts.option_lock_teams),
        )
        .changed()
    {
        actions.push(MenuAction::SetLockTeams(lock_teams));
    }
    // 起始资源 / 游戏速度两档当前权威结算不消费：UI 显式禁用，不冒充已实现。
    ui.add_enabled_ui(false, |ui| {
        combo(
            ui,
            texts.option_resources,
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
            texts.option_speed,
            options.game_speed,
            GameSpeed::ALL
                .iter()
                .map(|value| (*value, value.label()))
                .collect(),
            MenuAction::SetGameSpeed,
            actions,
        );
        ui.label(texts.option_not_wired);
    });
    // 观察者三档已接线：`Referees` 让房主本席成为只读裁判位；
    // 编辑权与其它地图选项一致（房主专属）。
    ui.add_enabled_ui(editable, |ui| {
        combo(
            ui,
            texts.option_observers,
            options.observers,
            ObserverMode::ALL
                .iter()
                .map(|value| (*value, value.label()))
                .collect(),
            MenuAction::SetObserverMode,
            actions,
        );
    });
    ui.label(texts.option_observers_wired);
}

fn draw_room(
    ui: &mut egui::Ui,
    state: &MenuState,
    texts: &MenuTexts,
    actions: &mut Vec<MenuAction>,
) {
    ui.heading(texts.room_title);
    ui.label(format!(
        "{}  |  {}",
        state.settings.game_name, state.settings.map_name
    ));
    ui.separator();
    ui.label(texts.room_slots);
    for (index, slot) in state.settings.slots.iter().enumerate() {
        // War3 房间口径：房主可改全部槽位，加入方只能改本席设置；槽位类型
        // Open / Closed / Computer 是房主专属权限。
        let editable = state.host || index == state.local_slot;
        ui.horizontal(|ui| {
            ui.label(format!("Slot {}", index + 1));
            ui.add_enabled_ui(editable, |ui| {
                combo(
                    ui,
                    texts.slot_race,
                    slot.race,
                    RACES.to_vec(),
                    |value| MenuAction::SetSlotRace(index, value),
                    actions,
                );
                combo(
                    ui,
                    texts.slot_color,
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
                    texts.slot_team,
                    slot.team,
                    TEAMS.to_vec(),
                    |value| MenuAction::SetSlotTeam(index, value),
                    actions,
                );
                combo(
                    ui,
                    texts.slot_handicap,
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
                        texts.slot_kind,
                        slot.kind,
                        vec![
                            (SlotKind::Open, texts.slot_open),
                            (SlotKind::Closed, texts.slot_closed),
                            (SlotKind::Computer, texts.slot_computer),
                        ],
                        |value| MenuAction::SetSlotKind(index, value),
                        actions,
                    );
                    // 三档电脑难度：选中即确认 Computer 槽并带难度，
                    // 已为 Computer 的槽位可改档，不产生无难度中间态。
                    combo(
                        ui,
                        texts.slot_difficulty,
                        slot.difficulty.unwrap_or(AiDifficulty::Normal),
                        vec![
                            (AiDifficulty::Newbie, texts.difficulty_newbie),
                            (AiDifficulty::Normal, texts.difficulty_normal),
                            (AiDifficulty::Insane, texts.difficulty_insane),
                        ],
                        |value| MenuAction::SetSlotDifficulty(index, value),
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
                texts.map_dir,
                &state.settings.map_dir,
                MenuAction::SetMapDir,
                actions,
            );
            ui.end_row();
            named_field(
                ui,
                texts.defs_dir,
                &state.settings.defs_dir,
                MenuAction::SetDefsDir,
                actions,
            );
            ui.end_row();
            named_field(
                ui,
                texts.bind,
                &state.settings.bind,
                MenuAction::SetBind,
                actions,
            );
            ui.end_row();
        });
    ui.separator();
    ui.label(texts.map_options);
    draw_map_options(ui, state, texts, actions, state.host);
    if state.countdown > 0 {
        ui.label(format!(
            "{} {}s  |  {} {}/{}",
            texts.countdown,
            state.countdown,
            texts.loading,
            state.loaded_slots.len(),
            state.settings.slots.len(),
        ));
    }
    ui.separator();
    // 房间聊天：消息走 TCP 星型会话，房主广播后统一回写 `chat_log`。
    ui.label(texts.chat);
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
                .hint_text(texts.chat_hint)
                .desired_width(320.0),
        );
        if input.changed() {
            actions.push(MenuAction::SetChatDraft(draft.clone()));
        }
        let send = ui.button(texts.chat_send);
        if send.clicked() || (input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
            if !draft.trim().is_empty() {
                actions.push(MenuAction::SendChat(draft));
            }
        }
    });
    ui.label(if state.host {
        texts.host_hint
    } else {
        texts.waiting_host
    });
    ui.horizontal(|ui| {
        if ui
            .add_enabled(state.can_start(), egui::Button::new(texts.start_game))
            .clicked()
        {
            actions.push(MenuAction::StartGame);
        }
        if ui.button(texts.back).clicked() {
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

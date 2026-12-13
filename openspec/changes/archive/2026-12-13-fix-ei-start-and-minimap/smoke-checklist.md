# 真窗口验收清单 — `fix-ei-start-and-minimap`

> 关联 `tasks.md` 的 6.1（真窗口人工验收清单）与 6.2（已知环境限制登记）。
> 本清单全部为**人工项**：只能在有 GPU / 显示设备的桌面执行；CI 与 CPU / 离屏回归只覆盖编译、确定性与静态画面，MUST NOT 冒充真窗口验收通过（`CODEBUDDY.md §9`、`WC3-MELEE-RULES.md §14` 第 5 条）。
> 截图 / 日志等冒烟产物 MUST NOT 入库，SHALL 落在 gitignored 的本机 `target/`（ADR 0001、`CODEBUDDY.md §6`）。
> 勾选 `- [x]` 仅当该项**实际观察通过**；未执行项如实标注「未执行 / 待人工」，不拿 CPU 合成证据或沉默当授权。

## 验收前准备

- 入口（仓库根目录）：`python tools/scripts/dazhang.py doctor` 自检，再执行 `python tools/scripts/dazhang.py smoke -- --windows 1`（`--` 之后参数原样透传 `tools/scripts/lan_smoke.py`；`--windows 1` 为 1 真人对 AI）。
- 就绪信号：终端出现 `[ready] one window up: melee frame zero sealed; operate the bound seat by keyboard+mouse` 再操作；窗口不会自动退出，验收完按 `Ctrl+C`，脚本会终止 relay 与窗口进程。
- 数据：gitignored 本机 `config.toml` 的 `map_dir` / `slk_dir` 指向 Echo Isles 自研导出（`local_data/maps/echoisles`、`local_data/tables`）；缺 YAML 导出时夹具显式报错、不回落合成 demo。
- 已知环境限制：本机 wgpu `acquire frame: Outdated` 属已登记波动（`tasks.md:40`、`design.md:86`）；出现时如实记录、不冒充通过、不据此放宽判据。
- 对照图（均留本机 `target/`、不入库）：本项目修复前 `Snipaste_2026-12-11_19-15-23.png`、War3 实机 `ei_2026-12-11_19-18-53.png`、本轮离屏正式态 `probe_billboard_final.png`、离屏缺陷态 `probe_angle_baseline.png` / `probe_yaw0.png`。
- 窗口内键位（`i18n.rs:203`）：LMB 拖拽框选、RMB 移动/攻击、`W/A/S/D` 平移、滚轮缩放、`Z/X` 旋转、点击小地图平移相机。

## A. 启动与日志

- [ ] **A1** `doctor` 报告 `cargo` / `rustc` / `protoc` / `config.toml` / `local_data/tables` / `local_data/maps` 均无 `WARN missing`。
- [ ] **A2** 冒烟命令拉起 relay → p1，出现 `[ready] one window up: melee frame zero sealed`；`[launch]` 顺序与 `[info] local smoke: ... windows=1 human_players=1 mode=melee` 一致。
- [ ] **A3** 启动日志含 `window created: width=... height=... scale_factor=...`（宽高与本机一致）、`models assembled: placements=... resolved=... static_vertices=...`、`minimap rasterized: source=exported_heightfield_and_tileset scope=presentation_only size=256`、`opening binding audit passed`。
- [ ] **A4** 无 `window creation failed` / `gpu init failed` / `frame failed:` / `reason=window_run_failed` / `melee session failed`；无 `minimap raster unavailable: ... fallback=procedural_backdrop`（出现即真底图降级，D1 判不通过）。
- [ ] **A5** `Ctrl+C` 打印 `[stop] interrupted by user` 且 relay / 窗口进程被清理，无残留进程、无 panic。

## B. 出生点位置与开局取景（复跑回归）

> 上一轮人工已确认出生点改正确，本轮 billboard 返工后须确认未回退；判据见 `decision-memo.md` C3 / C6 与 `crates/w3-client/src/melee/start_locations.rs:30`。

- [ ] **B1** 主城落在 EI 两个初始 `sloc` 投影 `(-81,46)` / `(73,46)`；本地席紧邻起始金矿 `(-88,56)`（约 12 世界单位），**不是**分矿 `(-76,-50)`（约 96 世界单位）。
- [ ] **B2** 开局镜头由同一 `sloc` 派生：一屏纳入主城 + 5 个农民、可立刻指出「我的基地在哪」；无整屏绿色条纹三角形 / alpha-test 树冠糊屏，看不到地图边界外深色虚空。
- [ ] **B3** 主城（建筑）/ 金矿（资源点）不响应 `Move`（R1.1 / R1.4）；框选农民后右键移动只移动可移动单位。

## C. 树 billboard 与经典观感（本轮核心验收项）

> 本轮修复：静态树 billboard 组后仰相机俯角 56°，使面片正对开局相机；对应关系 `crates/w3-client/src/model_assembly.rs:229`、`crates/w3-client/src/camera.rs:57`。

- [ ] **C1** 成片树呈**竖直针叶树**（锥形树冠 + 可辨棕色树干、有立面感），不再是贴地绿色圆斑 / 斜插圆柱树干；对照 `probe_angle_baseline.png`（缺陷态）与 `probe_billboard_final.png`（修复态）。
- [ ] **C2** 与 War3 实机 `ei_2026-12-11_19-18-53.png` 对照：树的竖直感、草地 / 土路纹理细密度、水体与崖层、整体亮度接近；**门槛项**，树仍为圆斑或整屏被树冠遮住即不通过，先反馈实施方再往下勾。
- [ ] **C3** 树为 Summer 绿（非雪白），地表贴图纹理清晰、草地 / 泥土 / 岩石 / 金矿可辨，无黑色菱形缺块。
- [ ] **C4** 滚轮拉近 / `WASD` 平移后画面稳定，不出现近裁剪面穿模或整屏单色三角形；拉近后仍可辨树与地形细节。
- [ ] **C5**（已知限制、不计失败）`Z/X` 旋转相机后树**不会**逐帧跟随转向：billboard 是装配期面向开局相机的近似，经典原作本就不允许旋转镜头；如影响观感，记为已知限制交人拍板，不扩本轮范围。

## D. 小地图、迷雾与 HUD 构图

- [ ] **D1** 小地图为 256×256 运行时栅格化**清晰真实底图**（崖灰 / 地表 `minimap_color` / 水深浅 / 不可玩区暗化），非 32×32 模糊程序化色块；日志无 `fallback=procedural_backdrop`。
- [ ] **D2** `sloc` / `ngol` 图标、单位点、视口框、`draw_fog_overlay` 与 3D 画面**轴向一致**；只有 VISIBLE 格敌方单位点进小地图；迷雾三态 / 已探索层为表现层只读派生。
- [ ] **D3** 点击小地图只平移表现层相机、3D 画面随之变化，**不生成任何权威命令**（无 `Attack` / `Move` 日志、选中集合不变）。
- [ ] **D4** HUD 为**底部固定面板 + 顶部细资源条**：命令卡 / 小地图 / 肖像在底部约 1/4 区域，资源信息在顶部细条，3D 内容区不被左侧全高浮窗覆盖；文字可读、无缺字方块。

## E. 日志与合规

- [ ] **E1** 所有日志为英文结构化 `key=value`，无中文文案进日志；`[NOTE]` 关键字提示与终端聚合输出正常。
- [ ] **E2** `git status --short` 无新增地形 / 贴图 / 小地图底图 / MPQ 派生资产；`config.toml` 与 `local_data/` 仍被 gitignore 忽略、仓库零资产（ADR 0001）。
- [ ] **E3** 记录「CI 双平台与 `verify_all.py` 只覆盖编译 + CPU 门禁，不验证 GPU 真窗口观感」，不以门禁绿灯代替本清单。

## 验收记录

| 分组 | 结论 | 证据（截图 / 日志片段） |
|---|---|---|
| A1–A5 启动与日志 | ☐ 通过 ☐ 不通过 ☑ 未执行 | 待人工 |
| B1–B3 出生点位置与开局取景 | ☐ 通过 ☐ 不通过 ☑ 未执行 | 待人工复跑确认未回退 |
| C1–C5 树 billboard 与经典观感（C2 为门槛项） | ☐ 通过 ☐ 不通过 ☑ 未执行 | 待人工；本轮仅离屏 A-B 与 CPU 回归自证 |
| D1–D4 小地图 / 迷雾 / HUD | ☐ 通过 ☐ 不通过 ☑ 未执行 | 待人工 |
| E1–E3 日志与合规 | ☐ 通过 ☐ 不通过 ☑ 未执行 | 待人工 |

## 验收后回填

1. 把各分组结论同步到 `tasks.md` 的 `6.1` / `6.2`，逐项勾 `- [x]`；无证据项保持「未执行 / 待人工」，**AI 不代签**真窗口清单（`CODEBUDDY.md §9`、critic 清单 11④）。
2. 不通过项把 `window created: ...`、`models assembled: ...`、`minimap rasterized ...` 与报错日志贴回实施方定位；`tasks.md:39` 保持「待人工」直到人工填写结论。
3. 已知限制（billboard 装配期近似、不随 `Z/X` 转向；本机 wgpu `acquire frame: Outdated`；图标分类命名启发式 R1；同机双窗口 / 跨机 LAN / 完整一局 / 像素视觉对齐 / golden hash 双平台逐字节比对 / CI 双平台一律待人工或待 VM）见 `decision-memo.md`「critic 代码门」与「待确认项」、`design.md` Risks，不计为本清单失败项、不冒充已解决。
4. 人工 push / Windows-Linux CI 双平台 / `openspec archive fix-ei-start-and-minimap -y` 按 `CODEBUDDY.md §4` 由人工独占执行。

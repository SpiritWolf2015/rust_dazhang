# 决策纪要 — align-classic-opening-z-up-and-layout

## 承重约束

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | EI 旧图仍是左上席；镜像在主视图，不在席位、地图数据或 yaw。将地形的 X/Y 填入 XZ、同时用 Y-up 右手观察会把屏幕右轴指向地图西侧。Debian13 按原地形与公式复算，矿点和主城屏幕 x 约为 1322 和 1090；同眼位 Z-up 分别约为 598 和 830。此为公式复算，不是修复后的真窗口。 | `crates/w3-client/src/melee/start_locations.rs:23-30`、`crates/w3-render/src/terrain.rs:127-143`、`crates/w3-render/src/gpu/mod.rs:488-521` |
| C2 | 工人坐标是帧 0 权威命令参数，不是模型朝向；两席旧方案固定向东，修镜像后仍不会进矿与主城之间。 | `crates/w3-client/src/melee/lan_start.rs:64-73,386-408`、`openspec/specs/lan-playable-window/spec.md:90-102` |
| C3 | 本机经典 1.27a 的 EI 脚本调用种族开局。经典开局以最近矿、种族布阵与工人锚点为输入；无矿有独立布局；不死有食尸鬼，暗夜生命之树有自己的落点。不是所有族都一主城五个同类工人，也不能把上游初次镜头初始化当成经典最终开局焦点。 | `war3map.j:1068,1167-1168`；本机 `Scripts/Blizzard.j:8149-8162,8204-8228,8234-8302,8309-8371,8381-8458,8465-8537,8569-8592`。Debian13 已重新以 w3-export 的 --extract 从本机指定经典安装的四个归档按旧取证顺序取 Blizzard.j；同安装 Maps/FrozenThrone/(2)EchoIsles.w3x 经 MpqArchive::open_embedded/read_file 读 war3map.j，复核 :1068、:1167-1168 与四族分派。安装绝对位置只留本机，仓库不含原文/资产。 |
| C4 | 原生 MDX 已有 Z-up 数据；旧 glTF 顶点已经过轴旋转，直接拿来不能称为 MDX 原轴。Warsmash 模型旋转与相机姿态分开；原生 MDX 不额外转轴。 | `crates/w3-export/src/export/gltf.rs:12-17`、`crates/w3-content/src/gltf.rs:8-22`；Warsmash 固定提交 `CameraManager.java:47`、`GameCameraManager.java:95-123`、`RenderUnit.java:394-405`（参考见 design） |
| C5 | 相机绝对焦点到相对 pan 的换算保持单点；旧焦点和朝向规格的批准文本不解锁；D5 以新 delta 接管其身份键，防止以后覆盖。B 会改变帧 0 参数值，但不增加状态字段；当前构建录像使用同批输入而非重新推导几何。 | `crates/w3-client/src/camera.rs:45-70`、`openspec/changes/align-opening-camera-focus-frame/specs/wc3-viewport-parity/spec.md:5-12`、`crates/w3-net/src/melee.rs:201-219`、`crates/w3-app/src/replay.rs:1-20` |
| C6 | 用户参考图是 EI 左上暗夜，旧截图是人族。暗夜实机复验必须绑定真实生命之树、小精灵和矿模型，不能拿占位或人族截图代签。 | 用户指定 `target/ei_2026-12-11_19-18-53.png`；`crates/w3-client/examples/melee.rs:144-155`；本机已核暗夜模型存在 |
| C7 | Debian13 的 UnitRoles 是零记录占位表；九个开局定义都可凭精确逻辑键匹配到本机定义及 UnitUI 模型。生命之树在 UnitBalance 为建筑且速度非零，现有纯速度分支不足以作扎根分类。新局可用既有冻结角色字段及根状态表达真实分类，不新增字段；输入过滤不代替权威执行。 | 本机只读 UnitData / UnitBalance / UnitUI 核对（不入库）；crates/w3-app/src/inject.rs:1090-1150、crates/w3-client/src/melee/lan_start.rs:294-327、lan_seats.rs:334-366、crates/w3-content/src/model_index.rs:182-225 |
| C8 | 两个 v20 席位的 Ready 比较和席 1 上行裁决发生在生产 relay；客户端 verify_opening 只做本地合法性。v3 文件头没有 SIM_VERSION，不能据此宣称整个历史 v3 跨契约可恢复。 | crates/w3-net/src/session.rs:245-259、crates/w3-relay/src/melee.rs:472-504,633-655、crates/w3-app/src/replay.rs:38-60,135-160 |
| C9 | 本机 3264 个存量 glTF 均有 w3-export generator；固定旧 Godot 源码证明相同 Y-up 几何，但通用生成器不足以证明来源，且旧骨骼节点不一定含可还原的枢轴。 | crates/w3-export/src/export/gltf.rs:510-557,599-608、crates/w3-content/src/gltf.rs:685-740；Godot 18b7a70 mat4.js:138-141、mdx-gltf.js:139-149,229-248,374 |
| C10 | 两个在途相机增量的重叠键未进入主规格；主 billboard 明写 shader 零改动，与真实 Z-up 光向量冲突。常驻增量的三个需求键独立但存在 ABI 待裁决备注。 | openspec/specs/3d-rendering/spec.md:63-94、openspec/changes/align-opening-camera-focus-frame/specs/wc3-viewport-parity/spec.md:5、openspec/changes/converge-classic-camera-and-facing/specs/3d-rendering/spec.md:5、openspec/changes/rewrite-presentation-architecture/specs/3d-rendering/spec.md:24-41；crates/w3-render/src/shaders/scene.wgsl:62-63 |

## 拍板决策

- **P1 一个后续 change，两批先后实施。** 用户明确回复「确认按上述两批单独立项，更新规格后继续修复」；所确认方案为先统一右手 Z-up、模型绕 +Z 且不补 yaw，再按种族从最近矿派生开局并用 EI 左上暗夜同条件复验。被否：只翻屏幕、改席位、再试 yaw 或改 FOV；不能同时修正 C1 与 C2。
- **P2 独立写 delta，不改旧批准指纹。** 这是本次新 change 约定，不声称用户已批准成文后的指纹。被否：把开局布阵塞回旧 change 或让旧 delta 后归档覆盖。旧稿不解锁；新规格接管焦点、朝向和现行新局录像条文，旧人工清单另核（C2、C5、C10）。

- **成文取舍（非新增用户拍板）：** 旧资产只保兼容子集，不强制重导或猜来源；本机离线提供开局参数但不把几何参数塞入冻结定义；焦点不再次查矿；当前录像不重造帧 0（C3、C5、C7–C9）。

- **P3 不把旧开发版兼容作为前置。** 用户明确要求不再以游戏未完成阶段的历史兼容拖延镜头修复。删除旧构建混跑、留旧实录及向后兼容要求；保留当前构建的 relay 拒绝、确定性、快照和录像验收。A 不受 B 的权威规则实现或历史录制影响。

## 待确认项

- **B 的已批准成文方案（实施前基线）：** R1.2 / R1.4 沿用权威要求。在真实冻结定义复用建筑/可拔根字段；真实 EI 已核 UnitBalance.isbldg 和 UnitAbilities 到 AbilityData 的基础扎根能力关联。启用既有根规则并在 Spawn 时登记初始扎根；输入读当前内核判据，不以输入过滤放行。参见 D3、crates/w3-app/src/inject.rs:1090-1150、crates/w3-core/src/sim_match_frame.rs:390-415,436-459、sim_match_items_faction.rs:1567-1577。批准的是当前锁定规格，不等于已经实现。
- [待实施] 本机资料证实扎根古树可有非零定义速度；R1.4 / R13.6 旧通用实现口径建议限于合成夹具。真实新局消费权威根态，D5 记录接管的需求键；按规则 §14 不提前改正文。
- A、B 已按同一四件套指纹分别获用户批准；观察到的经典与项目规则差异仍按实际实施结果核对。
- D2 资产标记、D3 的定义输入与 D5 的需求接管是已获生产实施许可的成文取舍；未实际合并或归档。等距矿、零向量等没有经典可核裁决的边界，采用 design 中标注的项目取舍候选，随规格门确认。经典引擎额外碰撞推挤、地形落地与截图像素级等价不作已核事实；若实施结果依赖它们，列出偏差和证据，不静默调 yaw 或模型尺度。

## 停止条件

- 承重约束可重查；未核项标明范围；规格门获用户确认后方可实施。真窗口证据不代签人工验收。

## 规则文档同步

- **结论：需同步且已同步（2026-12-18 收尾）。** 依据 `openspec/config.yaml` 正式规则与 §14 第 5 条：本 change 是玩法 change、design 引用 `R-x.y`，不豁免。B 触及 R1.1 / R1.2 / R1.4、R4.1、R11.5、R12.2 / R12.4 / R12.7 与 R13.6 相关实现覆盖；实际落地范围按 CPU 回归、CI 与 Debian13 真窗口证据登记，已在附录「规则 → 实现覆盖对照」追加本轮承接补记、在 §15 追加 2026-12-18 变更记录。
- 不把规则编号引用冒充已实现：B 批 `3.1 / 3.2 / 3.3 / 3.5` 的真实双端联机、回放与同机双窗实证未勾，矿外观 / HUD / 碰撞 / 迷雾与光晕颜色差异属已知限制；R1.4 / R13.6 现行「合成速度分层」文字与真实正速度扎根古树不符，按 §14 第 2 条保持 `[待核 / 待批准]`，本轮不改正文、不新增矿权玩法、资源或英雄规则编号。

## 移植文档同步

- **结论：A 批同步已完成，B 批考古结论同步未做（如实登记）。** 触及 token `warsmash`：A 批已就地订正 `docs/porting/warsmash/details/05-经典相机真值链与朝向链.md`、`07-开局镜头链与单位朝向.md` 与 `docs/porting/comparison/04-开局镜头与朝向结构对照.md` 及对应索引，固定提交锚统一为 `f9e0aeed…`；B 批在 design「## 参考项目对照」补 Warsmash 拾取语义锚（`War3MapViewer.java:1557-1606`、`MeleeUI.java:4591-4604,4673-4686`），仅语义对照、不复制代码。
- `python tools/scripts/check_porting_docs.py` 实际退出码 0：`files=18 violations=0 selftest=29 failed=0`；两处最近 `00-索引.md` 与总索引已核。B 批考古结论的 `port-doc-syncer` 就地同步未执行，属 B 批遗留，不冒充完成；知识库为 L3 推导层，不覆盖权威规格。

## 修复前真窗口基线

- Debian13 已采 EI 左上人族旧构建真窗口：同席位在小地图左上，主视图矿在主城右上、五工人在主城左边；开局模型校验 tick=1 verified=107。截图只留本机忽略路径。这是 A 的旧基线，不是暗夜或修复后验收。

- 生产矩阵独立验红：Debian13 的忽略目录探针用旧 Camera 与 ScreenProjection 投影同高地标。西 x=742.96、东 x=561.04；北 y=262.36、南 y=410.83。东西序断言失败、南北序通过。此为缺陷态，不是修复后测试。

## 最新规格复核

- 只读 critic 就 9ddddd7d… 复审：A 无规格阻塞、不依赖 B；B 的移动条款、延期计划反证和回放应用入口须补齐。当前修订已订正草案，待人工批准；不提前改 R1.4 / R13.6 规则正文。

## 规格门

- status: approved
- fingerprint: 19839b217c2cc9631d9b2b66a41e5b0a56b2548a4c1afc250e8aad3b5c4c434e
- A 批人工批准：2026-12-17，用户明确选择「批准 A 批开工（推荐）」，对应四件套指纹 372c56e3b7f1431c2584bac904f7ccadff2fb0f5aa57bfb4403328568e7af674。仅授权右手 Z-up 呈现、模型资产边界、拾取及 Debian13 自测；不批准 B，不代签人工验收。
- B 批人工批准：2026-12-17，用户明确回复「批准按当前规格开工 B 批」。Debian13 严格校验通过，指纹与 A 批锁定版本一致。两批均获实施许可；人工窗口验收不在此批准内。

- B 最小渲染增量：用户明确回复「确认最小加法混合方案，直接在 Debian13 实现、自测左上暗夜 EI的五个小精灵是否位于生命之树与金矿之间且可选」。本轮确认仅覆盖 D3.1、已知真实启动阻塞和自动自测，不代签人工验收；上方历史 A/B 批记录仍各自锚定原指纹，后文 A 批的 pending 叙述仅指当时。
- 证据：Debian13 启动已执行帧 0（836 定义、12 条 Spawn），但出现 missing_or_mismatched_model key=ewsp；本机 glTF 六个网格只使用 mode=3，crates/w3-render/src/model_geometry.rs:151 旧过滤会丢弃它们。只读规格复审确认范围与 ABI，采纳近层先画的深度回归与上游取舍区分；不重复入库本机资产。
- 拾取修复人工批准：2026-12-17，用户明确指示「先提交现有改动。然后批准修复小精灵拾取，先更新规格再实窗复测」。这是对本轮「更新规格四件套与决策纪要 + 按批准的最小方案修复小精灵拾取 + 实窗复测」的人工批准，status: approved 保留，四件套指纹由 7a97d49e… 更新为 19839b217c2cc9631d9b2b66a41e5b0a56b2548a4c1afc250e8aad3b5c4c434e（新四件套，见 D3.2 与各 spec 的 ADDED/Scenario、tasks 3.2b/3.4）。批准只覆盖规格更新、拾取修复与实窗复测，不改相机 / Z-up 投影 / 内容区 / 顶点 ABI / 加法混合 GPU 路径 / 命令生成层；**不代签用户真窗口效果或人工验收**，5.1 与「A 批实窗自测」的人工边界不变，真窗口截图只留本机忽略路径。
- 拾取方案被否方向台账（与 design D3.2 备选对应）：改 `entity_screen_boxes` 剔除 Additive 顶点（会改 HUD/选中框/命中共用的顶点流真值源、越出输入层）；引入射线—三角形相交复刻经典 `rayPickUnit`（范围过大、只读语义边界与不复制 Java 代码）；拖框提交时按建筑类别过滤选中集合（改既有混选语义与命令生成层，移动资格过滤已足够）；仅缩小 `PICK_RADIUS` 或改相机/投影（不解决「全部命中插入」与「包围盒相交」两个根因，且触 A 已批准的视图链）。

## B 批拾取真窗口证据与根因

- Debian13 左上暗夜 EI 真窗口（同族、相当内容区、真实模型）已证实五个真实小精灵位于生命之树与金矿之间、可辨；帧 0 绑定审计 `tick=1 verified=107` 通过。但拾取失败：单击一只会同时选中邻近实体，拖框能选到五只却把生命之树也选进来。截图只留本机忽略路径、不入库、不含资产，仓库内相对路径为 `target/opening-b-ei-nightelf-recheck-1.png`（单击）与 `target/opening-b-ei-nightelf-recheck-box.png`（拖框）。此为修复前缺陷态，不是修复后验收，不代签人工窗口效果（5.1）。
- 根因锚（VM 与本机均已核对）：`crates/w3-render/src/scene.rs:1629-1664` 的 `Scene::entity_screen_boxes` 用 `instance_vertices` 全部模型顶点投影屏幕包围盒，作为 HUD 标记 / 选中框 / 框选命中的单一真值源；小精灵材质全是 `wc3FilterMode=3`（Additive），烘焙顶点 `TEX_MODE_ADDITIVE=5`（`crates/w3-render/src/scene.rs:69`），发光四边形把选择包围盒撑大、五只互相重叠。`crates/w3-client/src/input.rs:706-751` 的 `commit_selection`：单击分支在包围盒外再扩 `PICK_RADIUS=24.0`（:120, :732-735）并把所有命中的本席实体插入 selection；框选分支按「包围盒与拖框相交」即选（:736-741）；生命之树本体包围盒很大，与只圈五只的拖框相交故被误收。
- 固定 Warsmash 提交 `f9e0aeed4be372d6016519d0e97b384aa873f374` 的拾取语义对照（矩阵 T4/T5，锚 `docs/references/UPSTREAM.md:109-110`）：`core/src/com/etheller/warsmash/viewer5/handlers/w3x/War3MapViewer.java:1557-1606` 的 `rayPickUnit` 用射线—网格相交返回单一最近实体；`core/src/com/etheller/warsmash/viewer5/handlers/w3x/ui/MeleeUI.java:4591-4604` 拖框提交时优先只保留本席非建筑单位、`:4673-4686` 的 `processClickSelect` 单击只加一个。仅作语义对照、不复制 Java 代码、不引入新依赖（AGPLv3 / ADR 0001）；取舍与备选见 design D3.2 与「## 参考项目对照」，不宣称像素级等同经典。

## A 批实窗自测

- Debian13 真实 EI 同一左上人族席、同配置与输入，对照旧版和 A 的 1920×1029 游戏窗口。金矿从主城右上回到左上，小地图席位未变，工人仍是原帧 0 的布阵。启动日志有 opening binding audit passed（tick=1，verified=107）。
- X11 注入单击中央农民与框选农民群，窗口反馈分别为单个及五个绿色选框，主城未入框。截图和日志仅留本机忽略目录，不入库。树 billboard 仍使用摆放原点近似，不能说成真实 PIVT。
- A 的自测不代签同族经典暗夜人工验收。未改 R1.4 / R13.6 的权威执行或开局布阵；规则覆盖待 B 的实际实施结果再更新。

## A 批确定性对照

- Debian13 对照 Windows HEAD 4c30e3e 的纯源码副本与 A 构建，冻结同一 EI 地图、定义、种子、开局与 AI 命令；只给 A 端施加平移、旋转、缩放、改窗口大小。生产 canonical 帧 0 各 528 字节；tick 0–61 共 62 条状态哈希与完整快照 Debug 编码逐字节相等，末帧哈希 dada5f16069b64d5。Debug 编码仅作测试观测，不是新增快照文件格式。
- 真实抽样发现旧 MDX 解析把变长轨道和外层记录误当成固定节点头，令农民、主城导出均误报重复对象 0。按 BONE 的通用节点与尾部关联 ID、ATCH 的外层大小与内层通用节点拆读，保留 ObjectId → PIVT 语义，不放宽真重复 ID 校验。修复后限定导出两个模型及所需贴图，合计 34 项，零失败；资产不入库。
- 知识库已就地同步 warsmash 05、07 及 comparison 04 与对应索引；知识库结构门禁 18 篇无违规，自测 29 项通过。A 不改 R1.4 / R13.6，B 实施后再核规则文档。整个 change 规格门仍 pending，不改四件套批准指纹。
- 农民与主城的新旧 glTF 经生产入口装配：两者的可见网格位置、法线、索引、UV 和抽样贴图像素分别一致；新模型分别读取 31、55 个带对象 ID 的源枢轴；同模型普通、季节入口结果一致。
- 首次 A 批完整构建的 Debian13 workspace 基线：124 个测试集，2121 个测试通过，零失败；定向客户端 lib 272、视口 7、导出器 lib 174、determinism 34 项均通过。源码格式、代码预算及严格 OpenSpec 同通过。VM 没有 Git 数据，需 Git 的整套门禁不在 VM 伪造通过。
- 开工前置复核：A 的单批批准指纹未变，D5 的 21 个 MODIFIED 主规格键均存在，待接管的旧在途键未进入主规格，常驻三键无重叠。复用旧姿态证据，从本机经典补丁归档 UI/MiscData.txt 的 Camera 段按 Warsmash 读取链复算六档：三组 Rotation、六档眼位单位方向和近远裁剪次序通过；开局三角度及全表俯角/FOV 口径相符，不推出实际眼距或窗口比例相同。真值文件留在忽略目录。

## A 批代码审查修订

- A 审查发现程序化小地图用地图 Y 作高度，缺资产时还把底图和树按南朝上写行；已改用 Z 与共用北向写行。原高度轴在生产测试验红，修后通过；另测试客户端实际回退中的北侧水、树和矿图标共格。修正真实开局与离屏诊断的 XYZ 次序、临时配置保留模型来源，路径断言不再把来源键当路径。
- 原生 glTF 仅删来源标记时旧实现仍加载并错转几何，生产读取回归在缺陷态失败。三种支持形状均检查已知外层展示根，非约定的可见网格祖先变换显式拒绝；内容层 71 项通过。本机 3264 个旧项目模型文件均符合旧展示根契约；对非对称旧顶点，漏恢复和重复恢复分别不能命中原始期望。
- GPU 独立投影地标：另一相机姿态的整套拾取矩阵及只错配逆矩阵均失败，正式态通过。客户端以两种宽高比、默认和旋转姿态对实际展开的合成模型逐一点击与框选；旧镜像的生产方向回归、负 yaw/固定偏角以及后仰/停更 billboard 的生产回归继续保留。相机与逆投影共用口径，不据此声称真窗口已实现跨帧缓存复用或已接通常驻节点绘制。
- 修订后的 Debian13 真 EI 窗口再次通过实体绑定审计（tick=1、verified=107）。最新单选及框选窗口截图与首轮 A 证据分别字节一致；截图只留忽略路径。仍非 B 批布阵或经典暗夜验收。
- 固定上游焦点、视图、朝向和例外的锚已就地校正；拆分版行号单列。知识库检查 18 篇零违规、自测 29 项通过；格式、代码预算、determinism 34 项及严格 OpenSpec 通过。由 Windows 只读 Git 文件清单在 Debian13 检查编码（898 文本）、源码约定（319 Rust 文件）与候选资产（零违规）；VM 仍不持有 Git 数据。
- 统一门禁的规格检查仅承认整个 change 获批；当前单独调用依然拒绝 pending。未改门禁、未放宽批准、未将 B 增量合并主规格。最新全量回归及最终独立复核单列，不把首轮绿结果当作修订后已通过。

## A 批回归终态与复审处置

- 二轮代码审查指出两项问题：对照文档把拆分版的摆放、权威角和 JASS 行号混入固定版；真实几何拾取测试的质心距逻辑中心过近，缺盒也会命中占位。分别订正 04、05、07 的固定证据，将拆分版单独标注；偏移合成几何，四组视口/姿态下正例均命中、空盒及未注入盒的点选与框选均不命中。最后一轮仅变交互测试和文档，未改生产代码。
- Debian13 的 workspace 最终生产代码回归覆盖 124 个测试集、2126 项通过、零失败、1 项忽略；随后同 workspace 特性集合重跑加强后的 interaction，26 项通过、零失败。格式检查、代码预算、严格 OpenSpec 和 A 原批准指纹通过；知识库 18 篇零违规、29 项内置自测通过。
- 最终读取器重跑本机真实农民、主城，普通与季节结果各自相等，新旧模型的位置、法线、索引、UV 和所测贴图一致；原生带 ObjectId 的枢轴数量仍分别为 31、55。A 的自测及定向复验已完成，不代签 B 或人工验收。
- 整项规格门仍为 pending；其机械检查拒绝此状态。整项代码门未放行，双平台 CI 未运行，暂不提交，不把 A 的单批批准改记为整项批准。时点标注：本条及 :95 的 pending 叙述为当时 A 批单批状态；整项规格门已于 2026-12-17 记为 status: approved（见「## 规格门」，本轮新指纹 19839b21…），两者不矛盾。

## B 批拾取修复实窗复测

- 同构建、同隔离资源目录、同 EI 左上暗夜真窗口；`opening binding audit passed: tick=1 verified=107`，`opening entity bindings assembled: bound=107`。修复后未选首帧与修复前 `target/opening-b-ei-nightelf.png` 字节一致（`c1ae322f…`），说明只改输入层命中判定、未改渲染或加法混合。
- 逐只单击五个真实小精灵：每张截图恰有一对竖边与一对横边，即一个矩形选中框；五张的框坐标分别为 `(893,1026)×(295,388)`、`(844,980)×(326,418)`、`(939,1075)×(327,419)`、`(861,1001)×(371,462)`、`(918,1058)×(371,463)`，互不相同，HUD 显示 `Unit HP: 120/120`（小精灵）。修复前 `target/opening-b-ei-nightelf-recheck-1.png` 单击同类点同时出现多个框且 HUD 为 `756/1300`（生命之树）。
- 仅圈五只的拖框：恰好五个框（10 条竖边、6 组横边，与五张单图边框集合一致），无生命之树大框，HUD 仍为 `120/120`，矿与树均未误选。修复前 `target/opening-b-ei-nightelf-recheck-box.png` 多出 `(926,158)` 竖边与 `(351,216)` 横边（树的大框）且 HUD 为 `654/1300`。截图与 `target/zoom_png.py`、`target/pick_diag.py` 只读诊断脚本均留本机忽略目录，不入库、不含资产。
- 证据相对路径：`target/opening-b-ei-pick-fixed-idle.png`、`target/opening-b-ei-pick-fixed-click-{1..5}.png`、`target/opening-b-ei-pick-fixed-drag.png`、`target/opening-b-ei-pick-fixed-box.png`；同窗日志在 VM 隔离目录的 `opening-fixed.log`。
- 定向回归：`cargo test -p w3-client --test interaction` 29 项通过（含三组新验红）、`w3-render` lib 81、`gpu_headless` 4、`determinism` 34、`cargo fmt --all -- --check`、代码预算、严格 OpenSpec 与新指纹 `19839b21…` 均通过。
- GitHub Actions 双平台 `verify_all.py` 的 `cargo test` 检查报错根因不是 `input.rs` 拾取修复，而是 `5c368bf` 把 `examples/melee.rs` 与 `lan_launch.rs` 重写为真实装配链后，7 个 `include_str!` 源码级接线 / 次序 / 资产判据仍检查旧字符串：`closure_layout_tests.rs`、`lan_start_tests.rs`（3 项）、`p26_startup_derivation.rs`（2 项 `missing_token=load_export_definitions(defs_dir)`）、`playable_assets_regression.rs`（2 项 replace 未命中与旧 `with_local_seat`）。本轮只把测试判据、缺陷态 `replace` 目标与元断言同步到当前真实接线（`inject_real_melee`、`classic_opening::assemble`、`bind_classic_opening_entities`、`.with_local_seat(seat, Some(focus))`、`assemble_for_lan`），未改生产代码，形态①缺陷态仍验红；Debian13 `cargo test --workspace`（与 CI 同一入口）、`cargo fmt --all -- --check` 全绿，本机编码 / 源码约定 / 提交信息 / 规格门 / 规则文档同步检查通过。CI 双平台由用户 push 后复核。
- 边界：AI 自测不代签 5.1 人工验收；矿外观、HUD、碰撞、资源与队伍色光晕仍属已知未复刻项，不宣称像素级等同经典。

## 归档处置（2026-12-18）

- **用户结论与 5.1 边界**：用户 2026-12-18 明确「已推送。GitHub Action执行成功。我看截图开局相机镜头已正确，农民已在主城和金矿之间了，可以归档相关change了」，并经批准归档本 change 与旧 `align-opening-camera-focus-frame`、同步 delta 后归档。用户口述只覆盖开局相机镜头与农民相对矿/主城的位置，**未逐项签收 5.1 全文**（暗夜主城—五小精灵—金矿构图、朝向、点击与框选）；只读 critic 代码门复核按清单 10④/13 判定「真窗口人工清单 MUST NOT 标通过」为阻塞项，已撤回本轮误勾的 `5.1 [x]`，保持 `- [ ]`。AI 真窗口自测、自动截图与 CI 全绿不代签人工验收。
- **代码门复核（critic，只读）**：结论「阻塞 1 项，撤回后归档；另登记 4 项警告」。已核查通过：`w3-core` 无 state_hash / snapshot / fixed / frame / command 改动、`SNAPSHOT_VERSION=20` 未 bump、无新增权威字段；A 前后 62 条状态哈希与完整快照逐字节相等（末帧 `dada5f16…`）；三组新验红与 7 个 `include_str` 判据仍具判别力；固定提交 `f9e0aeed…` 与 AGPLv3 语义对照边界、资产零入库、编码/源码约定/提交信息/移植知识库/严格 OpenSpec/批准指纹一致；双平台 CI 全绿采信用户登记（本机按约定不重跑 cargo）。D5：主 `wc3-viewport-parity/spec.md:11-53` 与 `3d-render/spec.md:63-96` 无待接管旧焦点/朝向键，7 个 delta 的 ADDED 合法、停止条件未触发。
- **同步与归档范围**：本 change 7 个 delta spec 已按 `openspec-sync-specs` 智能合并进主 specs（ADDED 10 条、MODIFIED 21 个 Requirement、Scenario 新增或更新 63 个；`openspec validate --specs` 42 passed / 0 failed、编码 OK），随后移入 `openspec/changes/archive/2026-12-18-align-classic-opening-z-up-and-layout/`。旧 `align-opening-camera-focus-frame` 按 D5 以 `--skip-specs` 无规格合并归档，避免旧 `sloc+pad` 焦点口径覆盖本 change 同名 ADDED 接管键；旧 change 的 `5.1 / 5.2` 保持未勾、不动其锁定指纹。
- **归档警告（如实登记、不冒充完成）**：`tasks.md` 的 `3.1 / 3.2 / 3.3 / 3.5` 未勾＝B 批真实双端联机、回放与同机双窗实证遗留；`4.3` 已勾仅覆盖 A 批知识库就地订正与 `check_porting_docs.py`（`files=18 violations=0 selftest=29 failed=0`），B 批考古结论的 `port-doc-syncer` 同步未执行；delta `lan-playable-window/spec.md:122` 的「v19 快照」历史身份键标题与主 spec 19 / 代码 v20 口径不一，按 critic 建议登记、不改标题；矿外观、HUD、碰撞、资源、队伍色光晕与像素级等价属已知未复刻项，不声称跨平台确定性已达成。

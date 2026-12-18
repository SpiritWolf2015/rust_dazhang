# Design

## Context

旧视图把地图 [X,Y,高] 以 [X,高,Y] 组织，置换行列式为 −1；对这组坐标调用右手 Y-up look-at 并把眼位选在地图南侧，向右方向就是 −X（`crates/w3-render/src/terrain.rs:127-143`、`crates/w3-render/src/gpu/mod.rs:488-521`）。这解释 EI 左上席的金矿出现在主城右上，不是换席。固定 `WORKER_OFFSETS` 还使所有工人向东生成（`crates/w3-client/src/melee/lan_start.rs:64-95,386-408`）；只纠正镜像，工人群仍不在矿向。用户已确认单独立项；不直接改主 specs 及在途 change 的原文/指纹；D5 逐键处理覆盖关系。

## Goals / Non-Goals

- A：生产和夹具同一个右手空间，原生模型、相机与逆投影同源；不动帧 0 字节。
- B：合法真实输入经同一个开局装配派生四族阵容、落点和一次性本席焦点；分别验两席、多矿、无矿、稳定重开和当前构建录像。玩法范围 S1/S2/S3；依据 R1.1 / R1.2 / R1.4、R4.1、R11.5、R12.2 / R12.4 / R12.7、R13.6。
- 不增加冻结定义或权威状态的字段，不改命令编码或协议结构；不实现 JASS VM、开局资源/英雄、矿权变更或完整 WC3 碰撞复刻。不将资产、脚本、真值表或截图入库，不以同场景几何对齐冒充像素级一致。

## Decisions

### D1｜A：全场景以 XY 为地面，+Z 为高度

- 从 `TerrainMesh` 建网、地表/水、场景展开、静态节点和法线到顶点输出一次切换；有方向性的绕序、剔除、光照（仅迁世界向量，ABI 保持）、标记、世界高度采样、输入射线平面、滚动/拖动、billboard 的局部轴和相机平面同步迁移。小地图仍用地图 XY；UI 像素朝下的 Y 映射只发生在真正的像素边界，不重新翻转源数据。
- `Camera::matrix`、相机缓存、`ScreenProjection` 共用同一 Z-up 眼位/视图/投影及内容区；单夹具/真窗口都不得有另一路 yaw 或矩阵。保留已批准焦点的 `绝对坐标 − 地形中心` 单点、旋转/俯角/视野/眼距语义；相机开局水平角字段换算与单位朝向含义不同，不为模型加符号或偏角。
- 备选：只镜像最终颜色缓冲、调相机角度、保留反手性地图再逐调用补偿。均拒绝：命中、阴影/法线、朝向和相机不会同时修正。ADR 0002：A 仅操作表现层，固定输入、初始命令、逐帧哈希/快照与基线成对比较应不变；不承诺额外平台结果。

### D2｜A：原生模型不换轴；兼容只发生在资产入口

| 输入 | 标准 glTF 场景 | 游戏资产入口 |
|---|---|---|
| 新项目导出：asset.generator=w3-export，asset.extras.w3ModelBasis=mdx-z-up-v1 | 根节点绕 X 负四分之一圈并保留 0.01 等比展示尺度；根下仍是原始 MDX 坐标和单位 | 校验标记及查看器根；按原生 ObjectId 查 PIVT，不按节点遍历序号，区分真实零枢轴与缺失；直接读原生几何和已有枢轴，不烘焙外层旋转或尺度 |
| 旧项目导出：generator 精确为 w3-export，缺 w3ModelBasis | 原文件不改，局部值已是 [x,z,-y] | 对位置、法线及既有枢轴节点 translation 用 [gx,-gz,gy] 一次还原；0.01 不进游戏 |
| 旧 Godot 导出或合成标准 Y-up 夹具 | 原文件不改 | 装配调用方明确声明输入来源为已知 Y-up 静态子集；通过 ModelCatalog 所用 WC3 加载入口，把 config.toml 中本机已有转模根显式标作 Godot 18b7a70 子集；普通与季节共用。按活动场景的 mesh 节点选绑定姿态原始网格，跳过该转换器用零 scale 隐藏的节点，不烘焙外层展示尺度。只还原可证的几何与同单位枢轴；不把缺失、假零值、蒙皮/动画或另带缩放的 sidecar 当作真枢轴 |
| 未确认来源、未声明的无标记文件、未知或冲突标记 | 不改文件 | WC3 资产装配给出明确英文不支持诊断；通用底层 glTF 解析仍可读取文件坐标，但不能绕过游戏资产边界 |

- 项目旧写出见 crates/w3-export/src/export/gltf.rs:510-557,599-608；普通和季节入口都经 crates/w3-content/src/gltf.rs:685-740，季节只改变贴图。Debian13 真实模型目录 3264 个文件均有 w3-export generator；不需要强制全量重导。Godot 固定提交的 tools/asset-convert/src/mat4.js:138-141、mdx-gltf.js:32,229-248,374 可证静态几何和单位，不能把通用生成器名认作 WC3 来源。
- 保留 UV、索引/绕序、材质、队伍色、纹理 URI 与既有游戏尺度。旧项目导出按遍历序号写 pivot，缺项会写零；兼容只还原文件中存储的节点 translation，不承诺它对应真正的 MDX PIVT，不能据零值判定有无。新格式按 ObjectId 读原始 PIVT，非法 ID 诊断，缺 PIVT 不写假 translation，真实原点显式保留，树装配的近似摆放原点不是 MDX 枢轴。用不对称三角形、独立法线和非零枢轴分别核对新导出 accessor 原值、查看器根变换、手写旧 glTF 样本（包含旧误配/零值、Godot 零缩放隐藏网格）、新 MDX 稀疏乱序 ObjectId、普通/季节生产入口、静态与动态实例的 0°/90°/非轴向展开；不能只让同一读写器往返抵消双错。新标准场景不再发出没有采样器与通道的空动画占位，不新增动画功能。
- 拒绝强制全量重导、凭几何猜源和新运行时 MPQ/MDX 堆栈（ADR 0001 / ADR 0004）；不改模拟身份（ADR 0002）。

### D3｜B：一次派生冻结命令、绑定身份和工人焦点

- SeatPlan 保留唯一合法槽、冻结 sloc 和预放归属。布局输出每席按序的角色、逻辑键、DefId、落点、朝向及工人焦点，并以 (席位, Sequence) 对应 Spawn；LAN 菜单、CLI 和真实 melee 共用。按 canonical 顺序与已生成实体读回校验，处理已有静态派生段偏移，核对 owner、坐标、朝向及数量；不猜固定 EntityId 或固定每席数量。
- 人族 htow/hpea、兽族 ogre/opeo、不死 unpl/uaco/ugho、暗夜 etol/ewsp；这些是开局选择的逻辑身份，不是数值表或移动白名单。按本机 UnitData 的精确 FourCC/race 校验，再经现有 definition_id 在 FrozenDefinitions.units 验证；拒绝缺项、身份冲突、分类不匹配，不依赖可为空的 UnitRoles、FactionSlot 字典序、首条匹配或人族回退。既有 UnitUI/ModelCatalog 按同一键查真实模型。HUD、闭环角色和模型绑定共享同一关联；食尸鬼是可移动战斗单位，不设为采矿工，不复用侍僧模型。资产缺失按既有诊断，不以占位或族段代表充当验收证据（ADR 0001 / ADR 0004）。
- 本机 UnitBalance 的 isbldg 明确建筑类别；可拔根由 UnitAbilities.abilList 关联 AbilityData.alias 后识别基础能力 code，而不是由速度、族名或单位键猜测。将结果写入已有 FactionUnitRole.is_building/uprootable；缺少真实分类数据需在装配前诊断。真实 EI 中生命之树满足建筑且可拔根、导出速度非零。真实 Melee 冻结装配启用既有 rooted_ancients_block_move；分类和开关有变化时走既有冻结身份哈希，同源路径在创建对局前冻结。不启用该规则的合成夹具保留原行为。R1.1 / R1.2 / R1.4 / R13.6。
- [已核] 有矿时人/兽基地及不死大墓地在 sloc；工人锚点从矿向 sloc 投影再加本族世界 XY 队形，不死食尸鬼另从 sloc 向矿落位；暗夜基地与小精灵分别矿向投影并按各自轴对齐方框约束。无矿时各族南侧布阵，基地留在 sloc。镜头使用该分支的工人锚，不取主城、工人平均值或固定 pad；生成朝向用经典脚本显式值，不继承 sloc.angle。矿变身与碰撞不在范围；只用 C3 的语义与锚，不抄 JASS 或整表。R4.1 / R11.5 / R12.2 / R12.7。
- [取舍] 候选仅为 SeatPlan 判定中立且身份为 ngol 的原摆放点；与 sloc 同一 /64 冻结投影，不用静态实体 cell_center 代替脚本原点。搜索按经典半径平方比较、含边界，等距按冻结 X 再 Y，同点走无矿；有界宽整数定点平方根，乘除后向零舍入，非法坐标或溢出英文报错。不重新缩放、不截整世界格、不挪矿实体。
- 经典几何/朝向数值从用户合法安装本机离线导出的开局参数档读取，沿 defs-dir 的本机目录定位，在新局装配边界校验并量化；不注入 FrozenDefinitions 或录像身份头，不从战斗定义猜值。参数包含搜索半径、四族双分支的投影距离/世界 XY 队形、暗夜两个裁剪范围与开局角。w3-export 增设只读离线提取条目，仅识别经本机复查的经典脚本结构、白名单字面参数和有限整数算术（不执行 JASS）；未知结构、重复、缺项或越界在导出或真实开局前英文失败，不用合成默认。只将原创 schema/解析与合成夹具入库，经典派生档及脚本留本机（ADR 0001 2026-11-29 / ADR 0004）。当前构建的录像只消费已有帧流，不依赖该档；候选新局结果由 canonical 比对。
- 权威层复用已有冻结角色、UnitState.speed 与 rooted_ancients。启用真实规则时，Spawn 按定义创建初始扎根的可拔根建筑（保留其拔根速度）；普通建筑不可响应 Move，不能靠把所有建筑速度抬高后由 UI 遮挡，也不能让普通建筑通过 SetAncientRoot 获得移动能力。右键和 M 消费内核派生的当前可移动性，静态/归属过滤继续生效，拔根后不保留永久开局过滤。真实规则下 SetAncientRoot 只对存活且归属有效的可拔根建筑变更根状态。同帧仍按既有阶段执行：根命令在移动积分之后生效，不撤销同帧先前的合法位移；生效时清既有移动、追加订单及延迟群移成员。后续直接执行及延迟规划提交消费同一权威资格，不以正的 Spawn 参数放行普通建筑。按现有角色和机制边界复用创建/移动入口，不以客户端 EntityId 推算注入帧 0 Gameplay 命令，不新增字段、不改帧 0 消息类型。用真实分类与合成 apply_frame 正反例验证初始扎根、拔根、再次扎根、输入与快照恢复（R1.2 / R1.4 / R13.6）。
- 延迟群移动验红：根命令生效前证明计划仍待提交且含古树；逐帧核对生效时删除古树成员及其活动/追加移动，推进至原可提交帧，余员正常提交。快照恢复后再次拔根不续旧计划。另在内核私有测试构造仅供提交阶段消费的滞留成员，断言当前资格挡住扎根古树。分别绕过取消和提交复核，各自验红；该滞留成员不是合法生产输入。
- 焦点只在首次建立本席时经 opening_focus_pan 换算，center+pan 恢复 target，重复 Welcome/每帧同步/普通恢复不重置。LAN 仍由 relay 封帧，非联网夹具共享布局但不冒充握手。拒绝转动旧五点阵、EI 特判、镜头二次查矿、硬编码建筑白名单或带入 JASS。序号沿用独立段并避开可玩预放和 SetAi，保留稳定帧序、哈希与快照字段集合（ADR 0002 / ADR 0004 / ADR 0005）。

### D3.1｜B：真实小精灵的最小 Additive 路径

- 现存导出可读到 6 个网格、3 个 mode=3 材质；旧烘焙仅保留 Opaque/Mask，导致精确模型绑定失败。不按单位名篡改材质，也不把加法层改为不透明。仅动态单位装配保留 Additive，静态摆放和其余不支持的混合模式不变。
- 复用同一顶点布局、纹理数组、场景投影和实体拾取几何。仅为 Additive 分批复用场景绑定，普通场景后以 SrcAlpha/One 混合，使用原场景深度测试且不写深度；片元保留透明度，不套遮罩阈值。只新增表现层材质分支，不改变 SceneVertex / Globals / VertexInput / VertexBufferLayout ABI 或模拟。
- 参考固定 Warsmash 提交的 FilterMode.java:11-21 与 Layer.java:44-63；只对照混合和深度语义，不复制代码，也不引入粒子、动画或其它材质模式。保留深度测试是本项目的最小范围取舍，不实现上游逐材质关闭深度测试的标志。验证模型展开、深度遮挡及透明加法像素，并在 Debian13 真窗口核对左上暗夜工人位置、点选和框选。

### D3.2｜B：经典单击单选与拖框命中收紧

- [已核] 根因：`crates/w3-render/src/scene.rs:1629-1664` 的 `Scene::entity_screen_boxes` 用 `instance_vertices` 的全部模型顶点投影屏幕包围盒，作为 HUD 标记 / 选中框 / 框选命中的单一真值源；小精灵材质全是 `wc3FilterMode=3`（Additive），烘焙后顶点 `TEX_MODE_ADDITIVE=5`（`crates/w3-render/src/scene.rs:69`），发光四边形把选择包围盒撑大，五只互相重叠。`crates/w3-client/src/input.rs:706-751` 的 `commit_selection`：单击分支在包围盒外再扩 `PICK_RADIUS=24.0`（:120, :732-735）并把所有命中的本席实体插入 selection；框选分支按「包围盒与拖框相交」即选（:736-741）。生命之树本体包围盒很大，与只圈五只的拖框相交，故被误收。Debian13 左上暗夜 EI 真窗口已证实单击一只同时选中邻近实体、拖框能选到五只却把生命之树也选进来（纪要「B 批拾取真窗口证据」）。
- 单击：从命中候选中按实体屏幕选择中心距点击点最近者只选一个，不再额外外扩 `PICK_RADIUS`（未注入 boxes 的回退 box 仍保留 24 像素半径）；不改 `pick_enemy`、右键或命令生成层。框选：候选要求实体选择中心落在拖框矩形内（取代包围盒相交），仍允许拖大框混选建筑；混选后由既有移动资格过滤保证命令生成集合只含可移动单位（现有 unit-orders / wc3-viewport-parity 条款继续成立，R1.4 / R13.6）。
- 不改相机、Z-up 投影、内容区、SceneVertex / Globals / VertexInput / VertexBufferLayout ABI、加法混合 GPU 路径、权威状态 / 哈希 / 快照、模拟、网络与版本；不改 `Scene::entity_screen_boxes` 的顶点流本身（HUD 标记与选中框仍用同一真值源），只收紧输入层的命中判定。ADR 0002：仅操作表现层选中集合的只读派生，固定输入、初始命令、逐帧哈希 / 快照与基线成对比较应不变；不承诺额外平台结果，不新增权威字段或 `SNAPSHOT_VERSION` 字段。ADR 0001：真窗口截图与资产不入库，证据只登记仓库内相对路径与代码锚。
- [取舍] 屏幕中心距离近似 Warsmash 的「射线最近网格」，中心落框近似其「世界碰撞矩形 + 非建筑优先」；不引入射线—三角形相交或 JASS VM，不宣称像素级等同经典。R1.4 / R13.6 按现有口径引用，不扩充矿权规则。涉及确定性代码边界的现有 `tests/determinism.rs` 判据不因本改动放宽。
- 验红要求（`CODEBUDDY.md` §5 形态①/②、config.yaml rules.tasks）：缺陷态（单击多选邻近实体、拖框误收生命之树）分别验红，修复态五只逐只单选与仅五只框选通过；现有交互 / A 批拾取与混选命令回归不退化。对应 tasks 3.2b、3.4 与各 spec 的 `#### Scenario:`。
- 备选：① 改 `entity_screen_boxes` 剔除 Additive 顶点以缩小包围盒——拒绝：会改变 HUD 标记 / 选中框 / 命中共用的单一真值源与顶点流，越出输入层；② 引入射线—三角形相交复刻经典 `rayPickUnit`——拒绝：范围过大，AGPLv3 只读语义边界（ADR 0001）与不复制 Java 代码的硬要求，且需新几何/依赖；③ 在拖框提交时按建筑类别过滤选中集合——拒绝：会改变既有混选语义与命令生成层，既有移动资格过滤已保证命令集合只含可移动单位（unit-orders / wc3-viewport-parity）；④ 仅缩小 `PICK_RADIUS` 或改相机 / 投影——拒绝：不解决「全部命中插入」和「包围盒相交」两个根因，且触碰 A 已批准的视图链。按 SRP / OCP 把命中判定收敛在 `commit_selection` 单点，表现层只读派生不改分层依赖。

### D4｜B：同构建 relay 裁决、录像与恢复

- ClientSession::verify_opening 校验本地 Welcome 配置、单包预算和开局合法性；跨席由 relay handle_ready 比较完整 opening，封帧前再核对席 1 上行 canonical 批与接受的 Ready，摘要也含批字节（crates/w3-net/src/session.rs:245-259、melee.rs:201-219；crates/w3-relay/src/melee.rs:472-504,633-655）。
- 正负例走当前构建的 ClientSession、消息编码和 relay：协议、冻结定义/内容、seed/席位/模式相同，两批均能通过本地预算和合法性校验，仅改变一个开局命令的合法落点。跨席 Ready 不同按两种先后送达都拒绝；另测两份 Ready 相同或只有一份 Ready（人机）但席 1 送另一批。断言英文 opening summary mismatch / opening batch does not match ready summary、Failed、frame=0、CommandLog 为空且未广播帧 0；同批只封一次。真实冻结身份不匹配仍走现有拒绝。现有 crates/w3-relay/src/melee_tests.rs:514-549,648-685 可作接入点。
- 只验当前构建新局：在 w3-app 的 replay.rs 新增生产应用入口 apply_replay，供 LAN 回放装配调用；load_replay 保持格式解码。目标 RtsMatch 由对局冻结定义与 MatchConfig 独立初始化，不从录像头取种子。apply_replay 比较 definitions().content_hash()、config().content_hash 和 config().seed，不符时返回对应身份错误，零次调用 w3_net::apply_frame。匹配时只消费实际已录帧流，允许调用方逐帧核对哈希、快照及首差异；不读开局参数或重造帧 0。双真人、人机正例和三个合法格式异源负例走同一入口。断线补帧单独走 ClientSession；不采集、迁移或混跑旧构建（R12.4 / ADR 0002 / ADR 0005）。

### D5｜逐键迁移，不靠归档顺序消除冲突

| 条文来源与 Requirement 键 | 新 change 的合并动作 |
|---|---|
| 主 3d-rendering：静态模型逐帧节点 billboard 呈现；逐帧 billboard 的表现层只读与确定性边界 | 原键 MODIFIED：保留逐帧节点/父级逆旋转、相机变化验红、只读与资产隔离；A 仅迁 scene.wgsl 的世界空间向量；B 的 Additive 分支单列于 D3.1，保持 SceneVertex / Globals / VertexInput / VertexBufferLayout ABI。第三条「逐帧 billboard 反向验证与人工验收边界」保留。 |
| 在途 align-opening-camera-focus-frame：开局焦点绝对坐标与相机相对平移同源换算 | 该键尚不在主 spec，本 change 用同名 ADDED 接管；保留 focus−center、验红及人工边界，换掉 sloc+pad 来源。 |
| 在途 converge-classic-camera-and-facing：朝向单源与 Z-up→Y-up 符号裁决 | 同名 ADDED 接管；旧标题只作身份键，正文替换成绕 +Z、无单位 yaw 补偿，保留同源、反向验证、只读及人工边界。 |
| 同一在途 converge 的 wc3-viewport-parity：经典相机真值取证口径；内容区视口比例与 aspect 同源；真窗口与夹具单套 yaw 口径 | 同名 ADDED 逐键接管；保留具名相机参数和六档证据、内容区和不以眼距补偿、单一相机 yaw 与待核边界。 |
| 在途 rewrite-presentation-architecture：常驻实例与节点层的场景组织；常驻组织的表现层只读与确定性边界；常驻组织反向验证、离屏 A-B 与人工验收边界 | 三键独立，保留常驻、dirty 和验收。旧 change 的顶点 ABI 待裁决只约束它自己的改动，不覆盖本 change 只迁世界向量、保持 ABI 的结论；分别演练两种合并顺序。 |
| 主 lan-playable-window：开局冻结命令夹具、冻结身份、本席视图、槽位、主城开局与回放 | 六个现有同名键 MODIFIED，保留合法两槽、归属、预算、封帧、回放和未验边界；替换固定阵容/偏移/焦点，补显式跨席裁决与当前构建的录像边界，版本正文按现行编码。无关 lockstep-networking delta 不动。 |

| 主 runtime-entity-orders、unit-orders、night-elf-faction、command-hotkeys 的移动过滤、根态及键位 | 现有同名键 MODIFIED；原速度断言限于合成夹具，真实 Melee 用定义驱动的当前权威资格。unit-orders 的人、兽专项和两条旧快照基线同键迁移为合成用例；只读资格不新增权威字段。dual-faction 等整数段合成夹具维持原约定，不当真实数据标准。 |

- 本 change 接管后，旧焦点及旧朝向 change 只能在各自人工项有独立结论并经用户同意后无规格合并归档（--skip-specs）；待验仍在途。不得原样归档覆盖新主规格，不动旧锁定指纹，不代勾。开工和归档前核对键存在性：若旧键已进主规格，停下将本 change 对应 ADDED 改为 MODIFIED，回查四件套并由人重审，再合并。只在 Debian13 临时规格树预演；除非获准，不实际归档任何 change。

## Risks / Trade-offs

- [Risk] 只修视图会使画面方向正确、工人仍越过基地另一侧；A/B 分批基线和两个独立缺陷态分别验红。
- [Risk] Z-up 对几何消费者影响广；审查必须走完整调用链，覆盖 terrain/markers/model/billboard/水/法线/拾取/旋转/视口以及真窗口。只保留共享视图投影和输入资产适配，不做长期开关或双手性运行。
- [Risk] 暗夜参考图包含原版模型/缠绕外观与 HUD；同族真实截图验位置和可选性，视觉差异与未验证项单列。若参考图实测几何不匹配，先比较坐标、实际初始焦点、群组、屏幕点和相机高度，不直接调参数。
- [Risk] 有在途规格仍写旧焦点来源和 Y-up 符号候选；本 change 只保留旧焦点换算接缝和共享投影规则，不延续固定 pad 或反手性实现。按 D5 逐键接管并在临时树验证合并效果，不私改对方批准文本或指纹。
- [Risk] Additive 发光四边形把小精灵选择包围盒撑大，单击「全部命中插入」与拖框「包围盒相交」会多选邻近实体或误收生命之树。D3.2 只收紧输入层命中判定、不改顶点流真值源；以缺陷态 / 修复态验红和真窗口逐只点选、仅五只框选证据收口，仍不代签人工验收（5.1）。

## Migration Plan

1. 规格门（人工批准）。不采集旧开发版实录。A 建立同图同位前后判据，迁移完整表现链和资产边界；以 A 的相同帧 0、哈希/快照、CPU 反向验证和真窗口地标对照收口。
2. B 从本机证据落定冻结开局派生；接真实入口，验证规则、四族布阵、同构建不一致 Ready、双端重放和同族真窗口。保留用户人工验收复选框。
3. 规则/知识库按实际实现刷新；经代码门后纯文件同步回 Windows 本地提交，由用户 push。回滚逆序：B 回退同时撤销真实定义取值与新布局，不迁移录像；A 回退要一起恢复资产读取和呈现链，实施自测保留旧本机导出用于验证。

## Open Questions

- [待核] 基准画面非像素级验收；原版碰撞/寻路挤位、动画、矿模型形态与 HUD 差异依据真窗口单列。不能把现有 `EntangleGoldMine` 同名行为当作经典开局已实现，必要时列独立后续。
- [待核 / 待批准] R1.4 / R13.6 的现行文字把合成速度分层写成通用实现，与真实正速度的扎根模型不符。批准后按规则 §14 订正这一实现口径，不改「扎根不可移动、拔根可移动」的玩法。
- 项目取舍为 D3 的等距、量化同点和范围边界处理，随本轮规格门确认。没有把该取舍写成经典已核事实。

## 参考项目对照

- **WarsmashModEngine（T4/T5，AGPLv3）**：固定提交 `f9e0aeed4be372d6016519d0e97b384aa873f374`（`docs/references/UPSTREAM.md:14`），下列路径均相对其 `core/src/com/etheller/warsmash/`：`viewer5/handlers/w3x/camera/CameraManager.java:47`、`viewer5/handlers/w3x/camera/GameCameraManager.java:95-123`、`viewer5/handlers/w3x/rendersim/RenderUnit.java:394-405`、`util/WarsmashConstants.java:60`。只借 Z-up、实例绕 +Z 与地图脚本装载/本地镜头分层；不复制代码、不引 Java/LibGDX/JASS VM。同一提交的 viewer5/handlers/mdx/FilterMode.java:11-21 和 Layer.java:44-63,135-147 另证加法混合与深度状态分离，供 D3.1 对照。固定提交只证明装载链，不能直接证明经典 `MeleeStartingUnits*`；后者独立证据来自本机合法 1.27a 和 EI（纪要 C3）。
- **WarsmashModEngine 拾取对照（T4/T5，AGPLv3，仅借鉴语义；供 D3.2 对照）**：同一固定提交 `f9e0aeed4be372d6016519d0e97b384aa873f374`，路径相对 `core/src/com/etheller/warsmash/`：`viewer5/handlers/w3x/War3MapViewer.java:1557-1606` 的 `rayPickUnit` 用射线—网格相交返回单一最近实体；`viewer5/handlers/w3x/ui/MeleeUI.java:4591-4604` 拖框提交时优先只保留本席非建筑单位、`:4673-4686` 的 `processClickSelect` 单击只加一个。借鉴：单击单选、拖框非建筑优先、射线最近的语义取舍；不借鉴：Java 射线—三角形相交实现、LibGDX 网格/相机管线、JASS VM、任何代码复制或新依赖——AGPLv3 只作语义对照，组合有条件且未经 ADR 0001 复核不得引入其代码（矩阵 T4/T5 `/` `docs/references/UPSTREAM.md:109-110`）。本项目取舍：屏幕中心距离近似「射线最近网格」、选择中心落框近似「世界碰撞矩形 + 非建筑优先」，不宣称像素级等同经典；无参考缺口需回人拍板，用户 2026-12-17 已批准最小修复方案与实窗复测（纪要「规格门」）。
- **godot_warcraft3（T3/T5，MIT）**：固定提交 `18b7a70`，`tools/asset-convert/src/mat4.js:138-141、tools/asset-convert/src/mdx-gltf.js:32,229-248,374` 与 `docs/design/game/ROADMAP.md` §0 / §2-C；借源数据与宿主格式分层及开局装配、呈现分离，不借 Godot 轴/缩放数值、原创三族、浮点排序或默认队形，不复制代码或导入依赖。
- **rts_kernel_cs（T2，MIT）**：固定提交 edb8790，docs/MOVEMENT.md:73-81。只参考延期计划提交时重查资格和移除单成员不取消其他成员；不采用 C# 实现、double、工作预算或落点算法，沿用本项目定点与帧阶段（ADR 0002）。
- **vera20k（T1/T6，只核边界）**：固定提交 `305ea3a75`，`docs/Networking.md:108-122`；借鉴单一已认可开局与单一命令流的验证原则，不借线格式/实现、未引入代码，不触 Section 7。T7 非通用网络/架构迁移，`ConcordRTS` 不作 WC3 事实来源（`docs/references/UPSTREAM.md:106-115`）。

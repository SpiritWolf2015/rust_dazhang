//! FDF 布局投影：表现层只读派生（M8 / R13.7 / 设计 D2）。
//!
//! 自研最小 FDF 文法子集，语义借鉴 `WarsmashModEngine`（AGPLv3）`fdfparser/`
//! 的四类帧（`Frame` / `String` / `Texture` / `Layer`）、9 个 `FRAMEPOINT_*`、
//! `SetPoint` / `Anchor` / `Font` / `INHERITS` / `WITHCHILDREN`、0.8×0.6
//! 归一化 4:3 空间与 TOC 逐行装载 → 模板名 inflate。**只借设计语义、不复制
//! 任何代码**、不引入 Java / LibGDX / ANTLR 依赖（`UPSTREAM.md` 矩阵 T4 / T5）。
//!
//! 硬边界：本模块只产出纯整数、稳定序的只读矩形与皮肤槽位映射，
//! MUST NOT 进权威状态、FNV-1a 状态哈希、由 `SNAPSHOT_VERSION`（当前 24）
//! 定义的快照或 `first_difference()`；不引入 `f64` 权威坐标、`HashMap`
//! 迭代顺序、墙钟或渲染帧率（ADR 0002 / ADR 0004）。字段语义 / 锚点数值属
//! `[待核]` 制度性真值，不冻结进权威定义、不冒充原版真值；缺源 / 非法格式
//! 一律显式降级、不静默伪造布局（设计 D5）。

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

use crate::real_map::HUD_SKIN_SLOTS;

/// 归一化布局空间的合成整数刻度（1.0 = `NORM_UNITS`）。
///
/// 只作表现层投影的分辨率无关刻度，不是 FDF 字段真值；具体坐标 / 尺寸
/// 真值 `[待核]`，须由人工 / VM 用本机合法导出数据或原版客户端核对消除。
pub const NORM_UNITS: i32 = 1_000_000;
/// 归一化空间宽度（0.8×0.6 的 4:3 结构语义对照，非原版真值）。
pub const NORM_WIDTH: i32 = 800_000;
/// 归一化空间高度（0.8×0.6 的 4:3 结构语义对照，非原版真值）。
pub const NORM_HEIGHT: i32 = 600_000;

/// 四类帧（Warsmash `FDF.g4` 语义对照，非代码复制）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FdfFrameClass {
    Frame,
    String,
    Texture,
    Layer,
}

/// 9 个帧锚点（`FRAMEPOINT_*` 语义对照）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FramePoint {
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

impl FramePoint {
    pub const ALL: [Self; 9] = [
        Self::TopLeft,
        Self::Top,
        Self::TopRight,
        Self::Left,
        Self::Center,
        Self::Right,
        Self::BottomLeft,
        Self::Bottom,
        Self::BottomRight,
    ];

    /// 解析锚点名；兼容 `FRAMEPOINT_` 前缀与大小写。
    pub fn parse(text: &str) -> Option<Self> {
        let upper = text.to_ascii_uppercase();
        match upper.trim_start_matches("FRAMEPOINT_") {
            "TOPLEFT" => Some(Self::TopLeft),
            "TOP" => Some(Self::Top),
            "TOPRIGHT" => Some(Self::TopRight),
            "LEFT" => Some(Self::Left),
            "CENTER" => Some(Self::Center),
            "RIGHT" => Some(Self::Right),
            "BOTTOMLEFT" => Some(Self::BottomLeft),
            "BOTTOM" => Some(Self::Bottom),
            "BOTTOMRIGHT" => Some(Self::BottomRight),
            _ => None,
        }
    }

    /// 锚点在矩形内的比例（单位 `NORM_UNITS`，纯整数）。
    pub fn rect_fraction(self) -> (i32, i32) {
        let half = NORM_UNITS / 2;
        match self {
            Self::TopLeft => (0, 0),
            Self::Top => (half, 0),
            Self::TopRight => (NORM_UNITS, 0),
            Self::Left => (0, half),
            Self::Center => (half, half),
            Self::Right => (NORM_UNITS, half),
            Self::BottomLeft => (0, NORM_UNITS),
            Self::Bottom => (half, NORM_UNITS),
            Self::BottomRight => (NORM_UNITS, NORM_UNITS),
        }
    }
}

/// 归一化整数矩形（分辨率无关，屏幕换算由 [`FdfRect::project`] 完成）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FdfRect {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

impl FdfRect {
    /// 以某个基准点 + 锚点比例展开尺寸（纯 `i64` 中间量，无浮点）。
    pub fn from_anchor(base: (i32, i32), size: (i32, i32), anchor: FramePoint) -> Self {
        let (fx, fy) = anchor.rect_fraction();
        let x0 = i64::from(base.0) - i64::from(size.0) * i64::from(fx) / i64::from(NORM_UNITS);
        let y0 = i64::from(base.1) - i64::from(size.1) * i64::from(fy) / i64::from(NORM_UNITS);
        let x1 = x0 + i64::from(size.0);
        let y1 = y0 + i64::from(size.1);
        Self {
            x0: clamp_i32(x0),
            y0: clamp_i32(y0),
            x1: clamp_i32(x1),
            y1: clamp_i32(y1),
        }
    }

    /// 取矩形上的某个 9 点锚位置（纯整数）。
    pub fn point(self, point: FramePoint) -> (i32, i32) {
        let (fx, fy) = point.rect_fraction();
        let x = i64::from(self.x0)
            + (i64::from(self.x1) - i64::from(self.x0)) * i64::from(fx) / i64::from(NORM_UNITS);
        let y = i64::from(self.y0)
            + (i64::from(self.y1) - i64::from(self.y0)) * i64::from(fy) / i64::from(NORM_UNITS);
        (clamp_i32(x), clamp_i32(y))
    }

    /// 归一化空间到任意视口的整数投影；分辨率无关且不进权威状态。
    pub fn project(self, width: u32, height: u32) -> Self {
        let sx =
            |value: i32| clamp_i32(i64::from(value) * i64::from(width) / i64::from(NORM_WIDTH));
        let sy =
            |value: i32| clamp_i32(i64::from(value) * i64::from(height) / i64::from(NORM_HEIGHT));
        Self {
            x0: sx(self.x0),
            y0: sy(self.y0),
            x1: sx(self.x1),
            y1: sy(self.y1),
        }
    }
}

fn clamp_i32(value: i64) -> i32 {
    value.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

/// 解析后的只读帧节点（全部为表现层 owned 数据）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FdfFrame {
    pub name: String,
    pub class: FdfFrameClass,
    pub rect: FdfRect,
    pub anchor: FramePoint,
    pub inherits: Option<String>,
    pub with_children: bool,
    pub font: Option<String>,
    /// `SetPoint` 的目标父帧名。
    pub parent: Option<String>,
    pub parent_point: FramePoint,
    pub offset: (i32, i32),
    pub size: (i32, i32),
}

/// 皮肤槽位映射：FDF 帧 → 既有 [`HUD_SKIN_SLOTS`] 槽名（稳定序）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FdfSkinSlot {
    pub frame: String,
    pub slot: &'static str,
    pub rect: FdfRect,
}

/// 布局降级原因（显式记录，不冒充数据齐全）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FdfFallback {
    None,
    ProceduralSkin(&'static str),
}

/// 只读布局投影；`fallback` 非 `None` 时 `frames` / `slots` 为空，不伪造。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FdfLayout {
    frames: Vec<FdfFrame>,
    slots: Vec<FdfSkinSlot>,
    fallback: FdfFallback,
}

impl FdfLayout {
    /// 缺源 / 非法格式下的中性回落：空投影 + 显式原因。
    pub fn degraded(reason: &'static str) -> Self {
        Self {
            frames: Vec::new(),
            slots: Vec::new(),
            fallback: FdfFallback::ProceduralSkin(reason),
        }
    }

    pub fn frames(&self) -> &[FdfFrame] {
        &self.frames
    }

    pub fn slots(&self) -> &[FdfSkinSlot] {
        &self.slots
    }

    pub fn fallback(&self) -> FdfFallback {
        self.fallback
    }

    pub fn is_degraded(&self) -> bool {
        self.fallback != FdfFallback::None
    }

    /// 按名字只读查矩形（表现层查表，不改投影）。
    pub fn rect_for(&self, frame: &str) -> Option<FdfRect> {
        self.frames
            .iter()
            .find(|node| node.name == frame)
            .map(|node| node.rect)
    }
}

/// 一份合成 / 本机导出的 FDF 源文本（相对名用作稳定序键，不含绝对路径）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FdfSource {
    pub name: String,
    pub text: String,
    pub is_toc: bool,
}

/// 解析错误（错误文本英文，结构化 `key=value`）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FdfError {
    EmptySource { source: String },
    TruncatedSource { source: String, frame: String },
    UnknownField { source: String, field: String },
    InvalidNumber { source: String, token: String },
    UnknownFramePoint { source: String, token: String },
    MissingTemplate { source: String, template: String },
    InheritanceCycle { frame: String },
    DuplicateFrame { frame: String },
    DecodeFailed { source: String },
    SourceIo { source: String },
}

impl FdfError {
    /// 英文降级原因键，供 `log` 的 `reason=` 使用（不含中文 / 绝对路径）。
    pub fn reason_key(&self) -> &'static str {
        match self {
            Self::EmptySource { .. } => "missing_fdf_source",
            Self::TruncatedSource { .. } => "truncated_source",
            Self::UnknownField { .. } => "unknown_field",
            Self::InvalidNumber { .. } => "invalid_number",
            Self::UnknownFramePoint { .. } => "unknown_frame_point",
            Self::MissingTemplate { .. } => "missing_template",
            Self::InheritanceCycle { .. } => "inheritance_cycle",
            Self::DuplicateFrame { .. } => "duplicate_frame",
            Self::DecodeFailed { .. } => "decode_failed",
            Self::SourceIo { .. } => "source_io_failed",
        }
    }
}

impl fmt::Display for FdfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "fdf layout rejected: reason={}", self.reason_key())
    }
}

impl std::error::Error for FdfError {}

/// 纯函数：从一组稳定序源文本解析布局投影（无文件 IO / 墙钟 / 浮点）。
pub fn parse_sources(sources: &[FdfSource]) -> Result<FdfLayout, FdfError> {
    if sources.is_empty() {
        return Err(FdfError::EmptySource {
            source: "none".into(),
        });
    }
    let mut ordered: Vec<&FdfSource> = sources.iter().collect();
    ordered.sort_by(|a, b| a.name.cmp(&b.name));
    let order = toc_order(&ordered)?;
    let mut raw: BTreeMap<String, RawFrame> = BTreeMap::new();
    for index in order {
        let source = ordered[index];
        if source.is_toc {
            continue;
        }
        for (name, frame) in parse_source(source)? {
            if raw.insert(name.clone(), frame).is_some() {
                return Err(FdfError::DuplicateFrame { frame: name });
            }
        }
    }
    if raw.is_empty() {
        return Err(FdfError::EmptySource {
            source: ordered[0].name.clone(),
        });
    }
    // 继承链：先按名字稳定序检查环，再逐字段用模板值补齐（不静默伪造）。
    let mut visiting = BTreeSet::new();
    for name in raw.keys() {
        check_inheritance(name, &raw, &mut visiting)?;
    }
    let mut frames: Vec<FdfFrame> = raw
        .iter()
        .map(|(name, node)| inflate_frame(name, node, &raw))
        .collect();
    // 9 点锚 + 相对 SetPoint 的两轮整数解算：顺序由 BTreeMap 固定。
    for frame in &mut frames {
        frame.rect = FdfRect::from_anchor(frame.offset, frame.size, frame.anchor);
    }
    let rects: BTreeMap<String, FdfRect> = frames
        .iter()
        .map(|frame| (frame.name.clone(), frame.rect))
        .collect();
    for frame in &mut frames {
        if let Some(parent) = &frame.parent {
            if let Some(rect) = rects.get(parent) {
                let base = rect.point(frame.parent_point);
                let base = (base.0 + frame.offset.0, base.1 + frame.offset.1);
                frame.rect = FdfRect::from_anchor(base, frame.size, frame.anchor);
            }
        }
    }
    // 皮肤槽位：只认与既有槽名精确匹配的 Texture 帧，按帧名稳定序。
    let slot_names: BTreeSet<&'static str> = HUD_SKIN_SLOTS.iter().map(|(slot, _)| *slot).collect();
    let slots: Vec<FdfSkinSlot> = frames
        .iter()
        .filter(|frame| {
            frame.class == FdfFrameClass::Texture && slot_names.contains(frame.name.as_str())
        })
        .filter_map(|frame| {
            let slot = HUD_SKIN_SLOTS
                .iter()
                .find(|(slot, _)| *slot == frame.name)
                .map(|(slot, _)| *slot)?;
            Some(FdfSkinSlot {
                frame: frame.name.clone(),
                slot,
                rect: frame.rect,
            })
        })
        .collect();
    Ok(FdfLayout {
        frames,
        slots,
        fallback: FdfFallback::None,
    })
}

/// TOC 逐行装载顺序 → 模板名 inflate；未列出的源按名字稳定序追加。
fn toc_order(sources: &[&FdfSource]) -> Result<Vec<usize>, FdfError> {
    let mut order = Vec::new();
    let mut used = BTreeSet::new();
    for source in sources.iter().filter(|source| source.is_toc) {
        for line in source.text.lines() {
            let template = line.trim().trim_matches('"').replace('\\', "/");
            if template.is_empty() || template.starts_with("//") || template.starts_with('#') {
                continue;
            }
            let stem = template.rsplit('/').next().unwrap_or(&template);
            let Some(index) = sources.iter().position(|candidate| {
                !candidate.is_toc && candidate.name.rsplit('/').next() == Some(stem)
            }) else {
                return Err(FdfError::MissingTemplate {
                    source: source.name.clone(),
                    template: stem.into(),
                });
            };
            if used.insert(index) {
                order.push(index);
            }
        }
    }
    for index in 0..sources.len() {
        if !sources[index].is_toc && used.insert(index) {
            order.push(index);
        }
    }
    Ok(order)
}

/// 解析期帧草稿（字段可选，继承 / 锚点在第二阶段解算）。
#[derive(Clone)]
struct RawFrame {
    class: FdfFrameClass,
    size: Option<(i32, i32)>,
    anchor: Option<FramePoint>,
    font: Option<String>,
    inherits: Option<String>,
    with_children: bool,
    parent: Option<String>,
    parent_point: Option<FramePoint>,
    offset: Option<(i32, i32)>,
    width: Option<i32>,
    height: Option<i32>,
}

impl RawFrame {
    fn new(class: FdfFrameClass) -> Self {
        Self {
            class,
            size: None,
            anchor: None,
            font: None,
            inherits: None,
            with_children: false,
            parent: None,
            parent_point: None,
            offset: None,
            width: None,
            height: None,
        }
    }
}

/// 逐行状态机解析一份源文本；未知字段 / 截断一律显式报错。
fn parse_source(source: &FdfSource) -> Result<BTreeMap<String, RawFrame>, FdfError> {
    let mut frames: BTreeMap<String, RawFrame> = BTreeMap::new();
    let mut current: Option<(String, RawFrame)> = None;
    for (lineno, line) in source.text.lines().enumerate() {
        let body = line.split("//").next().unwrap_or("").trim();
        if body.is_empty() {
            continue;
        }
        let tokens = tokenize(body);
        if tokens.is_empty() {
            continue;
        }
        match current.take() {
            None => {
                let Some(class) = frame_class(&tokens[0]) else {
                    return Err(FdfError::UnknownField {
                        source: source.name.clone(),
                        field: tokens[0].clone(),
                    });
                };
                let (name, inherits, with_children) = parse_header(&tokens, class, lineno, source)?;
                if !body.contains('{') {
                    return Err(FdfError::TruncatedSource {
                        source: source.name.clone(),
                        frame: name,
                    });
                }
                let mut node = RawFrame::new(class);
                node.inherits = inherits;
                node.with_children = with_children;
                current = Some((name, node));
            }
            Some((name, mut node)) => {
                if tokens[0] == "}" {
                    if frames.insert(name.clone(), node).is_some() {
                        return Err(FdfError::DuplicateFrame { frame: name });
                    }
                    continue;
                }
                apply_field(&mut node, &tokens, source)?;
                current = Some((name, node));
            }
        }
    }
    if let Some((name, _)) = current {
        return Err(FdfError::TruncatedSource {
            source: source.name.clone(),
            frame: name,
        });
    }
    Ok(frames)
}

fn frame_class(token: &str) -> Option<FdfFrameClass> {
    match token.to_ascii_uppercase().as_str() {
        "FRAME" => Some(FdfFrameClass::Frame),
        "STRING" => Some(FdfFrameClass::String),
        "TEXTURE" => Some(FdfFrameClass::Texture),
        "LAYER" => Some(FdfFrameClass::Layer),
        _ => None,
    }
}

/// 帧头：`Frame "FRAME" "Name" INHERITS "Base" WITHCHILDREN {` 等形态。
fn parse_header(
    tokens: &[String],
    class: FdfFrameClass,
    lineno: usize,
    source: &FdfSource,
) -> Result<(String, Option<String>, bool), FdfError> {
    let mut names = Vec::new();
    let mut inherits = None;
    let mut with_children = false;
    let mut index = 1;
    while index < tokens.len() {
        let token = &tokens[index];
        if token == "{" {
            break;
        }
        if token.eq_ignore_ascii_case("INHERITS") {
            inherits = tokens.get(index + 1).cloned();
            index += 2;
            continue;
        }
        if token.eq_ignore_ascii_case("WITHCHILDREN") {
            with_children = true;
            index += 1;
            continue;
        }
        names.push(token.clone());
        index += 1;
    }
    // `Frame` 首字段是类型标签，其余三类首字段即帧名；`Layer` 可只给层名。
    let name = match class {
        FdfFrameClass::Frame => names.get(1).cloned(),
        _ => names.first().cloned(),
    }
    .filter(|name| !name.is_empty())
    .unwrap_or_else(|| format!("{}_{}", class_key(class), lineno + 1));
    if inherits.is_none()
        && tokens
            .iter()
            .any(|token| token.eq_ignore_ascii_case("INHERITS"))
    {
        return Err(FdfError::TruncatedSource {
            source: source.name.clone(),
            frame: name,
        });
    }
    Ok((name, inherits, with_children))
}

fn class_key(class: FdfFrameClass) -> &'static str {
    match class {
        FdfFrameClass::Frame => "frame",
        FdfFrameClass::String => "string",
        FdfFrameClass::Texture => "texture",
        FdfFrameClass::Layer => "layer",
    }
}

/// 帧内字段；只识别自研最小子集，未知字段显式拒绝。
fn apply_field(node: &mut RawFrame, tokens: &[String], source: &FdfSource) -> Result<(), FdfError> {
    let field = tokens[0].to_ascii_uppercase();
    let arg = |position: usize| -> Result<String, FdfError> {
        tokens
            .get(position)
            .cloned()
            .ok_or_else(|| FdfError::TruncatedSource {
                source: source.name.clone(),
                frame: field.clone(),
            })
    };
    match field.as_str() {
        "WIDTH" => node.width = Some(normalized(&arg(1)?, source)?),
        "HEIGHT" => node.height = Some(normalized(&arg(1)?, source)?),
        "ANCHOR" => {
            let token = arg(1)?;
            node.anchor = Some(frame_point(&token, source)?);
        }
        "FONT" => node.font = Some(arg(1)?),
        "FILE" | "DECORATEFILENAMES" | "BACKDROP" => {}
        "SETPOINT" => {
            // SetPoint 的自身锚点、目标帧、目标帧锚点与相对偏移。
            node.anchor = Some(frame_point(&arg(1)?, source)?);
            node.parent = Some(arg(2)?);
            node.parent_point = Some(frame_point(&arg(3)?, source)?);
            node.offset = Some((normalized(&arg(4)?, source)?, normalized(&arg(5)?, source)?));
        }
        _ => {
            return Err(FdfError::UnknownField {
                source: source.name.clone(),
                field: tokens[0].clone(),
            });
        }
    }
    if let (Some(width), Some(height)) = (node.width, node.height) {
        node.size = Some((width, height));
    }
    Ok(())
}

fn frame_point(token: &str, source: &FdfSource) -> Result<FramePoint, FdfError> {
    FramePoint::parse(token).ok_or_else(|| FdfError::UnknownFramePoint {
        source: source.name.clone(),
        token: token.into(),
    })
}

/// 十进制小数 → 归一化整数刻度（纯整数字符串解析，不使用 `f64`）。
fn normalized(token: &str, source: &FdfSource) -> Result<i32, FdfError> {
    let invalid = || FdfError::InvalidNumber {
        source: source.name.clone(),
        token: token.into(),
    };
    let (negative, body) = match token.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, token.strip_prefix('+').unwrap_or(token)),
    };
    let (integer, fraction) = body.split_once('.').unwrap_or((body, ""));
    if integer.is_empty() || fraction.len() > 6 {
        return Err(invalid());
    }
    let mut padded = fraction.to_owned();
    while padded.len() < 6 {
        padded.push('0');
    }
    let whole: i64 = integer.parse().map_err(|_| invalid())?;
    let frac: i64 = padded.parse().map_err(|_| invalid())?;
    let mut value = whole
        .checked_mul(i64::from(NORM_UNITS))
        .ok_or_else(|| invalid())?
        .checked_add(frac)
        .ok_or_else(|| invalid())?;
    if negative {
        value = -value;
    }
    Ok(clamp_i32(value))
}

/// 引号 / 花括号 / 逗号分词（逗号只作分隔，不进 token）。
fn tokenize(line: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    for ch in line.chars() {
        match ch {
            '"' => {
                quoted = !quoted;
                if !quoted && !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            '{' | '}' if !quoted => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
                tokens.push(ch.to_string());
            }
            ',' | ' ' | '\t' if !quoted => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(ch),
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

/// 继承链环检测（名字稳定序 DFS，无递归墙钟 / 无 HashMap）。
fn check_inheritance(
    name: &str,
    raw: &BTreeMap<String, RawFrame>,
    visiting: &mut BTreeSet<String>,
) -> Result<(), FdfError> {
    if !visiting.insert(name.to_owned()) {
        return Err(FdfError::InheritanceCycle { frame: name.into() });
    }
    if let Some(parent) = raw.get(name).and_then(|node| node.inherits.as_ref()) {
        if raw.contains_key(parent) {
            check_inheritance(parent, raw, visiting)?;
        }
    }
    visiting.remove(name);
    Ok(())
}

/// 用模板字段补齐子帧；`WITHCHILDREN` 继承父帧的相对锚点关系。
fn inflate_frame(name: &str, node: &RawFrame, raw: &BTreeMap<String, RawFrame>) -> FdfFrame {
    let inherited = node
        .inherits
        .as_ref()
        .and_then(|parent| raw.get(parent))
        .cloned()
        .map(|parent| RawFrame {
            class: node.class,
            ..parent
        });
    let merged = inherited.unwrap_or_else(|| RawFrame::new(node.class));
    let with_children = node.with_children;
    FdfFrame {
        name: name.into(),
        class: node.class,
        rect: FdfRect {
            x0: 0,
            y0: 0,
            x1: 0,
            y1: 0,
        },
        anchor: node.anchor.unwrap_or(FramePoint::Center),
        inherits: node.inherits.clone(),
        with_children,
        font: node.font.clone().or(merged.font),
        parent: if with_children {
            node.parent.clone().or(merged.parent)
        } else {
            node.parent.clone()
        },
        parent_point: node.parent_point.unwrap_or(FramePoint::Center),
        offset: node.offset.or(merged.offset).unwrap_or((0, 0)),
        size: node.size.or(merged.size).unwrap_or((0, 0)),
    }
}

/// 按稳定序（相对名）读取本机 FDF / TOC 明文；不入库、不写磁盘。
pub fn load_sources(dir: &Path) -> Result<Vec<FdfSource>, FdfError> {
    let mut found: BTreeMap<String, PathBuf> = BTreeMap::new();
    collect_sources(dir, dir, 0, &mut found)?;
    if found.is_empty() {
        return Err(FdfError::EmptySource {
            source: "directory".into(),
        });
    }
    let mut sources = Vec::new();
    for (name, path) in found {
        let bytes = std::fs::read(&path).map_err(|_| FdfError::SourceIo {
            source: name.clone(),
        })?;
        let text = String::from_utf8(bytes).map_err(|_| FdfError::DecodeFailed {
            source: name.clone(),
        })?;
        sources.push(FdfSource {
            is_toc: name.to_ascii_lowercase().ends_with(".toc"),
            name,
            text,
        });
    }
    Ok(sources)
}

/// 限定深度的目录枚举，目录项先按名字排序保证稳定序。
fn collect_sources(
    root: &Path,
    dir: &Path,
    depth: u32,
    found: &mut BTreeMap<String, PathBuf>,
) -> Result<(), FdfError> {
    if depth > 4 {
        return Ok(());
    }
    let entries = std::fs::read_dir(dir).map_err(|_| FdfError::SourceIo {
        source: "<directory>".into(),
    })?;
    let mut items: BTreeMap<String, PathBuf> = BTreeMap::new();
    for entry in entries {
        let entry = entry.map_err(|_| FdfError::SourceIo {
            source: "<entry>".into(),
        })?;
        items.insert(
            entry.file_name().to_string_lossy().into_owned(),
            entry.path(),
        );
    }
    for (_, path) in items {
        let relative = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if path.is_dir() {
            collect_sources(root, &path, depth + 1, found)?;
        } else if relative.to_ascii_lowercase().ends_with(".fdf")
            || relative.to_ascii_lowercase().ends_with(".toc")
        {
            found.insert(relative, path);
        }
    }
    Ok(())
}

/// 从可选本机目录装配布局；缺源 / 非法格式以英文日志显式降级。
pub fn load_layout(dir: Option<&Path>) -> FdfLayout {
    let Some(dir) = dir else {
        log::warn!(
            target: "w3_client",
            "fdf layout unavailable: reason=missing_config_key key=fdf_dir scope=presentation_only fallback=procedural_skin"
        );
        return FdfLayout::degraded("missing_config_key");
    };
    let sources = match load_sources(dir) {
        Ok(sources) => sources,
        Err(error) => {
            log::warn!(
                target: "w3_client",
                "fdf layout unavailable: reason={} scope=presentation_only fallback=procedural_skin",
                error.reason_key()
            );
            return FdfLayout::degraded(error.reason_key());
        }
    };
    match parse_sources(&sources) {
        Ok(layout) => {
            log::info!(
                target: "w3_client",
                "fdf layout loaded: frames={} slots={} scope=presentation_only",
                layout.frames().len(),
                layout.slots().len()
            );
            layout
        }
        Err(error) => {
            log::warn!(
                target: "w3_client",
                "fdf layout rejected: reason={} scope=presentation_only fallback=procedural_skin",
                error.reason_key()
            );
            FdfLayout::degraded(error.reason_key())
        }
    }
}

#[cfg(test)]
#[path = "fdf_layout_tests.rs"]
mod fdf_layout_tests;

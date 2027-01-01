//! AI 难度冻结输入的构造与只读访问（`gameplay` 子模块，外置以守单文件代码预算）。
//!
//! 本模块是 `gameplay` 的子模块，可访问 [`FrozenDefinitions`] 的私有字段；
//! 只做定义层内容身份，不触碰每帧权威运行态（ADR 0002 / ADR 0004 / R12.7）。

use crate::ai_difficulty_rules::AiDifficulty;
use crate::gameplay::FrozenDefinitions;

impl FrozenDefinitions {
    /// 纯新增构造路径：注入开局冻结的近战 AI 难度，重算内容哈希（R12.7）。
    ///
    /// 既有四参数 [`FrozenDefinitions::new`] 签名不变；不调用本 builder 的
    /// 装配层保持 `None`，空段时 `compute_defs_hash` 不追加字节、既有逐帧
    /// 行为与 golden hash 逐字节不变。难度是定义层冻结输入、非空才追加
    /// 独立编码段进 `defs_hash` / `content_hash` 快照头，MUST NOT 进每帧
    /// `compute_state_hash()`（沿用 `jass_scripts` 口径）；注入变化即改变
    /// 内容身份，联机两端不一致按既有内容身份校验显式拒绝（ADR 0004）。
    pub fn with_ai_difficulty(mut self, difficulty: AiDifficulty) -> Self {
        self.ai_difficulty = Some(difficulty);
        self.hash = crate::gameplay::compute_defs_hash(&self);
        self
    }

    /// 冻结 AI 难度（只读）；未注入返回 `None`，中性回落逐字节不变。
    pub fn ai_difficulty(&self) -> Option<AiDifficulty> {
        self.ai_difficulty
    }
}

//! 真实导出数据驱动的对局装配（方案 B「整包替换 FNV」第一批地基）。
//!
//! 本模块把本机导出的地图目录与 16 张 SLK 表装配成一局 [`RtsMatch`]：
//! 由真实摆放派生的 `Spawn` 命令、FNV 空间的冻结定义、经
//! [`w3_app::combine_content_hash`] 组合的内容身份，全部来自本机导出数据，
//! 不依赖合成夹具的整数段 DefId。
//!
//! 路径由调用方在运行时提供（gitignored `config.toml` 或命令行参数），
//! 导出数据留玩家本机、绝不入库（ADR 0001）。`w3-core` 零改动、不新增
//! 权威状态字段、不改三版本号 19 与 golden hash（ADR 0002）。
//!
//! 本批只交付「真实数据 → 对局」的装配与 CPU 回归；接入可玩窗口
//! `melee` example、把 AI 脚本 / 命令卡 / HUD 的 DefId 段由合成空间
//! 改为 FNV 空间属后续批次，真窗口人工验收归人工，不冒充已完成。

use std::path::Path;

use w3_app::inject::Injection;
use w3_core::RtsMatch;

/// 真实导出对局的装配结果与只读统计（不含任何导出真值）。
pub struct RealMatch {
    /// 已提交真实摆放 `Spawn` 命令、注入 FNV 冻结定义的对局。
    pub sim: RtsMatch,
    /// 静态地图身份与冻结定义内容哈希的组合，进 `MatchConfig` 与快照头部。
    pub content_hash: u64,
    /// 注入的单位 / 技能 / 物品 / 升级定义总数（聚合计数）。
    pub definition_count: usize,
    /// 由真实地图摆放派生的出生命令数。
    pub spawn_count: usize,
    /// 冻结注入产物（静态摆放登记段生效时摆放命令为空），供调用方按
    /// 同一份冻结输入装配帧 0 开局批；纯只读装配层数据。
    pub injection: Injection,
}

/// 从本机导出地图目录与 16 张 SLK 表目录装配一局真实对局。
///
/// 链路：`load_map` → `load_export_definitions` →
/// `inject_map_with_definitions` → `create_match`。任一必需表缺失 /
/// 解析失败 MUST 显式报错，MUST NOT 静默回退合成默认（ADR 0001 / 0004）。
/// 错误文本一律英文、只含相对路径与结构化原因，不泄露本机绝对路径以外
/// 的导出真值。
pub fn create_real_match(map_dir: &Path, defs_dir: &Path, seed: u64) -> Result<RealMatch, String> {
    let map = w3_content::load_map(map_dir).map_err(|error| format!("load_map failed: {error}"))?;
    let defs = w3_app::load_export_definitions(defs_dir)?;
    let injection = w3_app::inject_map_with_definitions(&map, &defs)
        .map_err(|error| format!("inject_map_with_definitions failed: {error}"))?;
    let definition_count = {
        let defs = &injection.definitions;
        defs.units().len() + defs.abilities().len() + defs.items().len() + defs.upgrades().len()
    };
    let content_hash = injection.content_hash;
    let spawn_count = injection.spawn_commands.len();
    let sim = w3_app::create_match(&injection, seed);
    Ok(RealMatch {
        sim,
        content_hash,
        definition_count,
        spawn_count,
        injection,
    })
}

#[cfg(test)]
#[path = "real_match_tests.rs"]
mod tests;

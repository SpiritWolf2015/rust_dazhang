//! C11：逐 code 动作 × Data 槽位语义表（按 `openwar3` MIT 实现逻辑用 Rust 重写，不复制 TS 源文件）。
//!
//! 来源：`openwar3/src/sim/spells.ts::SPELL_HANDLERS`（固定提交 `f66d2830`）的
//! `d(lvl, i)` 槽位与邻近 `SpellApi` 动作调用，经只读抽取脚本按 213 个真 code 键
//! 白名单与共享 handler 函数展开生成；按 `(code, slot)` 稳定序。
//! 表内四字符 code 是引擎自研逻辑的分派键、槽位 0–8 对应 `DataA..I`
//! （`openwar3/src/data/objectData.ts:1005` 的 1–9 减 1 同口径），不是暴雪资产；
//! 数值仍运行时由玩家本机合法导出表注入（ADR 0001 2026-12-26 修订 / ADR 0004）。
//! 静态表不进 `compute_defs_hash` / 每帧状态哈希，两端静态表不同无法由内容身份
//! 校验显式拒绝，属 C9 已登记的已知限制。

use crate::ability_semantics::code_id;
use crate::gameplay::{DefId, EffectKind};

/// 单个动作与它取值的 Data 槽位（0–8 对应 `DataA..I`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ActionSlot {
    pub kind: EffectKind,
    pub slot: u8,
}

/// 单个 code 的动作 × 槽位组合。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CodeActionSlots {
    pub code: DefId,
    pub actions: &'static [ActionSlot],
}

/// 全量逐 code 动作 × 槽位语义表（按 code 字面量稳定序）。
pub const CODE_ACTION_SLOTS: &[CodeActionSlots] = &[
    CodeActionSlots {
        code: code_id("AAns"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 5,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("ACtb"),
        actions: &[ActionSlot {
            kind: EffectKind::Damage,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("ACtc"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 3,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AEah"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("AEar"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("AEbl"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("AEer"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("AEfk"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AEfn"),
        actions: &[ActionSlot {
            kind: EffectKind::SummonUnit,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("AEmb"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AEsf"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Zone,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::Dispel,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::Zone,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AEsh"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 2,
            },
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 4,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AEsv"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 1,
        }],
    },
    CodeActionSlots {
        code: code_id("AEtq"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::Zone,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AHab"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("AHad"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("AHav"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AHbn"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("AHfs"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Zone,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
            ActionSlot {
                kind: EffectKind::Zone,
                slot: 3,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AHhb"),
        actions: &[ActionSlot {
            kind: EffectKind::Heal,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("AHtb"),
        actions: &[ActionSlot {
            kind: EffectKind::Damage,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("AHtc"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 3,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AIda"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Heal,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::Heal,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::Heal,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AIdc"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AIdi"),
        actions: &[ActionSlot {
            kind: EffectKind::Damage,
            slot: 1,
        }],
    },
    CodeActionSlots {
        code: code_id("AIil"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AIpv"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AIre"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Heal,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::Heal,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AIsa"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("AIsp"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("ANab"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 3,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 4,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 5,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("ANbr"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("ANcs"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Zone,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::Zone,
                slot: 2,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 3,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 4,
            },
            ActionSlot {
                kind: EffectKind::Zone,
                slot: 5,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("ANdh"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("ANdo"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("ANdp"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Zone,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("ANfb"),
        actions: &[ActionSlot {
            kind: EffectKind::Damage,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("ANfd"),
        actions: &[
            ActionSlot {
                kind: EffectKind::ChainBounce,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::ChainBounce,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("ANfl"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("ANhs"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
            ActionSlot {
                kind: EffectKind::Zone,
                slot: 3,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 5,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("ANht"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("ANmo"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Zone,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("ANmr"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("ANms"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("ANpa"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 3,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("ANso"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("ANst"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::Zone,
                slot: 2,
            },
            ActionSlot {
                kind: EffectKind::Zone,
                slot: 3,
            },
            ActionSlot {
                kind: EffectKind::Zone,
                slot: 4,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("ANtm"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("ANvc"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 3,
            },
            ActionSlot {
                kind: EffectKind::Zone,
                slot: 4,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 5,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("ANwm"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("AOac"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("AOae"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AOcl"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AOeq"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::Zone,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AOhw"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Heal,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AOsh"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::Wave,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AOwk"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AOws"),
        actions: &[ActionSlot {
            kind: EffectKind::Damage,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("AOww"),
        actions: &[ActionSlot {
            kind: EffectKind::Zone,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("AUan"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 1,
        }],
    },
    CodeActionSlots {
        code: code_id("AUau"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AUav"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("AUcs"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::Wave,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AUdc"),
        actions: &[ActionSlot {
            kind: EffectKind::Heal,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("AUdd"),
        actions: &[ActionSlot {
            kind: EffectKind::Zone,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("AUdp"),
        actions: &[ActionSlot {
            kind: EffectKind::Heal,
            slot: 1,
        }],
    },
    CodeActionSlots {
        code: code_id("AUdr"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("AUfa"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AUfn"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AUfu"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AUim"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::Wave,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 2,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 3,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("AUsl"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("Aabr"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Aabs"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Aadm"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Aakb"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("Aams"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 2,
        }],
    },
    CodeActionSlots {
        code: code_id("Aapl"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Aarm"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Aasl"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Ablo"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Absk"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Acan"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("Aclf"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("Acri"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Acrs"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("Adch"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Adis"),
        actions: &[ActionSlot {
            kind: EffectKind::Damage,
            slot: 1,
        }],
    },
    CodeActionSlots {
        code: code_id("Adtn"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Advm"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 3,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 4,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 5,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Aeat"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 2,
        }],
    },
    CodeActionSlots {
        code: code_id("Aesn"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Reveal,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
            ActionSlot {
                kind: EffectKind::Reveal,
                slot: 4,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Afae"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("Afzy"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Ainf"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Aivs"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("Alsh"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("Amls"),
        actions: &[ActionSlot {
            kind: EffectKind::ChainBounce,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("Ansp"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 2,
        }],
    },
    CodeActionSlots {
        code: code_id("Aoar"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Aosl"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Apos"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("Aprg"),
        actions: &[ActionSlot {
            kind: EffectKind::Damage,
            slot: 2,
        }],
    },
    CodeActionSlots {
        code: code_id("Aps2"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 3,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Apxf"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 3,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 4,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Arej"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Aroa"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Arpb"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Heal,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::Heal,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Asds"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 2,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 3,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 4,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Ashm"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("Aslo"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Aspl"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Asta"),
        actions: &[ActionSlot {
            kind: EffectKind::BuffStat,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("Aste"),
        actions: &[ActionSlot {
            kind: EffectKind::Damage,
            slot: 0,
        }],
    },
    CodeActionSlots {
        code: code_id("Auco"),
        actions: &[
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 1,
            },
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 2,
            },
            ActionSlot {
                kind: EffectKind::Damage,
                slot: 3,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Auhf"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
    CodeActionSlots {
        code: code_id("Auns"),
        actions: &[
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 0,
            },
            ActionSlot {
                kind: EffectKind::BuffStat,
                slot: 1,
            },
        ],
    },
];

/// 按语义码查动作 × 槽位组合（线性查表，表长固定、无运行时 IO）。
pub fn action_slots_by_code(code: DefId) -> Option<&'static CodeActionSlots> {
    CODE_ACTION_SLOTS.iter().find(|entry| entry.code == code)
}

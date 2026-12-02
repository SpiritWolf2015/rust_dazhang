# -*- coding: utf-8 -*-
"""从本机真实 SLK 导出投射生成 8 张 `Misc/*.json`（16 张必需表的后半）。

用法：
    python tools/gen_misc_tables.py --slk-dir <本机 slk-exported 路径>
    python tools/gen_misc_tables.py --slk-dir <路径> --out-dir <输出目录>

背景（块三十八 ①）：`load_export_definitions` 把 8 张 `Units/*.json` 与
8 张 `Misc/*.json` 列为必需，缺表即报错。本机 `slk-exported/` 由上游
dev-setup 产出 42 个文件（真实 SLK 表 + UnitFunc/Strings txt），**不含**
`Misc/` 子目录 —— 这些 Misc 表是内容层自定义键的结构表，War3 客户端
本身不导出，需要由本脚本从真实导出数据投射生成。

来源分类（如实标注，不冒充真值）：
- `ShopShelves.json`：从 `Units/ItemData.json` 逐条派生（`itemID` /
  `goldcost` / `uses` / `class` / `stockMax` 等真实列）。效果三列保持中性，
  因为效果真值走块三十八 `ItemData.abilList` 独立通道。
- 其余 7 张：本机导出无对应数据源，生成结构完整的空表，顶层 `source`
  明写「no War3 export counterpart; app fallback is explicitly [待核]」；
  不编造任何数值 / 原版字段名 / rawcode（ADR 0001 / 0004）。

产物一律写本机（默认 `<slk-dir>/Misc/`）、不入库、不含任何硬编码本机
绝对路径；脚本本身是可复现的工具代码，可随仓库分发。运行输出英文。
"""

import argparse
import json
import sys
from pathlib import Path

# 8 张真实 SLK 表（① 的必需表前半），脚本先校验它们齐全且格式合法。
REQUIRED_UNITS = (
    "UnitData.json",
    "UnitBalance.json",
    "UnitWeapons.json",
    "UnitAbilities.json",
    "AbilityData.json",
    "ItemData.json",
    "UpgradeData.json",
    "AbilityBuffData.json",
)

# 8 张必需 Misc 表（① 的必需表后半）。
MISC_TABLES = (
    "MechanismValues.json",
    "UnitRoles.json",
    "ShopShelves.json",
    "CampScripts.json",
    "DropTables.json",
    "NeutralCategories.json",
    "UnitCombatTypes.json",
    "DefIdAliases.json",
)

DERIVED_SOURCE = (
    "derived from Units/ItemData.json (SLK export); "
    "effect* columns left neutral because effect truth flows through "
    "ItemData.abilList (block 38 2)"
)
PLACEHOLDER_SOURCE = (
    "structural placeholder: no War3 SLK export counterpart; "
    "app fallback is explicitly [待核] (ADR 0001 / 0004)"
)


def read_table(path: Path) -> dict:
    """读一张 SlkTable，校验 recordCount 与 records 长度一致。"""
    data = json.loads(path.read_bytes().decode("utf-8"))
    if not isinstance(data, dict) or not isinstance(data.get("records"), list):
        raise ValueError(f"invalid SlkTable shape: {path}")
    declared = data.get("recordCount", 0)
    if declared not in (0, len(data["records"])):
        raise ValueError(f"recordCount mismatch: {path}")
    return data


def slk_table(records: list, source: str) -> dict:
    """构造一张合法的 SlkTable（recordCount 与 records 长度一致）。"""
    return {
        "source": source,
        "columns": 0,
        "rows": len(records),
        "headers": [],
        "recordCount": len(records),
        "records": records,
    }


def to_i64(value, fallback: int = 0) -> int:
    """SLK 列可能是数字或数字字符串；无法解析时回落显式默认值。"""
    try:
        return int(str(value).strip())
    except (TypeError, ValueError):
        return fallback


def build_shop_shelves(item_data: dict) -> list:
    """从真实 ItemData 逐条派生货架行；按 itemID 稳定排序保证确定性。"""
    rows = [r for r in item_data["records"] if str(r.get("itemID", "")).strip()]
    rows.sort(key=lambda r: str(r.get("itemID", "")).strip())
    shelves = []
    for row in rows:
        item_id = str(row.get("itemID", "")).strip()
        gold = to_i64(row.get("goldcost"), 0)
        klass = str(row.get("class", "")).lower()
        # 1 消耗品 / 2 永久宝物（app 层 category==2 判定 Permanent）。
        category = 2 if "permanent" in klass else 1
        shelves.append(
            {
                "shelfID": len(shelves) + 1,
                "shopID": 1,
                "itemID": item_id,
                "itemDef": 0,
                "category": category,
                "price": gold,
                # R7.4 已核 PawnItemRate=0.50：回购价为购入价 50%。
                "sellPrice": gold // 2,
                "stockMax": to_i64(row.get("stockMax"), 0),
                "replenishFrames": 0,
                "unlockFrame": 0,
                "charges": to_i64(row.get("uses"), 1) or 1,
                "cooldownFrames": 0,
                "cooldownGroup": 0,
                "effectKind": 0,
                "effectAmount": 0,
                "effectDuration": 0,
                "townPortal": 0,
                "usable": to_i64(row.get("usable"), 0),
                "saleable": to_i64(row.get("sellable"), 0),
                "tomeStr": 0,
                "tomeAgi": 0,
                "tomeInt": 0,
            }
        )
    return shelves


def generate(slk_dir: Path, out_dir: Path) -> dict:
    """校验输入、生成 8 张表；返回每张表的记录数（运行输出用）。"""
    units_dir = slk_dir / "Units"
    for name in REQUIRED_UNITS:
        path = units_dir / name
        if not path.exists():
            raise ValueError(f"missing required SLK table: Units/{name}")
        read_table(path)

    item_data = read_table(units_dir / "ItemData.json")
    shelves = build_shop_shelves(item_data)
    if not shelves:
        raise ValueError("Units/ItemData.json has no usable itemID rows")

    # MechanismValues 用单行空对象：parse_mechanisms 合并后得到
    # MechanismValues::default()（显式合成占位 [待核]），不编造常量。
    tables = {
        "MechanismValues.json": slk_table([{}], PLACEHOLDER_SOURCE),
        "ShopShelves.json": slk_table(shelves, DERIVED_SOURCE),
    }
    for name in MISC_TABLES:
        if name not in tables:
            tables[name] = slk_table([], PLACEHOLDER_SOURCE)

    out_dir.mkdir(parents=True, exist_ok=True)
    counts = {}
    for name in MISC_TABLES:
        payload = json.dumps(tables[name], ensure_ascii=False, indent=2) + "\n"
        (out_dir / name).write_bytes(payload.encode("utf-8"))
        counts[name] = len(tables[name]["records"])
    return counts


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(
        description="Generate the 8 required Misc/*.json tables from local SLK export."
    )
    parser.add_argument("--slk-dir", required=True, help="local slk-exported directory")
    parser.add_argument("--out-dir", default=None, help="output dir (default: <slk-dir>/Misc)")
    args = parser.parse_args(argv)

    slk_dir = Path(args.slk_dir)
    if not slk_dir.is_dir():
        print(f"error: slk-dir not found: {slk_dir}", file=sys.stderr)
        return 2
    out_dir = Path(args.out_dir) if args.out_dir else slk_dir / "Misc"

    try:
        counts = generate(slk_dir, out_dir)
    except (ValueError, OSError, UnicodeError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 1

    print(f"generated 8 Misc tables in {out_dir}")
    for name in MISC_TABLES:
        kind = "derived" if name == "ShopShelves.json" else "structural-placeholder"
        print(f"  {name}: records={counts[name]} source={kind}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

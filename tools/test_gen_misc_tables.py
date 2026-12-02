# -*- coding: utf-8 -*-
"""`gen_misc_tables.py` 的自测：最小合成 fixture，不读任何本机导出数据。

含 CODEBUDDY.md §5 形态①元断言防恒真：断言 ShopShelves 确实从
ItemData 派生出非空行、price 来自 goldcost、类别来自 class，防止
「脚本恒生成空表」这类缺陷态退化成恒真。
"""

import json
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_misc_tables as gen  # noqa: E402


def write_table(path: Path, records: list) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    payload = {
        "source": "synthetic/test",
        "columns": 0,
        "rows": len(records),
        "headers": [],
        "recordCount": len(records),
        "records": records,
    }
    path.write_bytes((json.dumps(payload, ensure_ascii=False) + "\n").encode("utf-8"))


def make_slk_dir(root: Path) -> Path:
    slk = root / "slk"
    for name in gen.REQUIRED_UNITS:
        write_table(slk / "Units" / name, [])
    # 最小 ItemData：两条真实形状的行（合成原创值，不冒充导出真值）。
    write_table(
        slk / "Units" / "ItemData.json",
        [
            {
                "itemID": "I002",
                "class": "permanent",
                "goldcost": 80,
                "uses": "1",
                "stockMax": 2,
                "usable": 0,
                "sellable": 1,
            },
            {
                "itemID": "I001",
                "class": "consumable",
                "goldcost": 51,
                "uses": "3",
                "stockMax": 4,
                "usable": 1,
                "sellable": 1,
            },
        ],
    )
    return slk


def load(path: Path) -> dict:
    return json.loads(path.read_bytes().decode("utf-8"))


def run() -> None:
    with tempfile.TemporaryDirectory(prefix="w3_b39_") as tmp:
        root = Path(tmp)
        slk = make_slk_dir(root)
        out = root / "out"

        counts = gen.generate(slk, out)

        # 8 张必需表齐全、SlkTable 格式合法。
        assert set(counts) == set(gen.MISC_TABLES), "reason=all_8_tables_generated"
        for name in gen.MISC_TABLES:
            table = load(out / name)
            assert table["recordCount"] == len(table["records"]), f"reason=valid_{name}"
            assert isinstance(table["source"], str) and table["source"]

        shelves = load(out / "ShopShelves.json")
        rows = shelves["records"]
        # 元断言防恒真：确实从 ItemData 派生、非空、数值来自真实列。
        assert len(rows) == 2, "reason=derived_from_item_data"
        assert len(rows) > 0, "reason=meta_not_empty"
        by_id = {row["itemID"]: row for row in rows}
        assert list(by_id) == ["I001", "I002"], "reason=stable_sorted_item_ids"
        assert by_id["I001"]["price"] == 51, "reason=price_from_goldcost"
        assert by_id["I001"]["sellPrice"] == 25, "reason=half_price"
        assert by_id["I001"]["category"] == 1, "reason=consumable_category"
        assert by_id["I002"]["category"] == 2, "reason=permanent_category"
        assert by_id["I001"]["charges"] == 3, "reason=charges_from_uses"
        assert by_id["I001"]["shelfID"] == 1, "reason=stable_shelf_id"
        # 效果三列保持中性：真值走 abilList 独立通道，不从 Misc 派生。
        for row in rows:
            assert (row["effectKind"], row["effectAmount"], row["effectDuration"]) == (0, 0, 0)

        # 7 张无导出对应源的表：结构完整空表 + 明确来源标注。
        for name in gen.MISC_TABLES:
            if name == "ShopShelves.json":
                continue
            table = load(out / name)
            assert "no War3 SLK export counterpart" in table["source"], f"reason=labeled_{name}"
        for name in gen.MISC_TABLES:
            if name in ("ShopShelves.json", "MechanismValues.json"):
                continue
            assert load(out / name)["records"] == [], f"reason=empty_{name}"

        # 幂等 / 确定性：连续生成两次逐字节一致。
        before = {name: (out / name).read_bytes() for name in gen.MISC_TABLES}
        gen.generate(slk, out)
        after = {name: (out / name).read_bytes() for name in gen.MISC_TABLES}
        assert before == after, "reason=idempotent_output"

        # 缺一张真实 SLK 表 MUST 报错，不静默生成（① 边界）。
        (slk / "Units" / "AbilityData.json").unlink()
        try:
            gen.generate(slk, out)
        except ValueError as error:
            assert "missing required SLK table" in str(error), "reason=missing_table_reported"
        else:
            raise AssertionError("reason=missing_slk_table_must_fail")

    print("gen_misc_tables self-test OK")


if __name__ == "__main__":
    run()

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
    path.write_bytes(gen.dump_yaml_table(payload).encode("utf-8"))


def make_slk_dir(root: Path) -> Path:
    slk = root / "slk"
    for name in gen.REQUIRED_UNITS:
        write_table(slk / "Units" / name, [])
    # 最小 ItemData：两条真实形状的行（合成原创值，不冒充导出真值）。
    write_table(
        slk / "Units" / "ItemData.yaml",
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
    # 最小 UnitWeapons / UnitBalance：合成原创值，不冒充导出真值。
    write_table(
        slk / "Units" / "UnitWeapons.yaml",
        [
            {"unitWeapID": "hpea", "atkType1": "normal"},
            {"unitWeapID": "hfoo", "atkType1": "pierce"},
            {"unitWeapID": "hkni", "atkType1": "hero"},
            {"unitWeapID": "hbad", "atkType1": "_"},
            {"unitWeapID": "hmis", "atkType1": "magic"},
            {"unitWeapID": "hxxx", "atkType1": "unknown"},
        ],
    )
    # 最小 UnitAbilities / AbilityData：真实形状的 alias -> code 口径
    # （与 crates/w3-app/src/real_melee.rs:90-91,119-133 一致）。
    write_table(
        slk / "Units" / "UnitAbilities.yaml",
        [
            {"unitAbilID": "hkni", "abilList": "Aro1,AHbx"},
            {"unitAbilID": "hpea", "abilList": "AHbx"},
        ],
    )
    write_table(
        slk / "Units" / "AbilityData.yaml",
        [
            {"alias": "Aro1", "code": "Aroo"},
            {"alias": "AHbx", "code": "AHbz"},
        ],
    )
    write_table(
        slk / "Units" / "UnitBalance.yaml",
        [
            {"unitBalanceID": "hpea", "defType": "large", "type": "Peon"},
            {"unitBalanceID": "hfoo", "defType": "medium"},
            {"unitBalanceID": "hkni", "defType": "hero"},
            {"unitBalanceID": "hbad", "defType": "fort"},
            {"unitBalanceID": "hxxx", "defType": "large"},
        ],
    )
    return slk


def load(path: Path) -> dict:
    return gen.parse_yaml_table(path.read_bytes().decode("utf-8"))


def run() -> None:
    # 自研导出器写带引号的单元格键；MUST 去引号后按真实列名读取，
    # 否则真实导出表会读成 '"itemID"' 导致派生恒为空（M1 第一块前置修复）。
    quoted = gen.parse_yaml_table(
        'source: "Units/ItemData.slk"\n'
        "columns: 2\nrows: 1\nheaders: []\nrecordCount: 1\n"
        'records:\n  - "itemID": "I001"\n    "goldcost": "51"\n'
    )
    assert quoted["records"] == [
        {"itemID": "I001", "goldcost": "51"}
    ], "reason=quoted_keys_stripped"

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

        shelves = load(out / "ShopShelves.yaml")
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

        # UnitCombatTypes：从真实枚举派生，主键走同款 FNV-1a 32 权威空间。
        combat = load(out / "UnitCombatTypes.yaml")
        combat_rows = combat["records"]
        # 元断言防恒真：确实派生出非空行，hbad / hmis 因缺列或缺对应行跳过。
        assert len(combat_rows) == 3, "reason=derived_from_real_enums"
        assert len(combat_rows) > 0, "reason=meta_not_empty"
        assert "atkType1" in combat["source"], "reason=derived_source_marker"
        by_def = {row["unitDef"]: row for row in combat_rows}
        assert set(by_def) == {
            gen.fnv1a_32("hpea"),
            gen.fnv1a_32("hfoo"),
            gen.fnv1a_32("hkni"),
        }, "reason=fnv_authority_space"
        # R5.3 已核固定序（非字典序）：attack normal=0 / pierce=1 / siege=2 /
        # magic=3 / chaos=4 / spells=5 / hero=6；armor small=0 / medium=1 /
        # large=2 / fort=3 / normal=4 / hero=5 / divine=6 / none=7。
        assert gen.enum_code(gen.ATTACK_TYPE_ORDER, "chaos") == 4
        assert gen.enum_code(gen.ATTACK_TYPE_ORDER, "unknown") is None
        assert by_def[gen.fnv1a_32("hpea")]["attackType"] == 0
        assert by_def[gen.fnv1a_32("hpea")]["armorType"] == 2
        assert by_def[gen.fnv1a_32("hfoo")]["attackType"] == 1
        assert by_def[gen.fnv1a_32("hfoo")]["armorType"] == 1
        assert by_def[gen.fnv1a_32("hkni")]["attackType"] == 6
        assert by_def[gen.fnv1a_32("hkni")]["armorType"] == 5
        assert gen.fnv1a_32("hxxx") not in by_def, "reason=unknown_enum_skipped"
        defs = [row["unitDef"] for row in combat_rows]
        assert defs == sorted(defs), "reason=numeric_stable_order"

        # M1 第三块：UnitRoles 从真实 SLK 列派生两个无歧义标志。
        roles = load(out / "UnitRoles.yaml")
        role_rows = {row["unitID"]: row for row in roles["records"]}
        assert "Peon" in roles["source"], "reason=roles_derived_source_marker"
        assert role_rows["hpea"]["isWorker"] == "1", "reason=peon_is_worker"
        assert role_rows["hpea"]["uprootable"] == "0", "reason=peon_not_rooted"
        assert role_rows["hkni"]["uprootable"] == "1", "reason=aroo_alias_is_uprootable"
        assert role_rows["hkni"]["isWorker"] == "0", "reason=knight_not_worker"
        assert "requiresBlight" not in role_rows["hpea"], "reason=no_invented_flags"
        assert "category" not in role_rows["hpea"], "reason=no_invented_categories"
        # 改坏验红：去掉 Aro1 别名后 uprootable 必须消失（元断言防恒真）。
        write_table(
            slk / "Units" / "UnitAbilities.yaml",
            [{"unitAbilID": "hkni", "abilList": "AHbx"}],
        )
        gen.generate(slk, out)
        assert load(out / "UnitRoles.yaml")["records"] == [
            {"unitID": "hpea", "isWorker": "1", "uprootable": "0"}
        ], "reason=defect_state_loses_uprootable"
        write_table(
            slk / "Units" / "UnitAbilities.yaml",
            [
                {"unitAbilID": "hkni", "abilList": "Aro1,AHbx"},
                {"unitAbilID": "hpea", "abilList": "AHbx"},
            ],
        )
        gen.generate(slk, out)

        # 5 张无导出对应源的表：结构完整空表 + 明确来源标注。
        derived = ("ShopShelves.yaml", "UnitCombatTypes.yaml", "UnitRoles.yaml")
        for name in gen.MISC_TABLES:
            if name in derived:
                continue
            table = load(out / name)
            assert "no War3 SLK export counterpart" in table["source"], f"reason=labeled_{name}"
        for name in gen.MISC_TABLES:
            if name in derived or name == "MechanismValues.yaml":
                continue
            assert load(out / name)["records"] == [], f"reason=empty_{name}"

        # 幂等 / 确定性：连续生成两次逐字节一致。
        before = {name: (out / name).read_bytes() for name in gen.MISC_TABLES}
        gen.generate(slk, out)
        after = {name: (out / name).read_bytes() for name in gen.MISC_TABLES}
        assert before == after, "reason=idempotent_output"

        # M1 第二块：MiscGame.txt 的 R5.3 已核 7x8 倍率真值投射（合成 fixture，
        # 不读本机导出数据；倍率乘 100 转百分比整数，纯整数换算）。
        misc_game = root / "MiscGame.txt"
        rows = [
            "DamageBonusNormal=1.00,1.50,1.00,0.70,1.00,1.00,0.05,1.00",
            "DamageBonusPierce=2.00,0.75,1.00,0.35,1.00,0.50,0.05,1.50",
            "DamageBonusSiege=1.00,0.50,1.00,1.50,1.00,0.50,0.05,1.50",
            "DamageBonusMagic=1.25,0.75,2.00,0.35,1.00,0.50,0.05,1.00",
            "DamageBonusChaos=1.00,1.00,1.00,1.00,1.00,1.00,1.00,1.00",
            "DamageBonusSpells=1.00,1.00,1.00,1.00,1.00,0.70,0.05,1.00",
            "DamageBonusHero=1.00,1.00,1.00,0.50,1.00,1.00,0.05,1.00",
        ]
        misc_game.write_bytes(("\n".join(rows) + "\n").encode("utf-8"))
        out2 = root / "out2"
        gen.generate(slk, out2, misc_game)
        mech = load(out2 / "MechanismValues.yaml")
        assert mech["recordCount"] == 1, "reason=single_mechanism_row"
        matrix = json.loads(mech["records"][0]["damage_matrix"])
        assert len(matrix) == 7 and all(len(r) == 8 for r in matrix), "reason=7x8_matrix"
        assert matrix[0][1] == 150, "reason=one_point_five_to_150"
        assert matrix[1][0] == 200, "reason=two_to_200"
        assert matrix[3][2] == 200, "reason=magic_vs_large_truth"
        assert matrix[0][6] == 5, "reason=zero_point_zero_five_to_5"
        assert matrix[4] == [100] * 8, "reason=chaos_row_neutral"
        assert "DamageBonus" in mech["source"], "reason=derived_source_marker"
        # 元断言：不给 misc-game 时回落中性空表，证明投射非恒真。
        assert load(out / "MechanismValues.yaml")["records"] == [{}], "reason=neutral_fallback"
        # 改坏验红：缺一行 DamageBonus MUST 显式报错，不静默补默认值。
        misc_game.write_bytes(("\n".join(rows[:-1]) + "\n").encode("utf-8"))
        try:
            gen.generate(slk, out2, misc_game)
        except ValueError as error:
            assert "missing damage bonus field" in str(error), "reason=missing_field_reported"
        else:
            raise AssertionError("reason=missing_bonus_row_must_fail")

        # 缺陷态：攻击类型列全为缺列标记，派生必须为空（形态①改坏验红），
        # 与上面「正式态 3 行」构成元断言防恒真。
        write_table(
            slk / "Units" / "UnitWeapons.yaml",
            [{"unitWeapID": "hpea", "atkType1": "_"}],
        )
        gen.generate(slk, out)
        assert load(out / "UnitCombatTypes.yaml")["records"] == [], "reason=defect_state_empty"

        # 缺一张真实 SLK 表 MUST 报错，不静默生成（① 边界）。
        (slk / "Units" / "AbilityData.yaml").unlink()
        try:
            gen.generate(slk, out)
        except ValueError as error:
            assert "missing required SLK table" in str(error), "reason=missing_table_reported"
        else:
            raise AssertionError("reason=missing_slk_table_must_fail")

    print("gen_misc_tables self-test OK")


if __name__ == "__main__":
    run()

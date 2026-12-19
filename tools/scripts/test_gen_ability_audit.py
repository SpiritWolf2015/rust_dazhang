# -*- coding: utf-8 -*-
"""`gen_ability_audit.py` 自测：合成 fixture，不读任何本机导出数据、不写仓库。

含 CODEBUDDY.md §5 形态①元断言防恒真（缺陷态缺列 / 缺表验红、正式态通过、
幂等逐字节一致）。
"""

import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_ability_audit as audit  # noqa: E402
import gen_misc_tables as gen  # noqa: E402


def write_table(path: Path, headers: list, records: list) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    table = gen.slk_table(records, "synthetic/test")
    text = gen.dump_yaml_table(table).replace(
        "headers: []",
        "headers: [" + ", ".join(gen.yaml_scalar(h) for h in headers) + "]",
    )
    path.write_bytes(text.encode("utf-8"))


def make_slk_dir(root: Path) -> Path:
    slk = root / "slk"
    write_table(
        slk / "Units" / "AbilityData.yaml",
        list(audit.ABILITY_COLUMNS),
        [
            {"alias": "A001", "code": "A001", "race": "human", "hero": "1",
             "levels": "3", "reqLevel": "1"},
            {"alias": "A002", "code": "A002", "race": "orc", "hero": "1",
             "levels": "1", "reqLevel": "6"},
            {"alias": "A003", "code": "A003", "race": "other", "hero": "0",
             "levels": "1", "reqLevel": "0"},
        ],
    )
    write_table(
        slk / "Units" / "UnitAbilities.yaml",
        list(audit.UNIT_ABILITY_COLUMNS),
        [
            {"unitAbilID": "U001", "abilList": "A001", "heroAbilList": "A002"},
            {"unitAbilID": "U002", "abilList": "A003", "heroAbilList": "_"},
        ],
    )
    return slk


def run() -> None:
    with tempfile.TemporaryDirectory(prefix="w3_audit_") as tmp:
        root = Path(tmp)
        slk = make_slk_dir(root)
        data = audit.audit(
            audit.read_table(slk / "Units" / "AbilityData.yaml"),
            audit.read_table(slk / "Units" / "UnitAbilities.yaml"),
            72,
        )
        assert data["abilityDataRows"] == 3
        assert data["distinctAliases"] == 3
        assert data["heroAbilityRows"] == 2
        assert data["unitAbilitiesRows"] == 2
        assert data["heroAbilityListUnits"] == 1, "reason=hero_list_has_one_unit"
        assert data["normalAbilityListUnits"] == 2, "reason=normal_list_has_two_units"
        assert data["raceCounts"] == {"human": 1, "orc": 1, "other": 1}
        assert data["levelsCounts"] == {"1": 2, "3": 1}
        assert data["reqLevelCounts"] == {"0": 1, "1": 1, "6": 1}
        assert data["syntheticCatalogLen"] == 72
        text = audit.render(data)
        assert "Structural counts only" in text, "reason=header_marker"
        assert "A001" not in text, "reason=no_rawcode_in_report"
        # 幂等：连续生成两次逐字节一致。
        assert audit.generate(slk, 72) == audit.generate(slk, 72), "reason=idempotent"
        # 缺陷态：缺列 / 缺表 MUST 显式报错，不静默补默认值。
        write_table(
            slk / "Units" / "AbilityData.yaml",
            [c for c in audit.ABILITY_COLUMNS if c != "race"],
            [{"alias": "A001"}],
        )
        try:
            audit.generate(slk, 72)
        except ValueError as error:
            assert "missing column" in str(error), "reason=missing_column_reported"
        else:
            raise AssertionError("reason=missing_column_must_fail")
        (slk / "Units" / "UnitAbilities.yaml").unlink()
        try:
            audit.generate(slk, 72)
        except (OSError, ValueError, UnicodeError):
            pass
        else:
            raise AssertionError("reason=missing_table_must_fail")
        # 元断言：恢复正式态必须成功，证明验红不是恒真。
        make_slk_dir(root)
        assert audit.generate(slk, 72) == text, "reason=baseline_restored"
    print("gen_ability_audit self-test OK")


if __name__ == "__main__":
    run()

#!/usr/bin/env python3
"""`lan_smoke.py` 的自测：只构造合成命令，不启动子进程、不读本机导出数据。

含 CODEBUDDY.md §5 形态①元断言防恒真：正式命令必须带 `--melee`、
`--startup-deadline`、真人数与标签数量一致，就绪判据必须是 Relay 帧 0
封存而非 Welcome；用「旧命令 / 旧判据」作缺陷态反例，验证判据确实能区分，
防止「恒返回 True」一类退化。`--windows 0` 覆盖观战命令布局、环境变量
透传与 Relay 隔离，并以伪造真人数 / 形态错配作反例。运行输出一律英文。
"""

import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import lan_smoke as smoke  # noqa: E402


def relay_of(commands: list[list[str]]) -> list[str]:
    """取首个阶段（Relay）命令。"""
    return commands[0]


def clients_of(commands: list[list[str]]) -> list[list[str]]:
    """取全部客户端窗口命令。"""
    return commands[1:]


def test_human_vs_ai_uses_explicit_melee_relay() -> None:
    commands = smoke.build_commands("127.0.0.1", 9000, "map", "defs", 1)
    assert relay_of(commands) == [
        "cargo", "run", "-p", "w3-relay", "--",
        "127.0.0.1:9000", "1", "--melee", "--startup-deadline", "900",
    ], "reason=relay_command"
    assert len(clients_of(commands)) == 1, "reason=human_count_1"
    assert clients_of(commands)[0][-3:] == ["1", "map", "defs"], "reason=label_is_cli_only"
    assert clients_of(commands)[0][-5:-3] == [
        "127.0.0.1:0", "127.0.0.1:9000",
    ], "reason=parameterized_addresses"


def test_two_humans_reverse_and_same_labels() -> None:
    for labels in ([2, 1], [1, 1]):
        commands = smoke.build_commands("127.0.0.1", 9000, "map", "defs", 2, labels)
        relay = relay_of(commands)
        assert relay[5:8] == ["127.0.0.1:9000", "2", "--melee"], (
            "reason=human_count_2_with_melee"
        )
        assert relay[-2:] == ["--startup-deadline", "900"], (
            "reason=startup_deadline_present"
        )
        clients = clients_of(commands)
        assert len(clients) == 2, "reason=human_count_2"
        assert [command[-3] for command in clients] == [
            str(label) for label in labels
        ], "reason=labels_are_non_authoritative"
        assert all(command[-2:] == ["map", "defs"] for command in clients), (
            "reason=paths_forwarded"
        )


def test_defect_state_without_melee_must_fail() -> None:
    """形态①：旧普通 Relay 命令作反例，判据能区分且反例本身真的缺标志。"""
    legacy = ["cargo", "run", "-p", "w3-relay", "--", "127.0.0.1:9000", "2"]
    formal = relay_of(smoke.build_commands("127.0.0.1", 9000, "map", "defs", 2))
    assert "--melee" not in legacy, "reason=defect_state_really_missing_melee"
    assert "--melee" in formal, "reason=formal_state_has_melee"
    assert "--startup-deadline" not in legacy, "reason=defect_state_missing_deadline"
    assert "--startup-deadline" in formal, "reason=formal_state_has_deadline"
    assert legacy != formal, "reason=criterion_distinguishes_states"


def test_invalid_human_count_and_labels_are_rejected() -> None:
    for bad in ("1", "1,2,3", "a,1", "256,1"):
        try:
            smoke.parse_labels(bad, 2)
        except ValueError:
            pass
        else:
            raise AssertionError(f"reason=invalid_labels_accepted value={bad}")
    assert smoke.parse_labels("2,1", 2) == [2, 1], "reason=valid_labels"
    for windows in (3, -1, 4):
        try:
            smoke.build_commands("127.0.0.1", 9000, "map", "defs", windows)
        except ValueError:
            pass
        else:
            raise AssertionError(f"reason=invalid_human_count_accepted value={windows}")
    assert len(smoke.build_commands("127.0.0.1", 9000, "map", "defs", 0)) == 2, (
        "reason=referee_count_0_is_valid"
    )


def test_startup_deadline_is_configurable_and_positive() -> None:
    """形态①：期限可配置、非法值显式拒绝，旧 90 tick 判据能区分。"""
    default = relay_of(smoke.build_commands("127.0.0.1", 9000, "map", "defs", 1))
    custom = relay_of(
        smoke.build_commands("127.0.0.1", 9000, "map", "defs", 1, None, 1800)
    )
    assert default[-1] == "900", "reason=default_deadline"
    assert custom[-1] == "1800", "reason=custom_deadline"
    assert default != custom, "reason=deadline_changes_command"
    for bad in (0, -1):
        try:
            smoke.build_commands("127.0.0.1", 9000, "map", "defs", 1, None, bad)
        except ValueError:
            pass
        else:
            raise AssertionError(f"reason=invalid_deadline_accepted value={bad}")


def test_frame_zero_seal_is_the_readiness_criterion() -> None:
    """形态①：就绪判据必须是 Relay 帧 0 封存，不是单进程 Welcome。"""
    assert smoke.SEALED_TOKEN == "melee frame zero sealed", "reason=sealed_token"
    assert smoke.SEALED_TOKEN in smoke.WATCH_TOKENS, "reason=sealed_is_watched"
    assert smoke.SEALED_TOKEN != "welcome bound seat", "reason=welcome_is_not_ready"
    assert smoke.DEFAULT_STARTUP_DEADLINE >= 90, "reason=deadline_widened"


def test_referee_zero_human_command_layout() -> None:
    """`--windows 0`：Relay 真人数 0、单个观战窗口、`<player-id>` 为 0。"""
    commands = smoke.build_commands("127.0.0.1", 9000, "map", "defs", 0)
    assert relay_of(commands) == [
        "cargo", "run", "-p", "w3-relay", "--",
        "127.0.0.1:9000", "0", "--melee", "--startup-deadline", "900",
    ], "reason=relay_zero_human"
    clients = clients_of(commands)
    assert len(clients) == 1, "reason=one_referee_window"
    assert clients[0][:7] == [
        "cargo", "run", "-p", "w3-client", "--example", "lan_melee", "--",
    ], "reason=client_command"
    assert clients[0][-5:] == [
        "127.0.0.1:0", "127.0.0.1:9000", "0", "map", "defs",
    ], "reason=five_position_arguments"
    assert len(clients[0]) == 12, "reason=no_extra_ai_difficulty_argument"
    # 元断言：伪造的 1 真人形态命令与观战形态确实不同。
    human = smoke.build_commands("127.0.0.1", 9000, "map", "defs", 1)
    assert clients_of(human)[0][-3] == "1", "reason=defect_state_has_human_label"
    assert relay_of(human)[6] == "1", "reason=defect_state_has_human_count"
    assert commands != human, "reason=criterion_distinguishes_shapes"


def test_referee_env_forwarding_and_relay_isolation() -> None:
    """形态①：难度 / 种族 / 观战开关只注入客户端，且不改全局环境。"""
    env = smoke.referee_env(0, "insane", "random")
    assert env == {
        "W3_REFEREE": "1",
        "W3_COMPUTER_DIFFICULTY": "insane",
        "W3_AI_DIFFICULTY": "insane",
        "W3_COMPUTER_RACE": "random",
    }, "reason=env_forwarding"
    explicit = smoke.referee_env(0, "insane", "random", "normal")
    assert explicit["W3_AI_DIFFICULTY"] == "normal", "reason=ai_difficulty_override"
    assert explicit["W3_COMPUTER_DIFFICULTY"] == "insane", (
        "reason=computer_difficulty_unchanged"
    )
    assert smoke.referee_env(0) == {"W3_REFEREE": "1"}, "reason=referee_implied"
    # 元断言防恒真：缺省难度时确实不带 W3_AI_DIFFICULTY。
    assert "W3_AI_DIFFICULTY" not in smoke.referee_env(0), (
        "reason=no_silent_default_difficulty"
    )
    assert smoke.referee_env(0, None, None, "newbie")["W3_AI_DIFFICULTY"] == "newbie", (
        "reason=standalone_ai_difficulty"
    )
    for windows in (1, 2):
        assert smoke.referee_env(windows, "insane", "random") == {}, (
            "reason=no_env_in_human_shapes"
        )
    stages = [("relay", "listening:"), ("p1", smoke.REFEREE_READY_TOKEN)]
    assert smoke.stage_environments(stages, env) == [None, env], (
        "reason=relay_not_polluted"
    )
    merged = smoke.merged_environment({"W3_LAN_SMOKE_SELFTEST_KEY": "1"})
    assert merged["W3_LAN_SMOKE_SELFTEST_KEY"] == "1", "reason=merged_override"
    assert "W3_LAN_SMOKE_SELFTEST_KEY" not in os.environ, "reason=global_env_untouched"


def test_forged_windows_and_mode_mismatch_are_rejected() -> None:
    """形态①：伪造 windows 值 / 参数与形态错配必失败，合法配对放行。"""
    for bad in (-1, 3, 4):
        try:
            smoke.validate_mode(bad)
        except ValueError:
            pass
        else:
            raise AssertionError(f"reason=forged_windows_accepted value={bad}")
    mismatches = (
        (1, True, None, None, None),
        (2, True, None, None, None),
        (2, False, "insane", None, None),
        (1, False, None, "random", None),
        (2, False, None, None, "insane"),
    )
    for case in mismatches:
        try:
            smoke.validate_mode(*case)
        except ValueError:
            pass
        else:
            raise AssertionError(f"reason=mode_mismatch_accepted value={case[0]}")
    assert smoke.validate_mode(0, True, "insane", "random", "insane") is None, (
        "reason=valid_referee_mode"
    )
    assert smoke.validate_mode(2) is None, "reason=existing_two_human_mode"
    for labels in ("1", "1,2", "0"):
        try:
            smoke.parse_labels(labels, 0)
        except ValueError:
            pass
        else:
            raise AssertionError(f"reason=referee_labels_accepted value={labels}")
    try:
        smoke.build_commands("127.0.0.1", 9000, "map", "defs", 0, [1])
    except ValueError:
        pass
    else:
        raise AssertionError("reason=referee_explicit_labels_accepted")


def test_referee_ready_token_and_sealed_criterion() -> None:
    """观战阶段 token 稳定可观测，最终就绪仍是 Relay 帧 0 封存。"""
    assert smoke.REFEREE_READY_TOKEN == "ai difficulty injection", "reason=referee_token"
    assert smoke.REFEREE_READY_TOKEN != "welcome bound seat", (
        "reason=observer_has_no_human_seat"
    )
    assert smoke.SEALED_TOKEN == "melee frame zero sealed", "reason=sealed_final"
    assert smoke.REFEREE_READY_TOKEN != smoke.SEALED_TOKEN, "reason=stage_is_not_final"
    assert smoke.REFEREE_PLAYER_ID == 0, "reason=observer_player_id"
    assert smoke.DIFFICULTY_CHOICES == ("newbie", "normal", "insane"), (
        "reason=difficulty_choices"
    )
    assert "random" in smoke.RACE_CHOICES, "reason=random_race_choice"


def main() -> int:
    tests = [
        value for name, value in sorted(globals().items())
        if name.startswith("test_") and callable(value)
    ]
    for test in tests:
        test()
        print(f"[ok] {test.__name__}", flush=True)
    print(f"lan_smoke self-test OK: {len(tests)} checks", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())

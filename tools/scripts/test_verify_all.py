#!/usr/bin/env python3
"""`verify_all.py` 的只读子命令与四件套指纹口径单元测试。

本地入口：python -m unittest discover -s tools/scripts -p "test_*.py"
或：python tools/scripts/test_verify_all.py
所有输出为英文（日志/错误规则），注释与 docstring 中文。
"""

from __future__ import annotations

import contextlib
import hashlib
import io
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import verify_all as v

BASE_FILES = {
    "proposal.md": "# Proposal\n",
    "design.md": "# Design\n",
    "specs/x/spec.md": "#### Scenario: a\n- **WHEN** x **THEN** y\n",
    "tasks.md": "# Tasks\n\n- [ ] 1.1 do a\n",
}

# 修复前的缺陷态正则：只认单层 `- ` 前缀，双层列表项翻转会误触发规格解锁。
# 仅用于反向验证，不参与生产实现。
OLD_CHECKBOX_RE = re.compile(rb"(?m)^(\s*- )\[[ xX]\]")
# 覆盖单层 / 缩进 / 双层复选框，以及不该被归一化的普通行。
NESTED_TASKS = (
    "# Tasks\n\n"
    "- [ ] 1.1 single\n"
    "  - [ ] 1.2 indented\n"
    "- - [ ] 2.1 nested\n"
    "- - [ ] 2.2 nested\n"
    "- plain text\n"
    "-- [x] not-a-checkbox-line\n"
    "text - [x] inline\n"
)
NESTED_TASKS_FLIPPED = (
    "# Tasks\n\n"
    "- [x] 1.1 single\n"
    "  - [x] 1.2 indented\n"
    "- - [x] 2.1 nested\n"
    "- - [X] 2.2 nested\n"
    "- plain text\n"
    "-- [x] not-a-checkbox-line\n"
    "text - [x] inline\n"
)
NESTED_TASKS_NORMALIZED = (
    "# Tasks\n\n"
    "- [ ] 1.1 single\n"
    "  - [ ] 1.2 indented\n"
    "- - [ ] 2.1 nested\n"
    "- - [ ] 2.2 nested\n"
    "- plain text\n"
    "-- [x] not-a-checkbox-line\n"
    "text - [x] inline\n"
)


def make_change(root: Path, files: dict[str, str]) -> Path:
    """在临时目录构造一个 active change，返回其目录。"""
    change = root / "c1"
    change.mkdir(parents=True)
    (change / ".openspec.yaml").write_text("schema: spec-driven\n", encoding="utf-8")
    for rel, content in files.items():
        path = change / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")
    return change


def broken_fingerprint(change_dir: Path) -> str:
    """退化实现：故意漏读 `design.md`，仅用于反向验证对照。"""
    digest = hashlib.sha256()
    for name in ("proposal.md", "tasks.md"):
        digest.update(name.encode("utf-8"))
        digest.update(b"\0")
        digest.update((change_dir / name).read_bytes())
        digest.update(b"\0")
    return digest.hexdigest()


class FingerprintTests(unittest.TestCase):
    def test_design_byte_change_is_detected(self):
        """2.1：四件套仅 `design.md` 差一字节，指纹 MUST 不同。"""
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            a = make_change(root / "a", BASE_FILES)
            b = make_change(root / "b", {**BASE_FILES, "design.md": "# Design\n\nextra\n"})
            self.assertNotEqual(v.spec_artifact_fingerprint(a), v.spec_artifact_fingerprint(b))

    def test_reverse_validation_broken_impl_is_caught(self):
        """2.3 反向验证：退化实现 MUST 把「本应不同」算成相同，正式实现 MUST 通过。"""
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            a = make_change(root / "a", BASE_FILES)
            b = make_change(root / "b", {**BASE_FILES, "design.md": "# Design\n\nextra\n"})
            # 退化版被抓出：证明 2.1 的断言不是恒真。
            self.assertEqual(broken_fingerprint(a), broken_fingerprint(b))
            self.assertNotEqual(v.spec_artifact_fingerprint(a), v.spec_artifact_fingerprint(b))

    def test_tasks_checkbox_flip_does_not_change_fingerprint(self):
        """2.2：`tasks.md` 仅复选框翻转，归一化后指纹 MUST 相同。"""
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            a = make_change(root / "a", BASE_FILES)
            b = make_change(root / "b", {
                **BASE_FILES,
                "tasks.md": BASE_FILES["tasks.md"].replace("- [ ] 1.1", "- [x] 1.1"),
            })
            self.assertEqual(v.spec_artifact_fingerprint(a), v.spec_artifact_fingerprint(b))

    def test_cli_stdout_equals_function(self):
        """2.5：CLI stdout 与 `spec_artifact_fingerprint()` 返回值逐字节相等、退出 0。"""
        with tempfile.TemporaryDirectory() as td:
            changes = Path(td) / "changes"
            change = changes / "c1"
            change.mkdir(parents=True)
            (change / ".openspec.yaml").write_text("schema: spec-driven\n", encoding="utf-8")
            for rel, content in BASE_FILES.items():
                path = change / rel
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(content, encoding="utf-8")
            old = v.CHANGES_DIR
            v.CHANGES_DIR = changes
            out = io.StringIO()
            try:
                with contextlib.redirect_stdout(out):
                    code = v.fingerprint_cli("c1")
            finally:
                v.CHANGES_DIR = old
            self.assertEqual(code, 0)
            self.assertEqual(out.getvalue(), v.spec_artifact_fingerprint(change) + "\n")

    def test_cli_negative_cases(self):
        """2.4：未知 change / 缺 `design.md` / 无 `.openspec.yaml` -> 非零退出 + `problem=`。"""
        with tempfile.TemporaryDirectory() as td:
            changes = Path(td) / "changes"
            changes.mkdir()
            good = changes / "c1"
            good.mkdir()
            (good / ".openspec.yaml").write_text("schema: spec-driven\n", encoding="utf-8")
            for rel in ("proposal.md", "design.md", "tasks.md"):
                (good / rel).write_text("# x\n", encoding="utf-8")
            bad = changes / "c2"
            bad.mkdir()
            (bad / ".openspec.yaml").write_text("schema: spec-driven\n", encoding="utf-8")
            (bad / "proposal.md").write_text("# x\n", encoding="utf-8")
            (bad / "tasks.md").write_text("# x\n", encoding="utf-8")
            orphan = changes / "c3"
            orphan.mkdir()  # 无 .openspec.yaml，不在 active 列表
            old = v.CHANGES_DIR
            v.CHANGES_DIR = changes
            out, err = io.StringIO(), io.StringIO()
            try:
                with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
                    codes = [
                        v.fingerprint_cli("no-such-change"),
                        v.fingerprint_cli("c2"),
                        v.fingerprint_cli("c3"),
                    ]
            finally:
                v.CHANGES_DIR = old
            self.assertEqual(codes, [1, 1, 1])
            self.assertIn("problem=unknown change", err.getvalue())
            self.assertIn("problem=missing artifacts", err.getvalue())
            self.assertEqual(out.getvalue(), "")

    def test_cli_specs_dir_absent_still_outputs_hex(self):
        """`specs/` 为空沿用空字节口径，退出 0 且输出 64 位 hex。"""
        with tempfile.TemporaryDirectory() as td:
            changes = Path(td) / "changes"
            change = changes / "c1"
            change.mkdir(parents=True)
            (change / ".openspec.yaml").write_text("schema: spec-driven\n", encoding="utf-8")
            for rel in ("proposal.md", "design.md", "tasks.md"):
                (change / rel).write_text("# x\n", encoding="utf-8")
            old = v.CHANGES_DIR
            v.CHANGES_DIR = changes
            out = io.StringIO()
            try:
                with contextlib.redirect_stdout(out):
                    code = v.fingerprint_cli("c1")
            finally:
                v.CHANGES_DIR = old
            self.assertEqual(code, 0)
            self.assertRegex(out.getvalue().strip(), r"^[0-9a-f]{64}$")

    def test_real_entrypoint_unknown_change(self):
        """真实 `__main__` 分发：未知 change 非零退出且 `problem=unknown change`。"""
        script = Path(__file__).resolve().parent / "verify_all.py"
        result = subprocess.run(
            [sys.executable, str(script), "--fingerprint", "no-such-change"],
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("problem=unknown change", result.stderr)
        self.assertEqual(result.stdout, "")

    def test_real_entrypoint_missing_argument(self):
        """真实 `__main__` 分发：缺 change 名 -> `problem=bad arguments`。"""
        script = Path(__file__).resolve().parent / "verify_all.py"
        result = subprocess.run(
            [sys.executable, str(script), "--fingerprint"],
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("problem=bad arguments", result.stderr)


class NestedCheckboxTests(unittest.TestCase):
    """双层 / 缩进列表复选框归一化的修复态与旧正则缺陷态 A-B 反向验证。

    复选框翻转属实施进度，不该触发规格解锁；用 monkeypatch 把归一化正则换回
    修复前形态构造缺陷态，证明「指纹不变」这条断言在缺陷态必失败、正式态通过。
    """

    @staticmethod
    def make_pair(root: Path, tasks: str, tasks_flipped: str) -> tuple[Path, Path]:
        """构造仅复选框状态不同的两个 active change。"""
        a = make_change(root / "a", {**BASE_FILES, "tasks.md": tasks})
        b = make_change(root / "b", {**BASE_FILES, "tasks.md": tasks_flipped})
        return a, b

    def test_normalization_keeps_prefix_bytes_and_other_lines(self):
        """前缀字节原样保留、其它行不变，只有复选框被归一成 [ ]。"""
        data = NESTED_TASKS_FLIPPED.encode("utf-8")
        self.assertEqual(
            v.TASKS_CHECKBOX_RE.sub(rb"\1[ ]", data),
            NESTED_TASKS_NORMALIZED.encode("utf-8"),
            "reason=prefix_or_other_lines_must_be_byte_identical",
        )
        self.assertEqual(
            v.TASKS_CHECKBOX_RE.sub(rb"\1[ ]", NESTED_TASKS.encode("utf-8")),
            NESTED_TASKS_NORMALIZED.encode("utf-8"),
        )

    def test_nested_and_indented_flips_keep_fingerprint(self):
        """正式态：单层 / 缩进 / 双层复选框全部翻转，指纹 MUST 相同。"""
        with tempfile.TemporaryDirectory() as td:
            a, b = self.make_pair(Path(td), NESTED_TASKS, NESTED_TASKS_FLIPPED)
            self.assertEqual(v.spec_artifact_fingerprint(a), v.spec_artifact_fingerprint(b))

    def test_reverse_validation_old_regex_unlocks_spec_gate(self):
        """A-B 反向验证：同一对 change 换回旧正则后指纹 MUST 不同（误判解锁）。

        元断言证明「指纹相同」在缺陷态不成立，避免把恒真条件当验证。
        """
        with tempfile.TemporaryDirectory() as td:
            a, b = self.make_pair(Path(td), NESTED_TASKS, NESTED_TASKS_FLIPPED)
            with mock.patch.object(v, "TASKS_CHECKBOX_RE", OLD_CHECKBOX_RE):
                old_a = v.spec_artifact_fingerprint(a)
                old_b = v.spec_artifact_fingerprint(b)
            new_a = v.spec_artifact_fingerprint(a)
            new_b = v.spec_artifact_fingerprint(b)
            self.assertNotEqual(old_a, old_b, "reason=defect_state_must_unlock_spec_gate")
            self.assertEqual(new_a, new_b, "reason=fixed_state_must_hold_spec_gate")
            with self.assertRaises(AssertionError):
                self.assertNotEqual(new_a, new_b)

    def test_prefix_and_content_changes_still_change_fingerprint(self):
        """归一化不得放宽到内容 / 前缀：多一层列表前缀或改任务文字 MUST 变指纹。"""
        with tempfile.TemporaryDirectory() as td:
            a, _ = self.make_pair(Path(td), NESTED_TASKS, NESTED_TASKS_FLIPPED)
            c = make_change(Path(td) / "c", {
                **BASE_FILES,
                "tasks.md": NESTED_TASKS.replace("- - [ ] 2.1", "- - - [ ] 2.1"),
            })
            d = make_change(Path(td) / "d", {
                **BASE_FILES,
                "tasks.md": NESTED_TASKS.replace("1.1 single", "1.1 changed"),
            })
            base = v.spec_artifact_fingerprint(a)
            self.assertNotEqual(base, v.spec_artifact_fingerprint(c))
            self.assertNotEqual(base, v.spec_artifact_fingerprint(d))


class RuleDocSyncTests(unittest.TestCase):
    """`rule_doc_sync_check()` 的触发 / 豁免结构门禁单元测试。

    用临时目录 monkeypatch `CHANGES_DIR`，不触碰真实仓库 change。缺陷态
    （approved 玩法 change 缺 / 空同步小节）必判红，正常态与各豁免态必通过，
    构成「改坏验红」反向验证（形态①：测试内反例 + 元断言）。
    """

    BASE_MEMO = (
        "## 承重约束\n\n| # | 约束 | 锚 |\n|---|---|---|\n| C1 | x | `a:1` |\n\n"
        "## 拍板决策\n\n- P1 x.\n\n## 待确认项\n\n无.\n\n"
    )
    PLAY_DESIGN = "## Context\n\n玩法 change，依据 R4.1 / R8.6 实现。\n"
    INFA_DESIGN = "## Context\n\n纯工具链改动，无业务规则编号。\n"
    SYNC_SECTION = "## 规则文档同步\n\n- 触及 R4.1，覆盖对照已更新。\n"

    @staticmethod
    def _gate(status: str) -> str:
        return f"## 规格门\n\n- status: {status}\n- fingerprint: deadbeef\n"

    def check(self, design: str, memo: str) -> tuple[bool, str]:
        """在隔离的临时 active-change 目录跑一次门禁，返回 (结果, stderr)。"""
        with tempfile.TemporaryDirectory() as tmp:
            files = {
                "proposal.md": "## Why\n\nx\n",
                "design.md": design,
                "decision-memo.md": memo,
            }
            make_change(Path(tmp), files)
            err = io.StringIO()
            with mock.patch.object(v, "CHANGES_DIR", Path(tmp)), contextlib.redirect_stdout(
                io.StringIO()
            ), contextlib.redirect_stderr(err):
                result = v.rule_doc_sync_check()
        return result, err.getvalue()

    def test_approved_gameplay_missing_section_is_red(self):
        """缺陷态 A：approved 玩法 change 缺同步小节 MUST 判红（反向验红）。"""
        ok, err = self.check(self.PLAY_DESIGN, self.BASE_MEMO + self._gate("approved"))
        self.assertFalse(ok, "reason=missing_sync_section_must_fail")
        self.assertIn("missing section", err)

    def test_approved_gameplay_empty_section_is_red(self):
        """缺陷态 F：同步小节存在但为空 MUST 判红（反向验红）。"""
        ok, err = self.check(
            self.PLAY_DESIGN,
            self.BASE_MEMO + self._gate("approved") + "## 规则文档同步\n\n",
        )
        self.assertFalse(ok, "reason=empty_sync_section_must_fail")
        self.assertIn("is empty", err)

    def test_approved_gameplay_with_section_passes(self):
        """正常态 B：approved 玩法 change 含非空同步小节通过。"""
        ok, _ = self.check(
            self.PLAY_DESIGN,
            self.BASE_MEMO + self._gate("approved") + self.SYNC_SECTION,
        )
        self.assertTrue(ok)

    def test_pending_gameplay_is_exempt(self):
        """豁免态 C：pending 玩法 change 未过规格门，不要求收尾同步结论。"""
        ok, _ = self.check(self.PLAY_DESIGN, self.BASE_MEMO + self._gate("pending"))
        self.assertTrue(ok)

    def test_infra_change_is_exempt(self):
        """豁免态 D：design 无 R-x.y 的非玩法 change 不要求同步结论。"""
        ok, _ = self.check(self.INFA_DESIGN, self.BASE_MEMO + self._gate("approved"))
        self.assertTrue(ok)

    def test_omission_section_is_exempt(self):
        """豁免态 E：显式省略说明的 change 不要求同步结论。"""
        ok, _ = self.check(self.PLAY_DESIGN, "## 省略说明\n\n小改动省略。\n")
        self.assertTrue(ok)

    def test_reverse_validation_defect_vs_fixed(self):
        """反向验证（A-B）：同一 change 仅补 / 不补同步小节，缺陷态必红、修复态通过，
        并加元断言证明「缺陷态判红」这条断言本身在正式态不成立（非恒真门）。"""
        base = self.BASE_MEMO + self._gate("approved")
        red, _ = self.check(self.PLAY_DESIGN, base)
        green, _ = self.check(self.PLAY_DESIGN, base + self.SYNC_SECTION)
        self.assertFalse(red, "reason=defect_state_must_be_red")
        self.assertTrue(green, "reason=fixed_state_must_pass")
        with self.assertRaises(AssertionError):
            self.assertFalse(green, "reason=green_state_must_not_be_red")

    def test_real_repo_pending_change_adds_no_new_fail(self):
        """真实仓库：当前唯一 active change `p9-undead-foundation` 为 pending，
        门禁 MUST 豁免、判绿（不与规格门 fail-closed 信号叠加新红）。"""
        err = io.StringIO()
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(err):
            result = v.rule_doc_sync_check()
        self.assertTrue(result, err.getvalue())


class ValidateAllFallbackTests(unittest.TestCase):
    """全量门禁的 `openspec validate --all` 主 specs 兜底（R3）。"""

    def test_command_is_all_non_strict_and_cross_platform(self):
        """命令 MUST 含 `--all`、MUST NOT 含 `--strict`；两种 os.name 分支都要覆盖主 specs。"""
        cmd = v.openspec_validate_all_command()
        self.assertEqual(cmd[-1], "--all")
        self.assertNotIn("--strict", cmd)
        # 与单 change 校验共用同一平台前缀（Windows 经 cmd.exe，其余直调）。
        single = v.openspec_command("c1")
        self.assertEqual(cmd[:-1], single[:-1])
        with mock.patch.object(v.os, "name", "nt"):
            self.assertEqual(
                v.openspec_validate_all_command(),
                ["cmd", "/c", "openspec", "validate", "--all"],
            )
        with mock.patch.object(v.os, "name", "posix"):
            self.assertEqual(
                v.openspec_validate_all_command(),
                ["openspec", "validate", "--all"],
            )

    @staticmethod
    def _main_commands(fallback_override=None):
        """跑一遍 `main()`（外部子进程调用全部 mock），返回 `(退出码, 命令列表)`。

        `fallback_override` 非 None 时把兜底命令替换为该值，用于构造缺陷态：
        等价于让全量校验命令不再出现在 `main()` 的命令序列中（仍保留一次
        `run` 调用），其余检查一字不动。
        """
        with contextlib.ExitStack() as stack:
            run = stack.enter_context(mock.patch.object(v, "run", return_value=True))
            stack.enter_context(mock.patch.object(v, "active_change_names", return_value=[]))
            stack.enter_context(mock.patch.object(v, "asset_scan", return_value=True))
            stack.enter_context(mock.patch.object(v, "decision_memo_check", return_value=True))
            stack.enter_context(mock.patch.object(v, "spec_gate_check", return_value=True))
            stack.enter_context(mock.patch.object(v, "rule_doc_sync_check", return_value=True))
            stack.enter_context(contextlib.redirect_stdout(io.StringIO()))
            if fallback_override is not None:
                stack.enter_context(
                    mock.patch.object(
                        v, "openspec_validate_all_command", return_value=fallback_override
                    )
                )
            code = v.main()
        return code, [call.args[1] for call in run.call_args_list]

    def test_main_runs_validate_all_even_with_no_active_changes(self):
        """正式态：归档后 active change 为空，`main()` 仍 MUST 跑一条全量校验。

        精确匹配 `openspec_validate_all_command()` 的返回值，避免 `cargo fmt
        --all` 之类同样含 `--all` 字样的命令造成假阳性（B1 修复）。
        """
        code, commands = self._main_commands()
        self.assertEqual(code, 0)
        self.assertIn(
            v.openspec_validate_all_command(),
            commands,
            "reason=main_specs_not_validated_when_no_active_changes",
        )

    def test_reverse_validation_missing_fallback_is_caught(self):
        """反向验证（A-B，两遍都真实跑 `main()`）：摘除兜底后，同一条精确断言
        在缺陷态必失败、正式态通过，证明上一条测试不是恒真、缺陷态能被抓出。"""
        fallback = v.openspec_validate_all_command()
        # 正式态：含全量兜底。
        _, formal = self._main_commands()
        self.assertIn(fallback, formal)
        # 缺陷态：把兜底命令退化为空（等价于从调用链摘除），其余检查不变。
        _, broken = self._main_commands(fallback_override=[])
        self.assertNotIn(fallback, broken)
        # 元断言：正式态那条断言在缺陷态必然抛 AssertionError。
        with self.assertRaises(AssertionError):
            self.assertIn(fallback, broken)


class FailureSummaryTests(unittest.TestCase):
    """`main()` 失败项汇总 / 行缓冲的正式态与缺陷态回归（含反向验证）。

    外部子进程与函数型门禁全部用 mock 隔离，不执行真实 cargo / openspec；
    复用 `ValidateAllFallbackTests._main_commands` 的同款手法，按
    `run.call_args_list` 锁死命令列表与执行顺序。
    """

    # main() 在 active change 为空时的全部 run() 命令，列表顺序即执行顺序。
    EXPECTED_COMMANDS = [
        [sys.executable, "tools/scripts/check_encoding.py"],
        [sys.executable, "tools/scripts/check_code_budget.py"],
        [sys.executable, "tools/scripts/check_source_conventions.py"],
        [sys.executable, "tools/scripts/check_commit_messages.py"],
        ["cargo", "fmt", "--all", "--", "--check"],
        ["cargo", "test", "--workspace"],
        v.openspec_validate_all_command(),
        [sys.executable, "tools/scripts/check_porting_docs.py"],
        [sys.executable, "tools/scripts/check_analysis_docs.py"],
        [sys.executable, "tools/scripts/check_development_docs.py"],
    ]

    # 函数型门禁标签 -> 模块属性名，顺序与 main() 调用顺序一致。
    FUNCTION_GATES = (
        ("asset scan", "asset_scan"),
        ("decision memo", "decision_memo_check"),
        ("spec gate", "spec_gate_check"),
        ("rule doc sync", "rule_doc_sync_check"),
        ("analysis doc sync", "analysis_doc_sync_check"),
    )

    @classmethod
    def _run_main(cls, failing_labels=(), failing_gates=()):
        """跑一遍 `main()`，返回 (退出码, stdout, stderr, 命令列表)。

        `failing_labels` / `failing_gates` 指定要判红的项，其余全绿；用于构造
        正式态与各类缺陷态，不触碰真实仓库状态。
        """
        def fake_run(label, command):
            if label in failing_labels:
                print(f"[fail] {label}: exit 1", file=sys.stderr)
                return False
            return True

        with contextlib.ExitStack() as stack:
            run = stack.enter_context(mock.patch.object(v, "run", side_effect=fake_run))
            stack.enter_context(mock.patch.object(v, "active_change_names", return_value=[]))
            for label, attr in cls.FUNCTION_GATES:
                stack.enter_context(
                    mock.patch.object(v, attr, return_value=label not in failing_gates)
                )
            stack.enter_context(
                mock.patch.object(v, "development_doc_sync_hint", return_value=True)
            )
            out, err = io.StringIO(), io.StringIO()
            stack.enter_context(contextlib.redirect_stdout(out))
            stack.enter_context(contextlib.redirect_stderr(err))
            code = v.main()
        return code, out.getvalue(), err.getvalue(), [c.args[1] for c in run.call_args_list]

    @staticmethod
    def _summary_line(output: str) -> str | None:
        """取汇总行；不存在返回 None，供缺陷态反向验证使用。"""
        for line in output.splitlines():
            if line.startswith("failed_checks="):
                return line
        return None

    def test_green_main_has_no_failed_checks(self):
        """① 正式态全绿：stdout 含 `Verification OK`、退出 0、无 failed_checks=。"""
        code, out, err, commands = self._run_main()
        self.assertEqual(code, 0)
        self.assertIn("Verification OK", out)
        self.assertNotIn("failed_checks=", out + err)
        self.assertEqual(err, "")
        self.assertEqual(commands, self.EXPECTED_COMMANDS)

    def test_single_run_failure_reports_label(self):
        """② 缺陷态：单一 run() 失败 -> failed_checks=<label>，返回码仍 1。"""
        label = "cargo fmt"
        code, out, err, commands = self._run_main(failing_labels=(label,))
        self.assertEqual(code, 1)
        self.assertIn("Verification FAILED", err)
        self.assertEqual(self._summary_line(out + err), f"failed_checks={label}")
        self.assertIn(label, out + err)
        # 全部 check 仍跑完：命令列表与执行顺序一字不变。
        self.assertEqual(commands, self.EXPECTED_COMMANDS)

    def test_multiple_failures_follow_execution_order(self):
        """③ 多个 check 失败：汇总按执行顺序逗号连接，含 run 标签与函数型门禁名。"""
        code, out, err, commands = self._run_main(
            failing_labels=("cargo fmt", "cargo test"),
            failing_gates=("asset scan", "rule doc sync"),
        )
        # 执行顺序：cargo fmt / cargo test -> asset scan -> rule doc sync。
        expected = "failed_checks=cargo fmt,cargo test,asset scan,rule doc sync"
        self.assertEqual(code, 1)
        self.assertEqual(self._summary_line(out + err), expected)
        self.assertEqual(commands, self.EXPECTED_COMMANDS)
        # 汇总紧邻 Verification FAILED，CI 日志末尾直接可见。
        self.assertEqual(err.splitlines()[-2:], [expected, "Verification FAILED"])

    def test_long_run_label_is_kept_verbatim(self):
        """③ 补强：带左括号说明的长标签原样进汇总，不被截断或改名。"""
        label = "development docs (layout / frontmatter / index / dead links / homesource / no-asset)"
        code, out, err, _ = self._run_main(
            failing_labels=(label,), failing_gates=("spec gate",)
        )
        self.assertEqual(code, 1)
        self.assertEqual(self._summary_line(out + err), f"failed_checks={label},spec gate")

    def test_reverse_validation_missing_summary_is_caught(self):
        """④ A-B 反向验证：汇总退化成空串后，正式态断言族必失败（非恒真门）。"""
        _, out, err, _ = self._run_main(failing_labels=("cargo fmt",))
        self.assertEqual(self._summary_line(out + err), "failed_checks=cargo fmt")
        with mock.patch.object(v, "failure_summary", return_value=""):
            code, out_b, err_b, commands = self._run_main(failing_labels=("cargo fmt",))
        broken = out_b + err_b
        self.assertEqual(code, 1)  # 门禁语义不变：汇总缺失仍判红、仍返回 1
        self.assertEqual(commands, self.EXPECTED_COMMANDS)
        self.assertIn("Verification FAILED", broken)
        self.assertIsNone(self._summary_line(broken))
        # 元断言：②③ 的正式态断言在「没有汇总」的缺陷态必然抛 AssertionError。
        with self.assertRaises(AssertionError):
            self.assertIn("failed_checks=cargo fmt", broken)
        with self.assertRaises(AssertionError):
            self.assertEqual(self._summary_line(broken), "failed_checks=cargo fmt")

    def test_reverse_validation_green_assertion_family_is_not_vacuous(self):
        """④ 元断言：① 的 `assertNotIn` 断言族在全绿却凭空出汇总的缺陷态必失败。"""
        green_with_spurious_summary = "Verification OK\nfailed_checks=cargo fmt\n"
        self.assertIn("Verification OK", green_with_spurious_summary)
        with self.assertRaises(AssertionError):
            self.assertNotIn("failed_checks=", green_with_spurious_summary)

    def test_line_buffering_reconfigure_is_guarded(self):
        """行缓冲：支持 reconfigure 的文本流切成行缓冲，StringIO 跳过且不抛异常。"""
        class FakeStdout(io.StringIO):
            """CI 管道里的 TextIOWrapper 替身，只记录 reconfigure 调用。"""

            def __init__(self):
                super().__init__()
                self.calls = []

            def reconfigure(self, **kwargs):
                self.calls.append(kwargs)

        fake = FakeStdout()
        with contextlib.redirect_stdout(fake):
            v.enable_line_buffering()
        self.assertEqual(fake.calls, [{"line_buffering": True}])
        plain = io.StringIO()
        self.assertFalse(hasattr(plain, "reconfigure"))
        with contextlib.redirect_stdout(plain):
            v.enable_line_buffering()


if __name__ == "__main__":
    unittest.main()

#!/usr/bin/env python3
"""`dazhang.py` 的命令编排与只读自检单元测试。

本地入口：python -m unittest discover -s tools -p "test_*.py"
或：python tools/test_dazhang.py
所有输出为英文（日志/错误规则），注释与 docstring 中文。
"""

from __future__ import annotations

import contextlib
import io
import sys
import unittest
from unittest import mock

from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import dazhang as d


class CommandLayoutTests(unittest.TestCase):
    def test_build_defaults_to_workspace(self):
        """build 默认覆盖整个虚拟 workspace，不是某个 crate。"""
        with mock.patch.object(d, "require_tool", return_value=0), mock.patch.object(
            d, "run_command", return_value=0
        ) as run:
            args = d.build_parser().parse_args(["build"])
            self.assertEqual(d.cmd_build(args), 0)
            self.assertEqual(run.call_args.args[0], ["cargo", "build", "--workspace"])

    def test_build_package_and_release(self):
        """指定包时 SHALL NOT 再带 --workspace，--release 追加在末尾。"""
        with mock.patch.object(d, "require_tool", return_value=0), mock.patch.object(
            d, "run_command", return_value=0
        ) as run:
            args = d.build_parser().parse_args(["build", "-p", "w3-core", "--release"])
            d.cmd_build(args)
            self.assertEqual(
                run.call_args.args[0],
                ["cargo", "build", "-p", "w3-core", "--release"],
            )

    def test_nocapture_goes_after_separator(self):
        """--nocapture 是测试二进制参数，MUST 放在 `--` 之后。"""
        with mock.patch.object(d, "require_tool", return_value=0), mock.patch.object(
            d, "run_command", return_value=0
        ) as run:
            args = d.build_parser().parse_args(
                ["test", "-p", "w3-core", "--test", "determinism", "--nocapture"]
            )
            d.cmd_test(args)
            self.assertEqual(
                run.call_args.args[0],
                [
                    "cargo", "test", "-p", "w3-core", "--test", "determinism",
                    "--", "--nocapture",
                ],
            )

    def test_fmt_check_uses_cargo_fmt_check(self):
        """fmt --check 对齐提交前的 `cargo fmt --all -- --check` 口径。"""
        with mock.patch.object(d, "require_tool", return_value=0), mock.patch.object(
            d, "run_command", return_value=0
        ) as run:
            args = d.build_parser().parse_args(["fmt", "--check"])
            d.cmd_fmt(args)
            self.assertEqual(
                run.call_args.args[0], ["cargo", "fmt", "--all", "--", "--check"]
            )

    def test_check_requires_openspec_cli(self):
        """缺 openspec CLI 时给明确提示并返回 2，SHALL NOT 启动门禁。"""
        with mock.patch.object(d, "openspec_available", return_value=False), mock.patch.object(
            d, "run_command", return_value=0
        ) as run, contextlib.redirect_stdout(io.StringIO()):
            args = d.build_parser().parse_args(["check"])
            self.assertEqual(d.cmd_check(args), 2)
            run.assert_not_called()

    def test_check_forwards_to_verify_all(self):
        """check 只转发到 verify_all.py，MUST NOT 重写门禁逻辑。"""
        with mock.patch.object(d, "openspec_available", return_value=True), mock.patch.object(
            d, "run_command", return_value=0
        ) as run:
            args = d.build_parser().parse_args(["check"])
            d.cmd_check(args)
            self.assertEqual(run.call_args.args[0][-1], str(d.TOOLS / "verify_all.py"))

    def test_fingerprint_forwards_change_name(self):
        """fingerprint 子命令把 change 名透传给 --fingerprint。"""
        with mock.patch.object(d, "run_command", return_value=0) as run:
            args = d.build_parser().parse_args(["fingerprint", "p13-ability-full-roster"])
            d.cmd_fingerprint(args)
            self.assertEqual(run.call_args.args[0][-2:], ["--fingerprint", "p13-ability-full-roster"])


class ExportTests(unittest.TestCase):
    def test_defs_and_map_command_order(self):
        """导出按 defs → map 顺序构造，多归档按传入顺序保留覆盖语义。"""
        args = d.build_parser().parse_args(
            [
                "export", "--defs-mpq", "war3.mpq", "--defs-mpq", "War3Patch.mpq",
                "--map", "echoisles.w3x",
            ]
        )
        commands = d.export_commands(args)
        self.assertEqual(len(commands), 2)
        self.assertEqual(
            commands[0],
            [
                "cargo", "run", "-p", "w3-export", "--",
                "--mpq", "war3.mpq", "--mpq", "War3Patch.mpq",
                "--defs-dir", "local_data/tables",
            ],
        )
        self.assertEqual(commands[1][-4:], ["--map", "echoisles.w3x", "--map-dir", "local_data/maps/echoisles"])

    def test_dry_run_runs_nothing(self):
        """--dry-run 只列命令，SHALL NOT 启动 cargo 或写任何导出数据。"""
        args = d.build_parser().parse_args(
            ["export", "--map", "echoisles.w3x", "--dry-run"]
        )
        with mock.patch.object(d, "run_command", return_value=0) as run, mock.patch.object(
            d, "require_tool", return_value=0
        ) as require, contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(d.cmd_export(args), 0)
            run.assert_not_called()
            require.assert_not_called()
        self.assertIn("DRY-RUN export", out.getvalue())

    def test_empty_export_reports_usage_error(self):
        """没给任何来源时报错而非静默成功。"""
        args = d.build_parser().parse_args(["export"])
        with mock.patch.object(d, "run_command", return_value=0) as run, contextlib.redirect_stdout(
            io.StringIO()
        ):
            self.assertEqual(d.cmd_export(args), 2)
            run.assert_not_called()


class EntryPointTests(unittest.TestCase):
    def test_help_and_version_are_read_only(self):
        """--help / version / 无参调用都不触发外部命令；--help 由 argparse 以 SystemExit 收尾。"""
        with mock.patch.object(d, "run_command", return_value=0) as run, contextlib.redirect_stdout(
            io.StringIO()
        ) as out:
            self.assertEqual(d.main([]), 0)
            self.assertEqual(d.main(["version"]), 0)
            with self.assertRaises(SystemExit) as raised:
                d.main(["--help"])
            self.assertEqual(raised.exception.code, 0)
            run.assert_not_called()
        self.assertIn("doctor", out.getvalue())

    def test_doctor_is_read_only_and_returns_zero(self):
        """doctor 缺项只标 WARN，退出码仍为 0。"""
        with mock.patch.object(d, "tool_path", return_value=None), contextlib.redirect_stdout(
            io.StringIO()
        ) as out:
            self.assertEqual(d.doctor(), 0)
        self.assertIn("WARN", out.getvalue())

    def test_missing_command_returns_127(self):
        """外部命令不存在时给干净的英文错误与 127，不抛 traceback。"""
        with mock.patch.object(
            d.subprocess, "run", side_effect=FileNotFoundError
        ), contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(d.run_command(["definitely-not-a-tool"]), 127)
        self.assertIn("command not found", out.getvalue())


if __name__ == "__main__":
    unittest.main()

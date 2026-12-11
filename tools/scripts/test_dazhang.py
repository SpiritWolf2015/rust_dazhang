#!/usr/bin/env python3
"""`dazhang.py` 的命令编排与只读自检单元测试。

本地入口：python -m unittest discover -s tools/scripts -p "test_*.py"
或：python tools/scripts/test_dazhang.py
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
        """build 默认覆盖整个虚拟 workspace，且默认走低影响模式。"""
        with mock.patch.object(d, "require_tool", return_value=0), mock.patch.object(
            d, "light_jobs", return_value=4
        ), mock.patch.object(d, "run_command", return_value=0) as run, contextlib.redirect_stdout(
            io.StringIO()
        ):
            args = d.build_parser().parse_args(["build"])
            self.assertEqual(d.cmd_build(args), 0)
            self.assertEqual(
                run.call_args.args[0], ["cargo", "build", "--workspace", "-j", "4"]
            )
            self.assertTrue(run.call_args.kwargs["low_impact"])

    def test_build_package_and_release(self):
        """指定包时 SHALL NOT 再带 --workspace，--release 追加在 -j 之前。"""
        with mock.patch.object(d, "require_tool", return_value=0), mock.patch.object(
            d, "light_jobs", return_value=4
        ), mock.patch.object(d, "run_command", return_value=0) as run, contextlib.redirect_stdout(
            io.StringIO()
        ):
            args = d.build_parser().parse_args(["build", "-p", "w3-core", "--release"])
            d.cmd_build(args)
            self.assertEqual(
                run.call_args.args[0],
                ["cargo", "build", "-p", "w3-core", "--release", "-j", "4"],
            )

    def test_nocapture_goes_after_separator(self):
        """-j 属 cargo 参数区，MUST 排在 `--` 之前；--nocapture 排在 `--` 之后。"""
        with mock.patch.object(d, "require_tool", return_value=0), mock.patch.object(
            d, "light_jobs", return_value=4
        ), mock.patch.object(d, "run_command", return_value=0) as run, contextlib.redirect_stdout(
            io.StringIO()
        ):
            args = d.build_parser().parse_args(
                ["test", "-p", "w3-core", "--test", "determinism", "--nocapture"]
            )
            d.cmd_test(args)
            self.assertEqual(
                run.call_args.args[0],
                [
                    "cargo", "test", "-p", "w3-core", "--test", "determinism",
                    "-j", "4", "--", "--nocapture",
                ],
            )
            self.assertTrue(run.call_args.kwargs["low_impact"])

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


class LightBuildTests(unittest.TestCase):
    def test_full_speed_has_no_job_cap(self):
        """--full-speed 恢复 cargo 默认并发与正常优先级，SHALL NOT 追加 -j。"""
        with mock.patch.object(d, "require_tool", return_value=0), mock.patch.object(
            d, "run_command", return_value=0
        ) as run, contextlib.redirect_stdout(io.StringIO()):
            args = d.build_parser().parse_args(["build", "--full-speed"])
            d.cmd_build(args)
            self.assertEqual(run.call_args.args[0], ["cargo", "build", "--workspace"])
            self.assertFalse(run.call_args.kwargs["low_impact"])

    def test_explicit_light_matches_default(self):
        """--light 是默认值的显式写法，两者命令完全一致。"""
        with mock.patch.object(d, "require_tool", return_value=0), mock.patch.object(
            d, "light_jobs", return_value=4
        ), mock.patch.object(d, "run_command", return_value=0) as run, contextlib.redirect_stdout(
            io.StringIO()
        ):
            args = d.build_parser().parse_args(["build", "--light"])
            d.cmd_build(args)
            self.assertEqual(
                run.call_args.args[0], ["cargo", "build", "--workspace", "-j", "4"]
            )
            self.assertTrue(run.call_args.kwargs["low_impact"])

    def test_jobs_override_in_light_mode(self):
        """--jobs 覆盖自动算出的并行数，但保留低优先级。"""
        with mock.patch.object(d, "require_tool", return_value=0), mock.patch.object(
            d, "run_command", return_value=0
        ) as run, contextlib.redirect_stdout(io.StringIO()):
            args = d.build_parser().parse_args(["build", "--jobs", "2"])
            d.cmd_build(args)
            self.assertEqual(
                run.call_args.args[0], ["cargo", "build", "--workspace", "-j", "2"]
            )
            self.assertTrue(run.call_args.kwargs["low_impact"])

    def test_jobs_in_full_speed_mode(self):
        """全速模式下 --jobs 仍可显式指定并发数，但不降低优先级。"""
        with mock.patch.object(d, "require_tool", return_value=0), mock.patch.object(
            d, "run_command", return_value=0
        ) as run, contextlib.redirect_stdout(io.StringIO()):
            args = d.build_parser().parse_args(["build", "--full-speed", "--jobs", "8"])
            d.cmd_build(args)
            self.assertEqual(
                run.call_args.args[0], ["cargo", "build", "--workspace", "-j", "8"]
            )
            self.assertFalse(run.call_args.kwargs["low_impact"])

    def test_non_positive_jobs_rejected(self):
        """非正数并发数直接报参数错误，SHALL NOT 启动 cargo。"""
        with mock.patch.object(d, "require_tool", return_value=0), mock.patch.object(
            d, "run_command", return_value=0
        ) as run, contextlib.redirect_stdout(io.StringIO()):
            args = d.build_parser().parse_args(["build", "--jobs", "0"])
            self.assertEqual(d.cmd_build(args), 2)
            run.assert_not_called()

    def test_modes_are_mutually_exclusive(self):
        """--light 与 --full-speed 互斥，由 argparse 以退出码 2 拒绝。"""
        with mock.patch.object(sys, "stderr", io.StringIO()):
            with self.assertRaises(SystemExit) as raised:
                d.build_parser().parse_args(["build", "--light", "--full-speed"])
        self.assertEqual(raised.exception.code, 2)

    def test_light_jobs_scaling(self):
        """预留一半逻辑 CPU 且封顶 MAX_LIGHT_JOBS，单核机器仍允许 1 个单元。"""
        for cpu, expected in ((1, 1), (2, 1), (4, 2), (8, 4), (16, 4), (64, 4)):
            with mock.patch.object(d.os, "cpu_count", return_value=cpu):
                self.assertEqual(d.light_jobs(), expected)
        with mock.patch.object(d.os, "cpu_count", return_value=None):
            self.assertEqual(d.light_jobs(), 1)

    def test_windows_uses_priority_class(self):
        """Windows 用 BELOW_NORMAL_PRIORITY_CLASS，不用 POSIX 的 nice。"""
        with mock.patch.object(d.os, "name", "nt"), mock.patch.object(
            d.subprocess, "BELOW_NORMAL_PRIORITY_CLASS", 0x4000, create=True
        ):
            self.assertEqual(d.low_impact_kwargs(), {"creationflags": 0x4000})

    def test_posix_uses_nice_preexec(self):
        """POSIX 用 preexec_fn 提高 nice 值，不传 Windows 专属参数。"""
        with mock.patch.object(d.os, "name", "posix"):
            kwargs = d.low_impact_kwargs()
        self.assertIs(kwargs["preexec_fn"], d.lower_priority)
        self.assertNotIn("creationflags", kwargs)

    def test_run_command_forwards_low_impact_kwargs(self):
        """run_command 把优先级参数透传给 subprocess.run，不改 argv。"""
        with mock.patch.object(
            d, "low_impact_kwargs", return_value={"creationflags": 0x4000}
        ), mock.patch.object(
            d.subprocess, "run", return_value=mock.Mock(returncode=0)
        ) as run, contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(d.run_command(["cargo", "build"], low_impact=True), 0)
        self.assertEqual(run.call_args.args[0], ["cargo", "build"])
        self.assertEqual(run.call_args.kwargs["creationflags"], 0x4000)


class LightTestTests(unittest.TestCase):
    def test_test_defaults_to_low_impact(self):
        """test 默认走低影响模式，与 build 同口径。"""
        with mock.patch.object(d, "require_tool", return_value=0), mock.patch.object(
            d, "light_jobs", return_value=4
        ), mock.patch.object(d, "run_command", return_value=0) as run, contextlib.redirect_stdout(
            io.StringIO()
        ):
            args = d.build_parser().parse_args(["test"])
            self.assertEqual(d.cmd_test(args), 0)
            self.assertEqual(
                run.call_args.args[0], ["cargo", "test", "--workspace", "-j", "4"]
            )
            self.assertTrue(run.call_args.kwargs["low_impact"])

    def test_test_full_speed_has_no_job_cap(self):
        """test --full-speed 恢复 cargo 默认并发与正常优先级。"""
        with mock.patch.object(d, "require_tool", return_value=0), mock.patch.object(
            d, "run_command", return_value=0
        ) as run, contextlib.redirect_stdout(io.StringIO()):
            args = d.build_parser().parse_args(["test", "--full-speed"])
            d.cmd_test(args)
            self.assertEqual(run.call_args.args[0], ["cargo", "test", "--workspace"])
            self.assertFalse(run.call_args.kwargs["low_impact"])

    def test_test_explicit_light_matches_default(self):
        """--light 是默认值的显式写法，两者命令一致。"""
        with mock.patch.object(d, "require_tool", return_value=0), mock.patch.object(
            d, "light_jobs", return_value=4
        ), mock.patch.object(d, "run_command", return_value=0) as run, contextlib.redirect_stdout(
            io.StringIO()
        ):
            args = d.build_parser().parse_args(["test", "--light"])
            d.cmd_test(args)
            self.assertEqual(
                run.call_args.args[0], ["cargo", "test", "--workspace", "-j", "4"]
            )
            self.assertTrue(run.call_args.kwargs["low_impact"])

    def test_test_jobs_override(self):
        """--jobs 覆盖自动算出的并行数，低优先级仍保留。"""
        with mock.patch.object(d, "require_tool", return_value=0), mock.patch.object(
            d, "run_command", return_value=0
        ) as run, contextlib.redirect_stdout(io.StringIO()):
            args = d.build_parser().parse_args(["test", "--jobs", "2"])
            d.cmd_test(args)
            self.assertEqual(
                run.call_args.args[0], ["cargo", "test", "--workspace", "-j", "2"]
            )
            self.assertTrue(run.call_args.kwargs["low_impact"])

    def test_test_full_speed_with_jobs(self):
        """全速模式下 --jobs 仍可显式指定，但 SHALL NOT 降低优先级。"""
        with mock.patch.object(d, "require_tool", return_value=0), mock.patch.object(
            d, "run_command", return_value=0
        ) as run, contextlib.redirect_stdout(io.StringIO()):
            args = d.build_parser().parse_args(["test", "--full-speed", "--jobs", "8"])
            d.cmd_test(args)
            self.assertEqual(
                run.call_args.args[0], ["cargo", "test", "--workspace", "-j", "8"]
            )
            self.assertFalse(run.call_args.kwargs["low_impact"])

    def test_test_non_positive_jobs_rejected(self):
        """非正数并发数直接报参数错误，SHALL NOT 启动 cargo。"""
        with mock.patch.object(d, "require_tool", return_value=0), mock.patch.object(
            d, "run_command", return_value=0
        ) as run, contextlib.redirect_stdout(io.StringIO()):
            args = d.build_parser().parse_args(["test", "--jobs", "0"])
            self.assertEqual(d.cmd_test(args), 2)
            run.assert_not_called()

    def test_test_modes_are_mutually_exclusive(self):
        """--light 与 --full-speed 互斥，由 argparse 以退出码 2 拒绝。"""
        with mock.patch.object(sys, "stderr", io.StringIO()):
            with self.assertRaises(SystemExit) as raised:
                d.build_parser().parse_args(["test", "--light", "--full-speed"])
        self.assertEqual(raised.exception.code, 2)

    def test_build_and_test_share_speed_defaults(self):
        """build / test 复用同一套参数定义，默认值与可选项 MUST 一致。"""
        parser = d.build_parser()
        build = parser.parse_args(["build"])
        test = parser.parse_args(["test"])
        self.assertEqual(build.speed, "light")
        self.assertEqual(test.speed, "light")
        self.assertIsNone(build.jobs)
        self.assertIsNone(test.jobs)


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

    def test_smoke_strips_remainder_separator(self):
        """argparse.REMAINDER 会保留分隔用的 `--`，夹具不认识它，MUST 剥掉。"""
        with mock.patch.object(d, "run_command", return_value=0) as run:
            args = d.build_parser().parse_args(["smoke", "--", "--windows", "1"])
            d.cmd_smoke(args)
            argv = run.call_args.args[0]
            self.assertEqual(argv[1], str(d.TOOLS / "lan_smoke.py"))
            self.assertEqual(argv[2:], ["--windows", "1"])

    def test_missing_command_returns_127(self):
        """外部命令不存在时给干净的英文错误与 127，不抛 traceback。"""
        with mock.patch.object(
            d.subprocess, "run", side_effect=FileNotFoundError
        ), contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(d.run_command(["definitely-not-a-tool"]), 127)
        self.assertIn("command not found", out.getvalue())


if __name__ == "__main__":
    unittest.main()

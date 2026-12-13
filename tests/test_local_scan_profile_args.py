from __future__ import annotations

import importlib.util
import sys
import unittest
from contextlib import redirect_stderr
from io import StringIO
from pathlib import Path

SCRIPT_PATH = Path(__file__).parents[1] / "scripts" / "local_go_scan_memory.py"
SPEC = importlib.util.spec_from_file_location("local_go_scan_memory", SCRIPT_PATH)
if SPEC is None or SPEC.loader is None:
    raise RuntimeError(f"could not load {SCRIPT_PATH}")
PROFILE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = PROFILE
SPEC.loader.exec_module(PROFILE)


class ScanProfileArgsTests(unittest.TestCase):
    def parse(self, *args: str):
        return PROFILE._parse_args(list(args))

    def assert_parse_error(self, *args: str) -> None:
        with redirect_stderr(StringIO()), self.assertRaises(SystemExit) as raised:
            self.parse(*args)
        self.assertEqual(raised.exception.code, 2)

    def test_accepts_engine_scoped_scan(self) -> None:
        args = self.parse(
            "--source",
            "dev",
            "--schema",
            "revenue",
            "--engine",
            "pyiceberg",
            "--full",
        )

        self.assertEqual(args.source, "dev")
        self.assertEqual(args.schema, ["revenue"])
        self.assertEqual(args.engine, "pyiceberg")
        self.assertFalse(args.all_schemas)

    def test_accepts_explicit_all_schemas_scan(self) -> None:
        args = self.parse("--source", "dev", "--all-schemas", "--full")

        self.assertTrue(args.all_schemas)
        self.assertEqual(args.schema, [])

    def test_requires_source(self) -> None:
        self.assert_parse_error("--schema", "revenue", "--full")

    def test_requires_explicit_schema_scope(self) -> None:
        self.assert_parse_error("--source", "dev", "--full")

    def test_rejects_conflicting_schema_scope(self) -> None:
        self.assert_parse_error(
            "--source",
            "dev",
            "--schema",
            "revenue",
            "--all-schemas",
            "--full",
        )

    def test_requires_full_scan_to_avoid_daily_skip_bias(self) -> None:
        self.assert_parse_error("--source", "dev", "--schema", "revenue")

    def test_rejects_nonpositive_sample_interval(self) -> None:
        self.assert_parse_error(
            "--source",
            "dev",
            "--schema",
            "revenue",
            "--full",
            "--interval",
            "0",
        )

    def test_rejects_negative_parallelism(self) -> None:
        self.assert_parse_error(
            "--source",
            "dev",
            "--schema",
            "revenue",
            "--full",
            "--parallel",
            "-1",
        )


if __name__ == "__main__":
    unittest.main()

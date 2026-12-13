from __future__ import annotations

from pathlib import Path

from cryo.domain.enums import (
    CAPACITY_DEFER_REASON_PREFIXES,
    CostPrecision,
    EngineType,
    Grade,
    JobStatus,
    JobStepStatus,
    Mode,
    OperationType,
    PartitionTransform,
    PredicateCapability,
    Priority,
)
from cryo.planner.guardrails import CORRECT_ORDER, MODE_DESCRIPTIONS, mode_operation_values

CONTRACTS = Path(__file__).resolve().parents[1] / "contracts"
RUST_ENUMS = {
    "OperationType": OperationType,
    "EngineType": EngineType,
    "Mode": Mode,
    "PartitionTransform": PartitionTransform,
    "PredicateCapability": PredicateCapability,
    "Priority": Priority,
    "Grade": Grade,
    "CostPrecision": CostPrecision,
    "JobStatus": JobStatus,
    "JobStepStatus": JobStepStatus,
}


def _contract_lines(name: str) -> list[str]:
    return [line for line in (CONTRACTS / name).read_text(encoding="utf-8").splitlines() if line]


def test_python_enum_values_match_shared_rust_contract() -> None:
    expected = {
        enum_name: values.split(",")
        for enum_name, values in (
            line.split("\t", maxsplit=1) for line in _contract_lines("domain_enum_values.tsv")
        )
    }
    actual = {
        enum_name: [member.value for member in enum_type]
        for enum_name, enum_type in RUST_ENUMS.items()
    }
    assert expected == actual


def test_python_maintenance_order_matches_shared_rust_contract() -> None:
    assert _contract_lines("maintenance_operation_order.txt") == [
        operation.value for operation in CORRECT_ORDER
    ]


def test_python_mode_operations_match_shared_rust_contract() -> None:
    expected = {
        mode_name: operations.split(",")
        for mode_name, operations in (
            line.split("\t", maxsplit=1) for line in _contract_lines("mode_operations.tsv")
        )
    }
    assert expected == {mode.value: mode_operation_values(mode) for mode in Mode}


def test_python_mode_descriptions_match_shared_rust_contract() -> None:
    expected = {
        mode_name: description
        for mode_name, description in (
            line.split("\t", maxsplit=1) for line in _contract_lines("mode_descriptions.tsv")
        )
    }
    assert expected == {mode.value: MODE_DESCRIPTIONS[mode] for mode in Mode}


def test_python_capacity_defer_prefixes_match_shared_rust_contract() -> None:
    assert _contract_lines("capacity_defer_reason_prefixes.txt") == list(
        CAPACITY_DEFER_REASON_PREFIXES
    )

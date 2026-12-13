use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownEnumValue {
    enum_name: &'static str,
    value: String,
}

impl UnknownEnumValue {
    fn new(enum_name: &'static str, value: &str) -> Self {
        Self {
            enum_name,
            value: value.to_owned(),
        }
    }

    pub fn enum_name(&self) -> &'static str {
        self.enum_name
    }

    pub fn value(&self) -> &str {
        &self.value
    }
}

impl fmt::Display for UnknownEnumValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "unknown {}: {}", self.enum_name, self.value)
    }
}

impl Error for UnknownEnumValue {}

macro_rules! string_enum {
    ($name:ident { $($variant:ident => $value:literal),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $($variant),+
        }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $value),+
                }
            }
        }

        impl TryFrom<&str> for $name {
            type Error = UnknownEnumValue;

            fn try_from(value: &str) -> Result<Self, Self::Error> {
                match value {
                    $($value => Ok(Self::$variant),)+
                    unknown => Err(UnknownEnumValue::new(stringify!($name), unknown)),
                }
            }
        }
    };
}

string_enum! {
    OperationType {
        ExpireSnapshots => "expire_snapshots",
        RemoveOrphanFiles => "remove_orphan_files",
        ConvertEqualityDeletes => "convert_equality_deletes",
        ConvertDeletes => "convert_deletes",
        Optimize => "optimize",
        OptimizeManifests => "optimize_manifests",
        ComputeStatistics => "compute_statistics",
        RewritePositionDeletes => "rewrite_position_deletes",
        ExpireData => "expire_data",
        MigratePartitionSpec => "migrate_partition_spec",
        SetTableProperties => "set_table_properties",
    }
}

string_enum! {
    EngineType {
        Trino => "trino",
        SparkEmr => "spark_emr",
        Native => "native",
        Flink => "flink",
    }
}

string_enum! {
    Mode {
        Light => "light",
        Standard => "standard",
        Deep => "deep",
        ManifestOnly => "manifest_only",
    }
}

string_enum! {
    PartitionTransform {
        Identity => "identity",
        Day => "day",
        Month => "month",
        Year => "year",
        Bucket => "bucket",
        Unpartitioned => "unpartitioned",
        Unsupported => "unsupported",
    }
}

string_enum! {
    PredicateCapability {
        BasicComparison => "basic_comparison",
        BucketFilter => "bucket_filter",
    }
}

string_enum! {
    Priority {
        High => "HIGH",
        Medium => "MEDIUM",
        Low => "LOW",
    }
}

string_enum! {
    Grade {
        A => "A",
        B => "B",
        C => "C",
        D => "D",
        F => "F",
    }
}

string_enum! {
    CostPrecision {
        Heuristic => "heuristic",
        Metadata => "metadata",
        StorageTruth => "storage_truth",
    }
}

string_enum! {
    JobStatus {
        Queued => "queued",
        Admitted => "admitted",
        Running => "running",
        Succeeded => "succeeded",
        Failed => "failed",
        Skipped => "skipped",
        Deferred => "deferred",
        Partial => "partial",
    }
}

string_enum! {
    JobStepStatus {
        Started => "started",
        Succeeded => "succeeded",
        Failed => "failed",
        Skipped => "skipped",
    }
}

pub type UnknownOperationType = UnknownEnumValue;

pub const CORRECT_ORDER: [OperationType; 10] = [
    OperationType::ConvertEqualityDeletes,
    OperationType::ConvertDeletes,
    OperationType::RewritePositionDeletes,
    OperationType::MigratePartitionSpec,
    OperationType::Optimize,
    OperationType::ComputeStatistics,
    OperationType::OptimizeManifests,
    OperationType::ExpireData,
    OperationType::ExpireSnapshots,
    OperationType::RemoveOrphanFiles,
];

static LIGHT_OPERATIONS: [OperationType; 2] = [
    OperationType::ExpireData,
    OperationType::ExpireSnapshots,
];

static STANDARD_OPERATIONS: [OperationType; 7] = [
    OperationType::ConvertEqualityDeletes,
    OperationType::ConvertDeletes,
    OperationType::RewritePositionDeletes,
    OperationType::Optimize,
    OperationType::ComputeStatistics,
    OperationType::ExpireData,
    OperationType::ExpireSnapshots,
];

static DEEP_OPERATIONS: [OperationType; 9] = [
    OperationType::ConvertEqualityDeletes,
    OperationType::ConvertDeletes,
    OperationType::RewritePositionDeletes,
    OperationType::Optimize,
    OperationType::ComputeStatistics,
    OperationType::OptimizeManifests,
    OperationType::ExpireData,
    OperationType::ExpireSnapshots,
    OperationType::RemoveOrphanFiles,
];

static MANIFEST_ONLY_OPERATIONS: [OperationType; 1] = [OperationType::OptimizeManifests];

impl Mode {
    pub const fn operations(self) -> &'static [OperationType] {
        match self {
            Self::Light => &LIGHT_OPERATIONS,
            Self::Standard => &STANDARD_OPERATIONS,
            Self::Deep => &DEEP_OPERATIONS,
            Self::ManifestOnly => &MANIFEST_ONLY_OPERATIONS,
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::Light => "Expires old snapshots and data only. No rewrites.",
            Self::Standard => "Compacts small files and resolves deletes, then expires snapshots.",
            Self::Deep => {
                "Standard plus manifest rewrite and orphan-file cleanup, both gated by thresholds and a per-table cadence."
            }
            Self::ManifestOnly => "Rewrites manifests only. Snapshots are not expired.",
        }
    }
}

pub const RECOMMENDED_MODE: Mode = Mode::Deep;

pub fn mode_operation_values(mode: Mode) -> Vec<&'static str> {
    mode.operations()
        .iter()
        .map(|operation| operation.as_str())
        .collect()
}

pub fn canonical_rank(operation: &str) -> usize {
    CORRECT_ORDER
        .iter()
        .position(|known| known.as_str() == operation)
        .unwrap_or(CORRECT_ORDER.len())
}

pub fn canonical_order_phrase() -> String {
    let operations = CORRECT_ORDER
        .iter()
        .map(|operation| operation.as_str())
        .collect::<Vec<_>>()
        .join(" → ");
    format!("recommended order is {operations}")
}

/// Stable-sort operation names into the canonical maintenance order.
///
/// Entries with the same rank keep their input order. Unknown and non-maintenance operation
/// names sink to the end, matching the Python planner's stable sort behavior.
pub fn sort_operations_canonically<T>(operations: &[T]) -> Vec<T>
where
    T: AsRef<str> + Clone,
{
    let mut sorted = operations.to_vec();
    sorted.sort_by_key(|operation| canonical_rank(<T as AsRef<str>>::as_ref(operation)));
    sorted
}

/// Return warnings for operations requested out of canonical maintenance order.
///
/// Unknown operation names are errors; known operations that are intentionally outside
/// `CORRECT_ORDER` (for example, `set_table_properties`) do not participate in the ordering.
pub fn validate_operation_order<T>(operations: &[T]) -> Result<Vec<String>, UnknownOperationType>
where
    T: AsRef<str>,
{
    let mut warnings = Vec::new();
    let mut last_index: Option<usize> = None;

    for operation in operations {
        let operation = OperationType::try_from(<T as AsRef<str>>::as_ref(operation))?;
        let Some(index) = CORRECT_ORDER.iter().position(|known| *known == operation) else {
            continue;
        };

        if last_index.is_some_and(|previous| index < previous) {
            warnings.push(format!(
                "Operation {} should run after earlier maintenance steps; {}.",
                operation.as_str(),
                canonical_order_phrase()
            ));
        }
        last_index = Some(last_index.map_or(index, |previous| previous.max(index)));
    }

    Ok(warnings)
}

pub fn is_safe_manual_sequence<T>(operations: &[T]) -> Result<bool, UnknownOperationType>
where
    T: AsRef<str>,
{
    Ok(validate_operation_order(operations)?.is_empty())
}

pub const CAPACITY_DEFER_REASON_PREFIXES: [&str; 3] = [
    "metastore_capacity:",
    "native_cluster_capacity",
    "fleet_admission_rate_cap",
];

pub fn is_capacity_defer_reason(error: Option<&str>) -> bool {
    error.is_some_and(|error| {
        CAPACITY_DEFER_REASON_PREFIXES
            .iter()
            .any(|prefix| error.starts_with(*prefix))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enum_values(enum_name: &str) -> Vec<&'static str> {
        match enum_name {
            "OperationType" => OperationType::ALL.iter().map(|value| value.as_str()).collect(),
            "EngineType" => EngineType::ALL.iter().map(|value| value.as_str()).collect(),
            "Mode" => Mode::ALL.iter().map(|value| value.as_str()).collect(),
            "PartitionTransform" => PartitionTransform::ALL
                .iter()
                .map(|value| value.as_str())
                .collect(),
            "PredicateCapability" => PredicateCapability::ALL
                .iter()
                .map(|value| value.as_str())
                .collect(),
            "Priority" => Priority::ALL.iter().map(|value| value.as_str()).collect(),
            "Grade" => Grade::ALL.iter().map(|value| value.as_str()).collect(),
            "CostPrecision" => CostPrecision::ALL.iter().map(|value| value.as_str()).collect(),
            "JobStatus" => JobStatus::ALL.iter().map(|value| value.as_str()).collect(),
            "JobStepStatus" => JobStepStatus::ALL.iter().map(|value| value.as_str()).collect(),
            unknown => panic!("unknown enum fixture: {unknown}"),
        }
    }

    #[test]
    fn enum_wire_values_match_shared_contract() {
        let fixtures = include_str!("../../../contracts/domain_enum_values.tsv")
            .lines()
            .collect::<Vec<_>>();
        assert_eq!(fixtures.len(), 10);

        for fixture in fixtures {
            let (enum_name, expected_values) = fixture.split_once('\t').unwrap();
            assert_eq!(enum_values(enum_name).join(","), expected_values);
        }
    }

    #[test]
    fn every_enum_wire_value_round_trips() {
        for value in OperationType::ALL.iter().copied() {
            assert_eq!(OperationType::try_from(value.as_str()).unwrap(), value);
        }
        for value in EngineType::ALL.iter().copied() {
            assert_eq!(EngineType::try_from(value.as_str()).unwrap(), value);
        }
        for value in Mode::ALL.iter().copied() {
            assert_eq!(Mode::try_from(value.as_str()).unwrap(), value);
        }
        for value in PartitionTransform::ALL.iter().copied() {
            assert_eq!(PartitionTransform::try_from(value.as_str()).unwrap(), value);
        }
        for value in PredicateCapability::ALL.iter().copied() {
            assert_eq!(PredicateCapability::try_from(value.as_str()).unwrap(), value);
        }
        for value in Priority::ALL.iter().copied() {
            assert_eq!(Priority::try_from(value.as_str()).unwrap(), value);
        }
        for value in Grade::ALL.iter().copied() {
            assert_eq!(Grade::try_from(value.as_str()).unwrap(), value);
        }
        for value in CostPrecision::ALL.iter().copied() {
            assert_eq!(CostPrecision::try_from(value.as_str()).unwrap(), value);
        }
        for value in JobStatus::ALL.iter().copied() {
            assert_eq!(JobStatus::try_from(value.as_str()).unwrap(), value);
        }
        for value in JobStepStatus::ALL.iter().copied() {
            assert_eq!(JobStepStatus::try_from(value.as_str()).unwrap(), value);
        }
    }

    #[test]
    fn unknown_enum_value_identifies_the_contract_that_rejected_it() {
        let error = OperationType::try_from("unknown_operation").unwrap_err();
        assert_eq!(error.enum_name(), "OperationType");
        assert_eq!(error.value(), "unknown_operation");
    }

    #[test]
    fn canonical_order_matches_shared_contract() {
        let expected = include_str!("../../../contracts/maintenance_operation_order.txt")
            .lines()
            .collect::<Vec<_>>();
        let actual = CORRECT_ORDER
            .iter()
            .map(|operation| operation.as_str())
            .collect::<Vec<_>>();

        assert_eq!(actual, expected);
        assert_eq!(OperationType::ALL.len(), 11);
        assert_eq!(canonical_rank("set_table_properties"), CORRECT_ORDER.len());
        assert_eq!(canonical_rank("future_operation"), CORRECT_ORDER.len());
    }

    #[test]
    fn mode_operations_match_shared_contract() {
        let fixtures = include_str!("../../../contracts/mode_operations.tsv")
            .lines()
            .collect::<Vec<_>>();
        assert_eq!(fixtures.len(), Mode::ALL.len());

        for fixture in fixtures {
            let (mode_value, expected_operations) = fixture.split_once('\t').unwrap();
            let mode = Mode::try_from(mode_value).unwrap();
            assert_eq!(mode_operation_values(mode).join(","), expected_operations);
        }

        assert_eq!(RECOMMENDED_MODE, Mode::Deep);
    }

    #[test]
    fn mode_descriptions_match_shared_contract() {
        let fixtures = include_str!("../../../contracts/mode_descriptions.tsv")
            .lines()
            .collect::<Vec<_>>();
        assert_eq!(fixtures.len(), Mode::ALL.len());

        for fixture in fixtures {
            let (mode_value, expected_description) = fixture.split_once('\t').unwrap();
            let mode = Mode::try_from(mode_value).unwrap();
            assert_eq!(mode.description(), expected_description);
        }
    }

    #[test]
    fn defer_reason_prefixes_match_shared_contract() {
        let expected = include_str!("../../../contracts/capacity_defer_reason_prefixes.txt")
            .lines()
            .collect::<Vec<_>>();
        assert_eq!(CAPACITY_DEFER_REASON_PREFIXES.as_slice(), expected.as_slice());
    }

    #[test]
    fn stable_sort_keeps_same_rank_and_unknown_items_in_input_order() {
        let operations = [
            "future_operation",
            "optimize",
            "optimize",
            "convert_deletes",
            "set_table_properties",
        ];
        assert_eq!(
            sort_operations_canonically(&operations),
            vec![
                "convert_deletes",
                "optimize",
                "optimize",
                "future_operation",
                "set_table_properties",
            ]
        );
    }

    #[test]
    fn operation_order_validation_matches_maintenance_safety_rules() {
        let canonical = CORRECT_ORDER.map(|operation| operation.as_str());
        assert!(validate_operation_order(&canonical).unwrap().is_empty());
        assert!(is_safe_manual_sequence(&["optimize", "expire_snapshots"]).unwrap());
        assert!(!is_safe_manual_sequence(&["expire_snapshots", "optimize"]).unwrap());
        assert!(
            validate_operation_order(&["optimize", "set_table_properties"])
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            validate_operation_order(&["unknown_operation"])
                .unwrap_err()
                .value(),
            "unknown_operation"
        );

        let warnings = validate_operation_order(&["expire_snapshots", "optimize"]).unwrap();
        assert_eq!(warnings.len(), 1);
        assert_eq!(
            warnings[0],
            format!(
                "Operation optimize should run after earlier maintenance steps; {}.",
                canonical_order_phrase()
            )
        );
    }

    #[test]
    fn capacity_defer_reason_prefixes_are_shared() {
        assert!(!is_capacity_defer_reason(None));
        assert!(!is_capacity_defer_reason(Some("")));
        assert!(is_capacity_defer_reason(Some("metastore_capacity:https://catalog")));
        assert!(is_capacity_defer_reason(Some("native_cluster_capacity:busy")));
        assert!(is_capacity_defer_reason(Some("fleet_admission_rate_cap")));
        assert!(!is_capacity_defer_reason(Some("worker_capacity")));
    }

    #[test]
    fn mode_descriptions_are_stable_operator_copy() {
        assert_eq!(Mode::Light.description(), "Expires old snapshots and data only. No rewrites.");
        assert_eq!(
            Mode::Standard.description(),
            "Compacts small files and resolves deletes, then expires snapshots."
        );
        assert_eq!(
            Mode::Deep.description(),
            "Standard plus manifest rewrite and orphan-file cleanup, both gated by thresholds and a per-table cadence."
        );
        assert_eq!(
            Mode::ManifestOnly.description(),
            "Rewrites manifests only. Snapshots are not expired."
        );
    }
}

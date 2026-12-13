# RFC: Benchmark-led, selective Rust adoption

## Status

**Direction clarified 2026-12-13:** use Rust where a measured CPU- or memory-bound hot path justifies
it; do not rewrite the entire application for language uniformity. The Rust workspace currently has
only a small, non-production domain-contract slice. No production service or maintenance write has
moved to Rust.

## Problem

Rust can improve throughput or memory use for some workloads, but changing languages does not itself
make an application faster. Cryo spends substantial time waiting on S3/object storage, catalogs,
Trino/Spark, PostgreSQL, and Redis. A Rust rewrite of those I/O-bound paths could add deployment,
compatibility, and maintenance risk without improving end-to-end latency.

Correctness is especially important in Iceberg writes. The existing Go engine uses upstream
`iceberg-go` for atomic COW/MOR commits. The earlier Rust engine was removed after correctness and
feature gaps, and the current Rust Iceberg implementation has not passed Cryo's write-path parity
suite. Do not revive that path just because Rust is the target language.

## Decision

Treat Rust as an optimization tool, not a repository-wide requirement:

- **Keep** the React/TypeScript UI. Browser rendering and DOM/network waits are not established
  Rust bottlenecks; a Rust/WASM rewrite has no demonstrated end-to-end benefit.
- **Keep** the Python/FastAPI control plane, SQLAlchemy persistence, Redis queueing, and scheduling
  unless profiling shows a specific CPU- or memory-bound path whose cost matters to users.
- **Keep** the Go native Iceberg engine for production writes while it provides the supported atomic
  COW/MOR commit path. Do not replace it until a Rust implementation has the required capabilities,
  correctness parity, and a representative performance win.
- **Consider Rust** for isolated, measurable compute-heavy kernels or services (for example, a
  proven metadata/Parquet processing hotspot). Keep database/catalog transactions and write
  ownership in the existing safe implementation unless there is a separately validated reason to
  move them.
- Do not extend `cryo-domain` by porting more ordinary business logic solely for language
  consistency. Its current enum/contract slice is scaffolding, not a product speedup; expand it only
  when a measured Rust component needs those types.

## Evidence and current gaps

- `docs/native-go-compaction-throughput.md` records a local MinIO loop and a CPU profile dominated by
  Parquet encode/decode, statistics, compression, and memory movement. The published loop's small
  fixtures are useful for tuning but are **not** a Rust-vs-Go comparison or production-scale proof.
- The Go engine already has profiling hooks (`CRYO_ENGINE_PPROF_DIR`) and bounded-memory/throughput
  tests. Use them before proposing a rewrite of compaction.
- The scanner can use PyIceberg or Go `scan-stats`; profile both on the same source/table shape
  before considering a third Rust implementation. `scripts/local_go_scan_memory.py` accepts
  `--engine go` or `--engine pyiceberg` and records elapsed time, process/child CPU (the child
  total includes its `ps`/`pgrep` RSS-monitor helpers), and sampled RSS. This compares only the
  metadata-walk option: health scoring and cost analysis remain Python. It persists scan results
  to PostgreSQL, so use a disposable local database and non-production catalog. Its summary
  counts are not an output-parity check.
- No representative Rust benchmark or end-to-end Rust Iceberg write conformance result exists yet.
  Until it does, no claim that Rust is faster for Cryo is supported.

## Benchmark protocol

1. **Choose representative inputs.** Include dense COW and MOR compaction, delete-heavy tables,
   large manifest/file-count tables, and a representative catalog scan. Use the existing MinIO
   throughput fixtures for controlled runs and at least one production-shaped workload before
   making a deployment claim.
2. **Hold conditions constant.** Compare the same data, catalog, storage endpoint, CPU/memory limits,
   concurrency, and cache state. Separate cold and warm runs; do not compare WAN S3 with local MinIO.
3. **Measure end-to-end and the suspected hot path.** Record wall time, user/system CPU, peak RSS,
   bytes/files processed, object-store requests/bytes, commit conflicts/retries, and output
   correctness. Distinguish time spent in Cryo from time spent waiting on external engines/services.
4. **Build only a narrow Rust prototype.** Keep the current implementation as the oracle and fallback.
   For an isolated kernel, compare identical inputs/outputs before integrating it; account for FFI or
   subprocess serialization and startup overhead.
5. **Adoption gate.** Require a repeatable improvement of at least 15% in the targeted CPU or peak-RSS
   metric **and** at least 10% in the representative end-to-end wall time or compute cost, with no
   correctness/SLO regression and no material increase in object-store requests. If the win does not
   clear this gate, keep the existing implementation and do not port that component.
6. **Cut over safely.** Use a feature flag or per-component routing, retain an immediate rollback, and
   ensure exactly one implementation owns each Iceberg write. Shadow comparisons are read-only.

## Conditional work sequence

1. Keep the current Cargo workspace and shared contracts as a small harness; they are not a reason to
   migrate more code.
2. Establish comparable profiles for scanner engines and the Go native compactor using the existing
   fixtures and profiling hooks.
3. Pick the best measured hot path. If none is materially CPU/memory-bound, stop Rust runtime work
   there and optimize the existing implementation or external I/O path instead.
4. Prototype only that hot path in Rust, then run differential and end-to-end correctness tests.
5. Integrate and deploy only if the benchmark and correctness gates pass. Reassess other components
   independently; there is no requirement that they eventually move to Rust.

## Non-negotiable safety gates

- Preserve partition predicates exactly; never broaden a planned rewrite scope.
- Preserve GB-budgeted chunking, bounded memory, retry/idempotency, concurrency controls, and audit
  results for any execution path.
- A Rust engine must not report success for an operation it only analyzed or skipped.
- COW/MOR writes must prove atomic commit behavior, delete-file correctness, conflict handling,
  checkpoint/resume behavior where used, and S3-compatible storage behavior before production routing.
- Keep Trino and Spark SQL generation separate; do not move their network-bound execution to Rust
  without measured benefit.

## Out of scope

A wholesale Rust conversion of the UI, API, control plane, database layer, shell scripts, or every
Python/Go module is explicitly out of scope unless new measurements establish a concrete benefit.
Documentation, Helm/Kubernetes YAML, SQL assets, and CSS are not required to be Rust.

## Compatibility

Existing Python, Go, and TypeScript components remain authoritative until an individual Rust slice
passes its gates. Existing API, PostgreSQL schema, Redis job contracts, and operational behavior stay
unchanged. Rust changes are additive; a failed experiment can be disabled or removed without
migrating the rest of Cryo.

## Alternatives

- **Big-bang Rust rewrite:** rejected; it creates broad correctness and rollout risk without proving
  end-to-end speed gains.
- **Rewrite the UI/API for language uniformity:** rejected; neither is currently shown to be a CPU or
  memory bottleneck.
- **Replace the Go Iceberg writer immediately:** rejected; the current Rust path has not met the
  atomic write/correctness requirements, and no representative Rust-vs-Go benchmark exists.

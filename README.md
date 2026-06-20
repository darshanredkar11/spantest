# mgtg — Mathematical Graph-Based Testing & Gap Analysis

**mgtg** is a static analysis suite that models code as mathematical state spaces to surface memory risks, complexity hotspots, logic gaps, and computation issues in Python and JavaScript codebases.

```
mgtg v0.1.0 | Analysis ID: a1b2c3d4
Files scanned: 12 | Findings: 47 | Health: 0.72
  3 errors  28 warnings  16 info

📄 src/payment.py (python): health 0.85
  ⚠ [MGTG-C000] src/payment.py:1 — Cyclomatic complexity is 12 (threshold: 10)
  ℹ [MGTG-G002] src/payment.py:24 — Deep conditional chain at line 24 (depth 5)
```

## Quick Start

```bash
# Install
cargo install mgtg

# Scan a file
mgtg scan src/app.py

# Scan a directory with JSON output (for agents)
mgtg scan src/ --json

# Quiet mode — just the score
mgtg scan src/ --quiet

# Filter by severity
mgtg scan src/ --min-severity error
```

## Commands

| Command | Description |
|---|---|
| `mgtg scan <path>` | Scan a file or directory |
| `mgtg scan <path> --json` | Machine-readable JSON output |
| `mgtg scan <path> --quiet` | One-line summary |
| `mgtg scan <path> --min-severity error` | Errors only |

### Disable specific analyzers

```bash
mgtg scan src/ --no-memory       # Skip memory analysis
mgtg scan src/ --no-complexity   # Skip complexity analysis
mgtg scan src/ --no-gaps         # Skip gap analysis
mgtg scan src/ --no-computation  # Skip computation analysis
```

## Library API (for agents/LLMs)

```rust
use mgtg::{Config, analyze, health_score};

// Full analysis
let result = analyze("./src", None)?;
println!("Health: {}", result.summary.overall_health);

// Quick health score
let score = health_score("./src/payment.py")?;
```

## Analyzers

| Analyzer | What it detects | Code |
|---|---|---|
| **Memory** | Resource leaks, escaped references, closure captures | `MGTG-M0xx` |
| **Complexity** | High cyclomatic/cognitive complexity, deep nesting | `MGTG-C0xx` |
| **Gaps** | Missing branches, unhandled null paths, deep chains | `MGTG-G0xx` |
| **Computation** | Deep loop nests, recursive functions | `MGTG-P0xx` |

## Architecture

```
Source files → Tree-sitter AST → Common IR → Graph Layer (CFG, DataFlow, RefGraph, FSM)
                                                          ↓
                                              Analysis Engine
                                              ┌─ Memory Analyzer
                                              ├─ Complexity Analyzer
                                              ├─ Gaps Analyzer
                                              └─ Computation Analyzer
                                                          ↓
                                                   JSON Output
```

## License

Apache 2.0

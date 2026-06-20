# Contributing to mgtg

## Development Setup

```bash
# Clone and build
git clone https://github.com/mgtg/mgtg
cd mgtg
cargo build

# Run tests
cargo test

# Test a fixture
cargo run -- scan tests/fixtures/payment.py
```

## Project Structure

```
src/
├── main.rs              # CLI entry (clap)
├── lib.rs               # Public API
├── ir.rs                # IR types (IrNode, Finding, Metrics)
├── config.rs            # Configuration
├── findings.rs          # Finding helpers
├── output.rs            # JSON/pretty/quiet formatters
├── scanner.rs           # Orchestration
├── parser/
│   ├── mod.rs           # Parser trait, detection
│   ├── python.rs        # Python → IR
│   └── javascript.rs    # JS → IR
├── graph/
│   ├── mod.rs           # Graph types
│   ├── cfg.rs           # CFG builder + complexity
│   ├── dataflow.rs      # Def-use chains
│   ├── refgraph.rs      # Reference graph
│   └── fsm.rs           # Resource FSM
└── analysis/
    ├── mod.rs           # Analyzer trait
    ├── complexity.rs    # McCabe + cognitive
    ├── gaps.rs          # Branch gaps
    ├── computation.rs   # Loop/recursion
    └── memory.rs        # Escape analysis + FSM
```

## Adding a New Analyzer

1. Create `src/analysis/<name>.rs` implementing the `Analyzer` trait
2. Register in `src/analysis/mod.rs`
3. Add `Config` field in `src/config.rs`
4. Wire up in `src/scanner.rs`
5. Add finding IDs to `IR` table
6. Write tests in `tests/fixtures/` + `tests/integration.rs`

## Commit Convention

We follow [Conventional Commits](https://www.conventionalcommits.org/):

```
feat: add Python ternary expression parsing
fix: handle nested closures correctly
docs: update WHITEPAPER references
test: add complex_conditional fixture
```

## Pull Request Process

1. Run `cargo test` — all tests must pass
2. Run `cargo build` — no warnings
3. Add test fixtures for new features
4. Update CHANGELOG.md
5. Open PR against `main`

# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] — 2026-06-20

### Added

- **Python parser** — tree-sitter based AST parsing for Python source files
  - Function extraction with parameters
  - Conditional (if/elif/else) detection
  - Loop detection (for/while)
  - Resource allocation detection (open(), connect())
  - Return statement tracking
- **JavaScript parser** — tree-sitter based AST parsing for JS/JSX/MJS source files
  - Function and method extraction
  - Conditional detection (if/else, ternary)
  - Loop detection (for/while/do-while)
  - Closure/arrow function capture detection
  - Resource allocation detection (open(), connect())
  - Member call detection (file.close(), socket.disconnect())
- **Graph layer**
  - Control Flow Graph (CFG) builder
  - Data Flow analysis with def-use chains
  - Reference/Ownership graph builder
  - Resource State Machine (FSM) for open→close pairing
- **Memory Analyzer** — detects:
  - Escaped resources (allocated but never released)
  - Escaped references via closure/return/global assignment
  - Closure variable captures
- **Complexity Analyzer** — computes:
  - Cyclomatic complexity (McCabe)
  - Cognitive complexity (nesting-weighted)
  - Nesting depth
- **Gaps Analyzer** — detects:
  - Missing branches (conditionals without else)
  - Unhandled null/undefined paths
  - Deep conditional chains
- **Computation Analyzer** — detects:
  - Deep loop nests (>2)
  - Recursive functions
- **CLI** — `mgtg scan <path>` with `--json`, `--quiet`, `--min-severity` flags
- **Library API** — `mgtg::analyze()` and `mgtg::health_score()` for agent/LLM integration
- **JSON output** — structured findings with severity, location, and graph references
- **Severity filtering** — error/warning/info tiers with configurable thresholds
- **Documentation** — README, CHANGELOG, WHITEPAPER, CONTRIBUTING, LICENSE

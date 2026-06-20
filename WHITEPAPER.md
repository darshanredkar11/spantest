# mgtg: Mathematical Static Analysis for Automated Weakness Detection

## 1. Abstract

We present **mgtg**, a static analysis framework that models source code as mathematical graphs to automatically surface memory safety risks, complexity hotspots, logic gaps, and computational inefficiencies. Unlike existing tools that rely on pattern matching or heuristic rules, mgtg constructs formal graph representations — Control Flow Graphs (CFG), Data Flow Graphs, Reference/Ownership Graphs, and Resource Finite State Machines — and applies established graph-theoretic algorithms to derive actionable findings. The framework targets Python and JavaScript codebases with a Rust CLI and a library API designed for integration with LLM-based coding agents.

## 2. Introduction

Existing static analysis tools (Pylint, ESLint, SonarQube, CodeQL) fall into two camps: rule-based linters that detect superficial patterns, and query-based analyzers that require expert-crafted queries. Neither approach scales well to the kind of deep structural analysis needed for memory leak prediction, complexity-driven refactoring guidance, or gap analysis in branching logic.

mgtg addresses this gap by **modeling code as a mathematical object** — specifically, as a collection of directed graphs with formal semantics — and applying graph algorithms to extract insights that are:
- **Deterministic** — same input always produces same output
- **Explainable** — every finding traces to a specific graph property
- **Composable** — findings from different analyzers combine into a unified health score
- **Agent-friendly** — structured JSON output designed for LLM consumption

## 3. Mathematical Foundation

### 3.1 Control Flow Graphs as Directed Graphs

A Control Flow Graph (CFG) is a directed graph _G = (V, E)_ where each vertex _v ∈ V_ represents a basic block (a maximal sequence of straight-line code), and each edge _(u, v) ∈ E_ represents a possible transfer of control from block _u_ to block _v_.

For a program with _P_ connected components, **McCabe's Cyclomatic Complexity** is:

$$M = E - N + 2P$$

where _E = |E|_, _N = |V|_. This gives the number of linearly independent paths through the program [McCabe 1976].

### 3.2 Data Flow Analysis as Reaching Definitions

We compute def-use chains using a standard iterative data flow analysis:

$$IN[b] = \bigcup_{p \in pred(b)} OUT[p]$$

$$OUT[b] = GEN[b] \cup (IN[b] - KILL[b])$$

where _GEN[b]_ is the set of variables defined in block _b_, and _KILL[b]_ is the set of variables redefined elsewhere. A variable is **live** at program point _p_ if there exists a path from _p_ to a use of that variable that does not redefine it [Aho, Sethi, Ullman 1986].

### 3.3 Reference Graphs as Directed Acyclic Approximations

We construct a reference graph _R = (V, E)_ where vertices are variables and a directed edge _a → b_ means variable _a_ holds a reference to _b_. A variable _v_ **escapes** its defining scope if there exists a path from _v_ to a return statement, a closure capture, or a global assignment [Blanchet 2003].

Formally, the closure of escapes:

$$Escape(v) = \{ u \in V \mid v \rightarrow^* u \land (u \in Returns \cup Captures \cup Globals) \}$$

### 3.4 Resource State Machines as Finite Automata

Each resource (file handle, socket, lock) is modeled as a deterministic finite automaton with states:

$$Q = \{Allocated, Opened, Closed, Released, Disconnected, Leaked\}$$

and transition function _δ: Q × Event → Q_. A resource is flagged as leaked if it reaches end-of-scope in any state other than _Closed_, _Released_, or _Disconnected_ [DeLine & Fahndrich 2001].

### 3.5 Cognitive Complexity

Following Campbell [2018], cognitive complexity assigns nesting-weighted increments:

$$Cog = \sum_{c \in Conditionals} (1 + depth(c)) + \sum_{l \in Loops} (2 + depth(l))$$

where _depth(x)_ is the nesting depth of construct _x_ within the enclosing function.

### 3.6 Nesting Depth

Nesting depth measures the maximum depth of nested control structures:

$$Depth_{max} = \max_{n \in Nodes} depth(n)$$

where _depth(n)_ is 0 for top-level statements and increases by 1 for each enclosing Conditional or Loop.

## 4. Algorithm Descriptions

### 4.1 CFG Construction from Tree-sitter CST

1. Parse source using tree-sitter into a Concrete Syntax Tree (CST)
2. Walk the CST to produce an Intermediate Representation (IR) of nodes
3. Flatten function bodies into a linear sequence
4. Split at Conditional and Loop nodes to form basic blocks
5. Connect blocks with True/False/Unconditional edges

### 4.2 Variable Liveness via Data Flow Equations

1. Walk the IR to collect definitions and uses for each variable
2. Mark variables as live at exit if they appear in return statements or are used after definition
3. Compute transitive liveness through def-use chains

### 4.3 Escape Detection via Reference Graph Reachability

1. For each assignment `target = source`, add edge `target → source` in the reference graph
2. Mark variables reaching return statements, closures, or global assignments as escaped
3. Compute transitive closure: if _a_ escapes and _b → a_, then _b_ also escapes
4. Flag escaped resources (file handles, sockets, connections) as memory risks

### 4.4 Resource Pairing via FSM Accepting States

1. Identify allocation sites (open, connect, acquire calls)
2. Create FSM for each resource in state `Allocated`
3. Walk the IR to find pairing operations (close, disconnect, release)
4. Transition the FSM on each pairing operation
5. Any resource not in an accepting terminal state at end-of-scope is flagged as leaked

### 4.5 Branch Gap Detection via CFG Reachability

1. For each Conditional, check if both then and else branches exist
2. For null-checking predicates (involving null, undefined, None), verify both branches handle the case
3. Flag conditionals with empty branches as missing handler gaps
4. Flag chains of conditionals at depth ≥ 4 as deep conditional chains

## 5. Design Decisions & Trade-offs

### 5.1 Variable/Scope Level vs. Heap Object Graph

We analyze at the variable/scope level rather than constructing a full heap object graph (Andersen-style points-to analysis). This is a deliberate trade-off: variable/scope analysis is polynomial while full heap analysis is exponential in the worst case. We gain speed and scalability at the cost of precision for complex heap-manipulating code.

### 5.2 Path-Sensitive vs. Path-Insensitive

Our analysis is path-insensitive: we consider all paths through the program without tracking which specific predicate combinations are feasible. Path-sensitive analysis (with constraint solving) would reduce false positives but at significant computational cost. We accept higher false positive rates in exchange for tractability.

### 5.3 Limiting False Positives

We provide three mechanisms for managing false positives:

- **Tiered severity** — users filter by minimum severity (`--min-severity`)
- **Inline suppressions** — `# mgtg-ignore` or `// mgtg-ignore`
- **Pattern allowlist** — `.mgtgignore` file for suppressing rule patterns

## 6. Evaluation Criteria

We measure success along four dimensions:

1. **Detection rate** — fraction of known issues (from benchmark suites) correctly identified
2. **False positive rate** — fraction of flagged issues that are not true problems
3. **Coverage** — breadth of issue types detected across memory, complexity, gaps, computation
4. **Performance** — analysis time per KLOC (thousand lines of code)

## 7. Related Work

| Tool | Approach | Limitations |
|---|---|---|
| **Infer** (Facebook) | Separation logic, bi-abduction | Java/C/ObjC only, heavy |
| **CodeQL** (GitHub) | QL query language | Requires expert query writing |
| **SonarQube** | Rule-based + cognitive complexity | No memory/escape analysis |
| **Semgrep** | Pattern matching | No graph-based analysis |
| **Pylint / ESLint** | AST-based linting | Surface-level, no data flow |
| **mgtg** | Graph-based mathematical analysis | Python/JS only (Phase 1) |

## 8. Future Research Directions

- **Rust analysis** — leverage Rust's ownership model for precise memory analysis of Rust codebases
- **Constraint solving** — path-sensitive analysis with Z3 or similar SMT solver integration
- **State graph visualization** — graphical output of CFG, reference graphs, and resource FSMs
- **Historical trend analysis** — track health scores across git history to identify regressions
- **Autofix generation** — LLM-driven patch generation guided by mgtg's structured findings

## 9. References

1. McCabe, T. J. (1976). A Complexity Measure. *IEEE Transactions on Software Engineering*, SE-2(4), 308–320.
2. Aho, A. V., Sethi, R., & Ullman, J. D. (1986). *Compilers: Principles, Techniques, and Tools*. Addison-Wesley.
3. Blanchet, B. (2003). Escape Analysis for Java: Theory and Practice. *ACM Transactions on Programming Languages and Systems*, 25(6), 713–775.
4. DeLine, R., & Fahndrich, M. (2001). Enforcing High-Level Protocols in Low-Level Software. *Proceedings of the ACM SIGPLAN Conference on Programming Language Design and Implementation*.
5. Campbell, G. (2018). Cognitive Complexity: A New Way to Measure Understandability. *SonarSource White Paper*.
6. Shivers, O. (1991). Control-Flow Analysis of Higher-Order Languages. *PhD Thesis, Carnegie Mellon University*.
7. Tarjan, R. (1972). Depth-First Search and Linear Graph Algorithms. *SIAM Journal on Computing*, 1(2), 146–160.

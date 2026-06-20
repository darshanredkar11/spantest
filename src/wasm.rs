use wasm_bindgen::prelude::*;
use crate::parser::Parser;
use crate::parser::{python::PythonParser, javascript::JsParser};
use crate::ir::{AnalysisFile, FuncSignature, AllocSite, IrNode};
use crate::graph::cfg::build_cfg;
use crate::graph::dataflow::build_def_use;
use crate::graph::refgraph::build_ref_graph;
use crate::graph::Graphs;
use crate::analysis::complexity::ComplexityAnalyzer;
use crate::analysis::gaps::GapsAnalyzer;
use crate::analysis::computation::ComputationAnalyzer;
use crate::analysis::memory::MemoryAnalyzer;
use crate::analysis::Analyzer;
use crate::findings::compute_health_score;
use crate::ir::{AnalysisResult, AnalysisSummary, Metrics};

#[wasm_bindgen]
pub fn analyze_code(source: &str, language: &str) -> String {
    let (nodes, _lang) = match language {
        "python" => (PythonParser::parse(source), "python"),
        "javascript" => (JsParser::parse(source), "javascript"),
        _ => return r#"{"error":"unsupported language"}"#.to_string(),
    };

    let cfg = build_cfg(&nodes);
    let def_use = build_def_use(&nodes);
    let ref_graph = build_ref_graph(&nodes);
    let graphs = Graphs { cfg, def_use, ref_graph };

    let mut findings = Vec::new();
    let mut metrics = Metrics::default();
    let file_name = format!("source.{}", if language == "python" { "py" } else { "js" });

    let complexity = ComplexityAnalyzer;
    let f = complexity.analyze(&nodes, &graphs, &file_name);
    metrics.cyclomatic_max = crate::graph::cfg::cyclomatic_complexity_from_ir(&nodes);
    metrics.cognitive_max = crate::graph::cfg::cognitive_complexity(&nodes);
    metrics.nesting_depth_max = crate::graph::cfg::nesting_depth(&nodes);
    findings.extend(f);

    let gaps = GapsAnalyzer;
    let f = gaps.analyze(&nodes, &graphs, &file_name);
    metrics.missing_branches = f.iter().filter(|ff| ff.subtype == "missing_branch").count();
    metrics.unhandled_null_paths = f.iter().filter(|ff| ff.subtype == "unhandled_null_path").count();
    findings.extend(f);

    let computation = ComputationAnalyzer;
    let f = computation.analyze(&nodes, &graphs, &file_name);
    metrics.loop_nest_max = crate::analysis::computation::max_loop_nesting(&nodes);
    findings.extend(f);

    let memory = MemoryAnalyzer;
    let f = memory.analyze(&nodes, &graphs, &file_name);
    metrics.resource_risks = f.iter().filter(|ff| ff.severity == "error").count();
    metrics.closure_captures = f.iter().filter(|ff| ff.subtype == "closure_capture").count();
    findings.extend(f);

    let metrics_inner = metrics.clone();
    let health_score = compute_health_score(&metrics, &findings);

    let mut functions = Vec::new();
    let mut alloc_sites = Vec::new();
    let mut closure_count = 0;
    let mut loop_count = 0;
    extract_metadata(&nodes, &mut functions, &mut alloc_sites, &mut closure_count, &mut loop_count);

    let result = AnalysisResult {
        version: env!("CARGO_PKG_VERSION").to_string(),
        analysis_id: String::new(),
        config: std::collections::HashMap::new(),
        files: vec![AnalysisFile {
            path: file_name,
            language: language.to_string(),
            functions,
            nodes: vec![],
            alloc_sites,
            findings,
            metrics: metrics_inner,
            health_score,
            closure_count,
            loop_count,
            recursion_count: 0,
        }],
        summary: AnalysisSummary {
            total_files: 1,
            total_findings: 0,
            errors: 0,
            warnings: 0,
            info: 0,
            overall_health: health_score,
        },
    };

    serde_json::to_string(&result).unwrap_or_else(|_| "{}".to_string())
}

fn extract_metadata(
    nodes: &[IrNode],
    functions: &mut Vec<FuncSignature>,
    alloc_sites: &mut Vec<AllocSite>,
    closure_count: &mut usize,
    loop_count: &mut usize,
) {
    for node in nodes {
        match node {
            IrNode::Function { name, params, body, .. } => {
                functions.push(FuncSignature {
                    name: name.clone(),
                    params: params.clone(),
                    line: node.line(),
                });
                extract_metadata(body, functions, alloc_sites, closure_count, loop_count);
            }
            IrNode::Closure { body, .. } => {
                *closure_count += 1;
                extract_metadata(body, functions, alloc_sites, closure_count, loop_count);
            }
            IrNode::Alloc { target, resource, line } => {
                alloc_sites.push(AllocSite {
                    target: target.clone(),
                    resource: resource.clone(),
                    line: *line,
                    paired: vec![],
                    escaped: false,
                });
            }
            IrNode::Loop { body, .. } => {
                *loop_count += 1;
                extract_metadata(body, functions, alloc_sites, closure_count, loop_count);
            }
            IrNode::Conditional { then_branch, else_branch, .. } => {
                extract_metadata(then_branch, functions, alloc_sites, closure_count, loop_count);
                extract_metadata(else_branch, functions, alloc_sites, closure_count, loop_count);
            }
            _ => {}
        }
    }
}

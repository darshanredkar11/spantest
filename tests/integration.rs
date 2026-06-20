use mgtg::config::{Config, OutputFormat, SeverityFilter};

#[test]
fn test_scan_payment_py() {
    let config = Config::default();
    let scanner = mgtg::scanner::Scanner::new(config);
    let result = scanner
        .analyze("tests/fixtures/payment.py")
        .expect("Failed to scan payment.py");
    assert_eq!(result.summary.total_files, 1);
    let file = &result.files[0];
    assert_eq!(file.language, "python");
    // Should have 3 conditionals → cyclomatic 4, cognitive 3, nesting 1
    assert!(
        file.metrics.cyclomatic_max >= 4,
        "Expected cyclomatic >= 4, got {}",
        file.metrics.cyclomatic_max
    );
    assert!(file.health_score > 0.0);
}

#[test]
fn test_scan_unclosed_file() {
    let config = Config::default();
    let scanner = mgtg::scanner::Scanner::new(config);
    let result = scanner
        .analyze("tests/fixtures/unclosed_file.py")
        .expect("Failed to scan unclosed_file.py");

    let memory_findings: Vec<_> = result
        .files
        .iter()
        .flat_map(|f| &f.findings)
        .filter(|f| f.category == "memory")
        .collect();

    assert!(
        !memory_findings.is_empty(),
        "Expected memory findings for unclosed file"
    );
}

#[test]
fn test_scan_leaky_closure_js() {
    let config = Config::default();
    let scanner = mgtg::scanner::Scanner::new(config);
    let result = scanner
        .analyze("tests/fixtures/leaky_closure.js")
        .expect("Failed to scan leaky_closure.js");

    // The function-in-function creates potential closure captures
    let has_inner_function = result
        .files
        .iter()
        .flat_map(|f| &f.functions)
        .any(|func| func.name == "handler");
    assert!(has_inner_function, "Expected inner function 'handler' to be found");
}

#[test]
fn test_scan_nested_loops_js() {
    let config = Config::default();
    let scanner = mgtg::scanner::Scanner::new(config);
    let result = scanner
        .analyze("tests/fixtures/nested_loops.js")
        .expect("Failed to scan nested_loops.js");

    let computation_findings: Vec<_> = result
        .files
        .iter()
        .flat_map(|f| &f.findings)
        .filter(|f| f.category == "computation")
        .collect();

    assert!(
        !computation_findings.is_empty(),
        "Expected computation findings for nested loops"
    );
}

#[test]
fn test_scan_complex_conditional() {
    let config = Config {
        gaps: true,
        complexity: true,
        ..Config::default()
    };
    let scanner = mgtg::scanner::Scanner::new(config);
    let result = scanner
        .analyze("tests/fixtures/complex_conditional.py")
        .expect("Failed to scan complex_conditional.py");

    // Should have deep nesting, high cyclomatic complexity
    assert!(
        result.files[0].metrics.nesting_depth_max >= 4,
        "Expected nesting >= 4, got {}",
        result.files[0].metrics.nesting_depth_max
    );
    assert!(
        result.files[0].metrics.cyclomatic_max >= 5,
        "Expected cyclomatic >= 5, got {}",
        result.files[0].metrics.cyclomatic_max
    );
}

#[test]
fn test_json_output() {
    let config = Config {
        output_format: OutputFormat::Json,
        ..Config::default()
    };
    let scanner = mgtg::scanner::Scanner::new(config);
    let output = scanner
        .scan_path("tests/fixtures/payment.py")
        .expect("Failed to scan with JSON output");
    let parsed: serde_json::Value =
        serde_json::from_str(&output).expect("Output should be valid JSON");
    assert_eq!(parsed["summary"]["total_files"], 1);
}

#[test]
fn test_quiet_output() {
    let config = Config {
        output_format: OutputFormat::Quiet,
        ..Config::default()
    };
    let scanner = mgtg::scanner::Scanner::new(config);
    let output = scanner
        .scan_path("tests/fixtures/payment.py")
        .expect("Failed to scan with quiet output");
    assert!(!output.is_empty());
}

#[test]
fn test_severity_filter() {
    let config = Config {
        min_severity: SeverityFilter::Error,
        ..Config::default()
    };
    let scanner = mgtg::scanner::Scanner::new(config);
    let result = scanner
        .analyze("tests/fixtures/unclosed_file.py")
        .expect("Failed to scan with severity filter");
    let has_warnings: bool = result
        .files
        .iter()
        .flat_map(|f| &f.findings)
        .any(|f| f.severity == "warning");
    assert!(!has_warnings, "Should not have warnings with error-only filter");
}

#[test]
fn test_library_api() {
    let result = mgtg::analyze("tests/fixtures/payment.py", None)
        .expect("Library API should work");
    assert_eq!(result.summary.total_files, 1);
}

#[test]
fn test_health_score() {
    let score = mgtg::health_score("tests/fixtures/payment.py")
        .expect("Health score should work");
    assert!((0.0..=1.0).contains(&score));
}

//! Dependency-free Markdown source hygiene guard for AttoXP docs.
//! Source hygiene only: byte-level checks on tracked `.md` files. It does not
//! render, link-check prose or judge evidence classes, and cannot replace the
//! docs reference model, formal models or hosted CI runs.
//!
//! rustc --edition=2021 --test tools/docs_hygiene_guard.rs -o hygiene_tests
//! rustc --edition=2021 tools/docs_hygiene_guard.rs -o hygiene && ./hygiene --all
use std::env;
use std::fs;
use std::io::Read;
use std::path::Path;
use std::process::{Command, ExitCode};

const MAX_MD_BYTES: usize = 1024 * 1024;

/// Byte-level admission checks for one Markdown document. Returns one message
/// per violation so a caller can report all failures at once.
fn check_markdown_bytes(path: &str, data: &[u8]) -> Vec<String> {
    let mut problems = Vec::new();
    if data.is_empty() {
        problems.push(format!("{path}: empty Markdown source"));
        return problems;
    }
    if data.len() > MAX_MD_BYTES {
        problems.push(format!("{path}: Markdown source exceeds 1 MiB"));
    }
    if data.starts_with(&[0xef, 0xbb, 0xbf]) {
        problems.push(format!("{path}: UTF-8 BOM forbidden"));
    }
    let text = match std::str::from_utf8(data) {
        Ok(text) => text,
        Err(_) => {
            problems.push(format!("{path}: invalid UTF-8"));
            return problems;
        }
    };
    if text.contains('\r') {
        problems.push(format!("{path}: CR byte forbidden (LF line endings only)"));
    }
    if !text.ends_with('\n') {
        problems.push(format!("{path}: missing final newline"));
    }
    for (index, line) in text.lines().enumerate() {
        if line.chars().last().is_some_and(|c| c == ' ' || c == '\t') {
            problems.push(format!("{path}: trailing whitespace on line {}", index + 1));
            break;
        }
        if line
            .bytes()
            .any(|b| (b < 0x20 && !matches!(b, b'\n' | b'\t')) || b == 0x7f)
        {
            problems.push(format!(
                "{path}: forbidden control byte on line {}",
                index + 1
            ));
            break;
        }
    }
    problems
}

/// Bound allocation before validation, including a file that grows after metadata.
fn read_checked(path: &Path) -> Result<Vec<u8>, String> {
    let file = fs::File::open(path)
        .map_err(|e| format!("{}: cannot open: {e}", path.display()))?;
    let mut bytes = Vec::new();
    file.take((MAX_MD_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("{}: cannot read: {e}", path.display()))?;
    Ok(bytes)
}

fn tracked_markdown_paths() -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .args(["ls-files", "-z", "--cached"])
        .output()
        .map_err(|e| format!("cannot list tracked Git sources: {e}"))?;
    if !output.status.success() {
        return Err("git ls-files failed; no trusted checkout".into());
    }
    let mut sources = Vec::new();
    for raw in output.stdout.split(|&b| b == 0).filter(|p| !p.is_empty()) {
        let path = std::str::from_utf8(raw)
            .map_err(|_| "tracked path is not UTF-8".to_owned())?;
        if Path::new(path)
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
        {
            sources.push(path.to_owned());
        }
    }
    sources.sort();
    Ok(sources)
}

fn run_all() -> ExitCode {
    let paths = match tracked_markdown_paths() {
        Ok(paths) => paths,
        Err(e) => {
            eprintln!("docs_hygiene_guard: {e}");
            return ExitCode::FAILURE;
        }
    };
    if paths.is_empty() {
        eprintln!("docs_hygiene_guard: no tracked Markdown sources found");
        return ExitCode::FAILURE;
    }
    let mut failures = 0usize;
    let mut checked = 0usize;
    for path in &paths {
        let data = match read_checked(Path::new(path)) {
            Ok(data) => data,
            Err(e) => {
                eprintln!("{e}");
                failures += 1;
                continue;
            }
        };
        let problems = check_markdown_bytes(path, &data);
        if problems.is_empty() {
            checked += 1;
        } else {
            for problem in &problems {
                eprintln!("{problem}");
            }
            failures += 1;
        }
    }
    if failures > 0 {
        eprintln!(
            "docs_hygiene_guard: {failures} of {} Markdown sources denied ({checked} admitted)",
            paths.len()
        );
        ExitCode::FAILURE
    } else {
        println!("docs_hygiene_guard: all {checked} Markdown sources admitted (hygiene only)");
        ExitCode::SUCCESS
    }
}

fn main() -> ExitCode {
    match env::args().nth(1).as_deref() {
        Some("--all") => run_all(),
        Some(other) => {
            eprintln!("docs_hygiene_guard: unknown argument {other} (expected --all)");
            ExitCode::FAILURE
        }
        None => {
            eprintln!("usage: docs_hygiene_guard --all");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::check_markdown_bytes;

    fn check(path: &str, data: &[u8]) -> Vec<String> {
        check_markdown_bytes(path, data)
    }

    #[test]
    fn admits_minimal_clean_document() {
        assert!(check("docs/A.md", b"# A\n\nBody.\n").is_empty());
    }

    #[test]
    fn rejects_empty_source() {
        assert!(!check("docs/A.md", b"").is_empty());
    }

    #[test]
    fn rejects_utf8_bom() {
        let problems = check("docs/A.md", b"\xef\xbb\xbf# A\n");
        assert!(problems.iter().any(|p| p.contains("BOM")), "{problems:?}");
    }

    #[test]
    fn rejects_invalid_utf8() {
        let problems = check("docs/A.md", b"# A \xff\xfe\n");
        assert!(
            problems.iter().any(|p| p.contains("invalid UTF-8")),
            "{problems:?}"
        );
    }

    #[test]
    fn rejects_crlf_line_endings() {
        let problems = check("docs/A.md", b"# A\r\nBody.\r\n");
        assert!(problems.iter().any(|p| p.contains("CR byte")), "{problems:?}");
    }

    #[test]
    fn rejects_missing_final_newline() {
        let problems = check("docs/A.md", b"# A\nBody.");
        assert!(
            problems.iter().any(|p| p.contains("final newline")),
            "{problems:?}"
        );
    }

    #[test]
    fn rejects_trailing_whitespace() {
        let problems = check("docs/A.md", b"# A  \nBody.\n");
        assert!(
            problems.iter().any(|p| p.contains("trailing whitespace")),
            "{problems:?}"
        );
        assert!(check("docs/A.md", b"# A\nBody.\t\n").iter().any(|p| p.contains("trailing whitespace")));
    }

    #[test]
    fn rejects_forbidden_control_bytes() {
        let problems = check("docs/A.md", b"# A\x00\x07\n");
        assert!(
            problems.iter().any(|p| p.contains("control byte")),
            "{problems:?}"
        );
        // Tab and LF stay legal.
        assert!(check("docs/A.md", b"# A\n\tindented.\n").is_empty());
    }

    #[test]
    fn admits_tables_and_fenced_code() {
        let doc = b"# T\n\n| a | b |\n| --- | --- |\n| 1 | 2 |\n\n```atto\nself_check()\n```\n";
        assert!(check("docs/T.md", doc).is_empty());
    }

    #[test]
    fn reports_one_problem_per_category_not_duplicates() {
        // A document with both a BOM and a missing final newline reports both.
        let problems = check("docs/A.md", b"\xef\xbb\xbf# A");
        assert_eq!(problems.len(), 2, "{problems:?}");
    }
}

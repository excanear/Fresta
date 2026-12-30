//! The full result of one evaluation, and the files a person can take away.

use std::fmt::Write;

use serde::{Deserialize, Serialize};
use strix_desktop_core::error::{AppError, ErrorCode, Result};
use strix_desktop_core::evaluation::{self, Mode, State};

use crate::evaluations::{self, Evaluation, Raw};

#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub evaluation: Evaluation,
    pub sections: Sections,
    pub findings: Vec<Finding>,
    pub coverage: Vec<Coverage>,
}

/// What Strix concluded. Empty when it did not get to the end.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all(serialize = "camelCase"))]
pub struct Sections {
    executive_summary: String,
    methodology: String,
    technical_analysis: String,
    recommendations: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all(serialize = "camelCase"))]
pub struct Finding {
    id: String,
    title: String,
    severity: String,
    description: String,
    impact: String,
    target: String,
    technical_analysis: String,
    poc_description: String,
    poc_script_code: String,
    remediation_steps: String,
    evidence: String,
    assumptions: String,
    counterevidence: String,
    confidence: String,
    severity_change_conditions: String,
    fix_effort: String,
    fix_verification: String,
    cvss: String,
    endpoint: String,
    method: String,
    cwe: String,
    cve: String,
    timestamp: String,
    package: String,
    fixed_version: String,
    locations: Vec<Location>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Location {
    file: String,
    line: Option<i64>,
    snippet: String,
    before: String,
    after: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Coverage {
    surface: String,
    risk: String,
    outcome: String,
    evidence: String,
}

#[derive(Deserialize)]
struct Answer {
    report: Option<RawReport>,
}

#[derive(Deserialize)]
struct RawReport {
    evaluation: Raw,
    sections: Sections,
    findings: Vec<Finding>,
    coverage: Vec<Coverage>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    Markdown,
    Csv,
    Sarif,
    Json,
}

impl Format {
    /// Name shown in the save dialog, and the extension.
    pub fn file_type(self) -> (&'static str, &'static str) {
        match self {
            Self::Markdown => ("Relatório em Markdown", "md"),
            Self::Csv => ("Planilha CSV", "csv"),
            Self::Sarif => ("SARIF", "sarif"),
            Self::Json => ("JSON", "json"),
        }
    }
}

pub async fn load(distribution: &str, id: &str) -> Result<Report> {
    evaluation::check_id(id)?;
    let answer: Answer = evaluations::ask(distribution, &["report", id]).await?;
    let raw = answer.report.ok_or_else(evaluations::unknown)?;
    Ok(Report {
        evaluation: raw.evaluation.read().ok_or_else(evaluations::unknown)?,
        sections: raw.sections,
        findings: raw.findings,
        coverage: raw.coverage,
    })
}

/// The Markdown is ours; the other formats are the files Strix wrote.
pub async fn export(distribution: &str, id: &str, format: Format) -> Result<Vec<u8>> {
    evaluation::check_id(id)?;
    if format == Format::Markdown {
        return Ok(markdown(&load(distribution, id).await?).into_bytes());
    }
    #[derive(Deserialize)]
    struct File {
        content: Option<String>,
    }
    let kind = format.file_type().1;
    let file: File = evaluations::ask(distribution, &["file", id, kind]).await?;
    let content = file.content.ok_or_else(|| {
        AppError::new(
            ErrorCode::NothingToExport,
            "Esta avaliação não gerou este arquivo.",
        )
        .hint("O Strix só cria a planilha e o JSON quando registra alguma falha.")
    })?;
    Ok(if format == Format::Csv {
        // Without the mark, Excel misreads accents.
        format!("\u{feff}{}", without_formulas(&content))
    } else {
        content
    }
    .into_bytes())
}

/// Spreadsheets run cells that start with these characters, and a finding can
/// quote the target. An apostrophe makes them plain text.
fn without_formulas(csv: &str) -> String {
    let mut out = String::with_capacity(csv.len());
    let (mut quoted, mut starting) = (false, true);
    for c in csv.chars() {
        if starting && c == '"' && !quoted {
            quoted = true;
            out.push(c);
            continue;
        }
        if starting && matches!(c, '=' | '+' | '-' | '@' | '\t') {
            out.push('\'');
        }
        if c == '"' {
            quoted = !quoted;
        }
        starting = !quoted && matches!(c, ',' | '\n' | '\r');
        out.push(c);
    }
    out
}

/// A safe default file name built from the target.
pub fn file_name(report_target: &str, extension: &str) -> String {
    let bare = report_target
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_end_matches(['/', '\\']);
    // For a folder only its own name matters.
    let bare = bare.rsplit('\\').next().unwrap_or(bare);
    let mut name = String::new();
    for c in bare.chars().take(60) {
        if c.is_alphanumeric() || c == '.' {
            name.push(c);
        } else if !name.ends_with('-') {
            name.push('-');
        }
    }
    format!("strix-{}.{extension}", name.trim_matches(['-', '.']))
}

pub fn severity_name(severity: &str) -> &'static str {
    match severity.to_lowercase().as_str() {
        "critical" => "Crítica",
        "high" => "Alta",
        "medium" => "Média",
        "low" => "Baixa",
        "info" => "Informativa",
        "none" => "Sem impacto",
        _ => "Não classificada",
    }
}

fn outcome_name(outcome: &str) -> &str {
    match outcome {
        "reported" => "Falha registrada",
        "no_issue_found" => "Testado, nada encontrado",
        "ruled_out" => "Suspeita descartada",
        "not_applicable" => "Não se aplica",
        "needs_follow_up" => "Precisa de mais investigação",
        other => other,
    }
}

fn confidence_name(level: &str) -> &str {
    match level.to_lowercase().as_str() {
        "low" => "Baixa",
        "medium" => "Média",
        "high" => "Alta",
        _ => level,
    }
}

fn effort_name(level: &str) -> &str {
    match level.to_lowercase().as_str() {
        "low" => "Baixo",
        "medium" => "Médio",
        "high" => "Alto",
        _ => level,
    }
}

/// Longer than any run of backticks inside, so code cannot end its own block.
fn fenced(code: &str) -> String {
    let longest = code.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest.max(2) + 1);
    format!("{fence}\n{}\n{fence}", code.trim_end())
}

fn one_line(text: &str) -> String {
    harmless(&text.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// The text can quote the target. Outside code, HTML and remote images are
/// disarmed so that opening the file never runs or fetches anything.
fn harmless(text: &str) -> String {
    let mut in_block = false;
    let mut lines = Vec::new();
    for line in text.lines() {
        let fence = line.trim_start().starts_with("```");
        if fence {
            in_block = !in_block;
        }
        if fence || in_block {
            lines.push(line.to_owned());
        } else {
            // An odd number of backticks leaves the last one open, so nothing
            // on that line counts as code.
            let closed = line.matches('`').count() % 2 == 0;
            let parts = line.split('`').enumerate().map(|(index, part)| {
                if closed && index % 2 == 1 {
                    part.to_owned()
                } else {
                    part.replace('<', "&lt;").replace("![", "!\\[")
                }
            });
            lines.push(parts.collect::<Vec<_>>().join("`"));
        }
    }
    if in_block {
        lines.push("```".into());
    }
    lines.join("\n")
}

pub fn markdown(report: &Report) -> String {
    let about = &report.evaluation.about;
    let mut out = format!("# Avaliação de segurança: {}\n\n", one_line(&about.target));
    // Writing to a String cannot fail.
    let mut line = |text: String| {
        let _ = writeln!(out, "{text}\n");
    };
    let mode = match about.mode {
        Mode::Quick => "rápida",
        Mode::Standard => "padrão",
        Mode::Deep => "profunda",
    };
    line(format!(
        "Avaliação {mode} criada em {} (UTC), com o Strix e o modelo {}.",
        about
            .created_at
            .get(..16)
            .unwrap_or_default()
            .replace('T', " "),
        one_line(&about.model)
    ));
    if report.evaluation.state != State::Completed {
        line("**Avaliação não concluída.** O alvo não foi avaliado por completo.".into());
    }
    if report.findings.is_empty() {
        line("Nenhuma falha registrada. Isso não prova que o alvo é seguro.".into());
    }
    let sections = &report.sections;
    for (name, text) in [
        ("Resumo executivo", &sections.executive_summary),
        ("Metodologia", &sections.methodology),
        ("Análise técnica", &sections.technical_analysis),
        ("Recomendações", &sections.recommendations),
    ] {
        if !text.is_empty() {
            line(format!("## {name}\n\n{}", harmless(text)));
        }
    }
    if !report.findings.is_empty() {
        line("## Falhas".into());
    }
    for finding in &report.findings {
        line(format!(
            "### {} ({})",
            one_line(&finding.title),
            severity_name(&finding.severity)
        ));
        let facts: Vec<String> = [
            ("Alvo", finding.target.as_str()),
            ("Caminho", &finding.endpoint),
            ("Método", &finding.method),
            ("CVSS", &finding.cvss),
            ("CWE", &finding.cwe),
            ("CVE", &finding.cve),
            ("Pacote", &finding.package),
            ("Versão corrigida", &finding.fixed_version),
            ("Confiança", confidence_name(&finding.confidence)),
            ("Esforço de correção", effort_name(&finding.fix_effort)),
        ]
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(name, value)| format!("- **{name}:** {}", one_line(value)))
        .collect();
        line(facts.join("\n"));
        for (name, text) in [
            ("Descrição", &finding.description),
            ("Impacto", &finding.impact),
            ("Como corrigir", &finding.remediation_steps),
            ("Evidência", &finding.evidence),
            ("Como reproduzir", &finding.poc_description),
        ] {
            if !text.is_empty() {
                line(format!("#### {name}\n\n{}", harmless(text)));
            }
        }
        if !finding.poc_script_code.is_empty() {
            line(fenced(&finding.poc_script_code));
        }
        for place in &finding.locations {
            let row = place
                .line
                .map(|n| format!(", linha {n}"))
                .unwrap_or_default();
            line(format!("**{}{row}**", one_line(&place.file)));
            for (name, code) in [
                ("Trecho", &place.snippet),
                ("Antes", &place.before),
                ("Depois", &place.after),
            ] {
                if !code.is_empty() {
                    line(format!("{name}:\n\n{}", fenced(code)));
                }
            }
        }
        for (name, text) in [
            ("Análise técnica", &finding.technical_analysis),
            ("O que contradiz esta falha", &finding.counterevidence),
            (
                "O que mudaria a gravidade",
                &finding.severity_change_conditions,
            ),
            ("Suposições", &finding.assumptions),
            ("Como conferir a correção", &finding.fix_verification),
        ] {
            if !text.is_empty() {
                line(format!("#### {name}\n\n{}", harmless(text)));
            }
        }
    }
    if !report.coverage.is_empty() {
        line("## O que foi testado".into());
        let rows: Vec<String> = report
            .coverage
            .iter()
            .map(|entry| {
                format!(
                    "- **{}**, {}: {}. {}",
                    one_line(&entry.surface),
                    one_line(&entry.risk),
                    outcome_name(&entry.outcome),
                    one_line(&entry.evidence)
                )
            })
            .collect();
        line(rows.join("\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn report(status: &str, findings: serde_json::Value) -> Report {
        let raw: RawReport = serde_json::from_value(json!({
            "evaluation": {
                "about": {"id": "0123456789abcdef", "kind": "web", "target": "http://loja.test/", "mode": "quick",
                    "notes": "", "model": "m", "createdAt": "2026-12-30T00:00:00+00:00"},
                "strixStatus": status, "ended": true
            },
            "sections": {"executive_summary": "Resumo."},
            "findings": findings,
            "coverage": [{"surface": "/user", "risk": "SQLi", "outcome": "ruled_out", "evidence": "x"}]
        }))
        .unwrap();
        Report {
            evaluation: raw.evaluation.read().unwrap(),
            sections: raw.sections,
            findings: raw.findings,
            coverage: raw.coverage,
        }
    }

    #[test]
    fn an_unfinished_or_empty_result_says_so_in_the_file() {
        let text = markdown(&report("failed", json!([])));
        assert!(text.contains("Avaliação não concluída"));
        assert!(text.contains("não prova que o alvo é seguro"));
        assert!(text.contains("Suspeita descartada"));
    }

    #[test]
    fn code_from_the_target_cannot_leave_its_block() {
        let text = markdown(&report(
            "completed",
            json!([{"title": "Um\n# falso", "severity": "high", "poc_script_code": "a\n```\n# solto"}]),
        ));
        assert!(text.contains("### Um # falso (Alta)"));
        assert!(text.contains("````\na\n```\n# solto\n````"));
        assert!(!text.contains("não concluída"));
    }

    #[test]
    fn html_and_images_from_the_target_are_disarmed() {
        let text = harmless("<img src=x> ![a](http://x) `<b>` ok\n```\n<i>\n```\n<s>\n`<u>");
        assert_eq!(
            text,
            "&lt;img src=x> !\\[a](http://x) `<b>` ok\n```\n<i>\n```\n&lt;s>\n`&lt;u>"
        );
        assert!(harmless("```\nsem fim").ends_with("\n```"));
    }

    #[test]
    fn spreadsheets_never_get_a_formula() {
        assert_eq!(
            without_formulas("id,title\r\n1,=A1\r\n@x,\"=B, \"\"-c\"\"\n=d\",a=b\n"),
            "id,title\r\n1,'=A1\r\n'@x,\"'=B, \"\"-c\"\"\n=d\",a=b\n"
        );
    }

    #[test]
    fn file_names_are_safe_on_windows() {
        assert_eq!(
            file_name("http://127.0.0.1:80/a?b", "md"),
            "strix-127.0.0.1-80-a-b.md"
        );
        assert_eq!(
            file_name(r"F:\Projetos\Minha Loja", "csv"),
            "strix-Minha-Loja.csv"
        );
    }
}

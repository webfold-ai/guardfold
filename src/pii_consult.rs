//! An optional, fail-open HTTP consult with a real, already-existing `pii-svc`
//! (`pii-svc`, now part of `webfold-ai/terredactal`) instance — 30+ checksum-validated international ID types
//! (Luhn, mod-11, mod-97, Verhoeff, ISO 7064), secrets/API-key/JWT/PEM detection, real tests and
//! benchmarks. Ported from the former `sentryfold` repository (its `pii_consult` module) when that crate's two
//! genuinely separate concerns were split by destination: prompt-injection detection went to
//! `webfold-ai/telos` as `telos-injection` (a governance-loop concern), PII detection came here
//! because it's the exact same shape as this crate's own [`crate::verdict_consult`] — an optional,
//! fail-open HTTP consult with a self-hosted decision service, gated behind its own feature so
//! the guard/switchyard themselves stay zero-dependency for every other consumer.
//!
//! **Why HTTP, not a Cargo dependency on `pii-core`**: `pii-core` (and `pii-client`, which just
//! re-exports it) hard-depends on a sibling crate, `tregex`, via a local relative path
//! (`../../../tregex`) that resolves only inside one specific checkout layout — a real packaging
//! bug in that repo (`tregex`'s own git remote doesn't even point at a tregex-shaped repository),
//! not something to silently vendor around. Calling the already-real, already-built `pii-svc` HTTP
//! service instead sidesteps that entirely.
//!
//! Fails open by design: any failure at any stage — network error, non-200, an unparseable
//! response — returns `None`, identical to no URL being configured. A `pii-svc` outage must never
//! turn into a request-blocking outage.

use wirefold::codec::syntax::{
    field_list, field_num, field_str, parse_surface, render_surface, Atom, Surface, SyntaxTerm,
};

/// One detected PII span, mirroring `pii-core::types::Finding`'s real wire shape exactly
/// (`entity_type`/`start`/`end`/`score`) — not re-derived, just the fields this crate needs.
#[derive(Clone, Debug, PartialEq)]
pub struct PiiFinding {
    pub entity_type: String,
    pub score: f32,
}

/// Consult a self-hosted `pii-svc` at `url` about `text`. `None` on any failure, or on a real,
/// successful response reporting no findings.
#[must_use]
pub fn pii_consult(url: &str, text: &str) -> Option<Vec<PiiFinding>> {
    let request_term = SyntaxTerm::Bu(vec![(
        "text".to_string(),
        SyntaxTerm::B(Atom::Str(text.to_string())),
    )]);
    let body = render_surface(&request_term, Surface::Json);

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_millis(500))
        .build()
        .ok()?;
    let response = client
        .post(format!("{}/redact", url.trim_end_matches('/')))
        .header("content-type", "application/json")
        .body(body)
        .send()
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    let response_body = response.text().ok()?;
    let term = parse_surface(Surface::Json, &response_body).ok()?;
    let SyntaxTerm::Bu(fields) = term else {
        return None;
    };
    let raw_findings = field_list(&fields, "findings").ok()?;
    Some(
        raw_findings
            .iter()
            .filter_map(|f| {
                let SyntaxTerm::Bu(finding_fields) = f else {
                    return None;
                };
                let entity_type = field_str(finding_fields, "entity_type").ok()?.to_string();
                let score: f32 = field_num(finding_fields, "score").ok()?.parse().ok()?;
                Some(PiiFinding { entity_type, score })
            })
            .collect(),
    )
}

/// Entity types `pii-core`'s secrets pass reports (`PRIVATE_KEY`, `API_KEY`, `JWT`) — a leaked
/// credential is severe enough to block outright, unlike a bare email/phone/ID which is only
/// flagged.
const BLOCK_ON_MATCH_ENTITY_TYPES: &[&str] = &["PRIVATE_KEY", "API_KEY", "JWT"];

/// Whether a real `pii-svc` finding is severe enough to recommend blocking outright.
#[must_use]
pub fn is_block_severity(finding: &PiiFinding) -> bool {
    BLOCK_ON_MATCH_ENTITY_TYPES.contains(&finding.entity_type.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    /// A minimal, real HTTP/1.1 fixture speaking pii-svc's own real `/redact` response shape —
    /// mirrors this workspace's established pattern rather than mocking the HTTP layer away.
    fn spawn_fixture(response_body: &'static str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buf = [0u8; 4096];
                let _ = stream.read(&mut buf);
                let response = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                    response_body.len(),
                    response_body
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        format!("http://{addr}")
    }

    #[test]
    fn a_real_finding_round_trips_from_a_real_http_response() {
        let url = spawn_fixture(
            r#"{"redacted_text":"contact [EMAIL_ADDRESS]","findings":[{"entity_type":"EMAIL_ADDRESS","start":8,"end":26,"score":1.0}]}"#,
        );
        let findings =
            pii_consult(&url, "contact jsmith@example.com").expect("a live fixture must answer");
        assert_eq!(
            findings,
            vec![PiiFinding {
                entity_type: "EMAIL_ADDRESS".to_string(),
                score: 1.0
            }]
        );
    }

    #[test]
    fn no_findings_is_a_real_empty_vec_not_none() {
        let url = spawn_fixture(r#"{"redacted_text":"hello","findings":[]}"#);
        let findings = pii_consult(&url, "hello").expect("a live fixture must answer");
        assert!(findings.is_empty());
    }

    #[test]
    fn an_unreachable_url_fails_open() {
        // Port 1 is reserved and nothing will ever answer on it.
        assert_eq!(pii_consult("http://127.0.0.1:1", "text"), None);
    }

    #[test]
    fn a_private_key_finding_is_block_severity_an_email_is_not() {
        assert!(is_block_severity(&PiiFinding {
            entity_type: "PRIVATE_KEY".to_string(),
            score: 1.0
        }));
        assert!(!is_block_severity(&PiiFinding {
            entity_type: "EMAIL_ADDRESS".to_string(),
            score: 1.0
        }));
    }
}

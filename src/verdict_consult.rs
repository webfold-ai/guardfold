//! An optional, fail-open HTTP consult with a self-hosted `verdict` decision service that can raise
//! (never lower) a [`crate::switchyard`] tier floor before [`crate::switchyard::Switchyard::route`]
//! runs. Extracted out of `ai-gateway`'s own hand-copy (2026-09-21) — genuinely generic, no
//! HTTP-pipeline/config coupling, so any switchyard consumer can use it, not just ai-gateway.

use wirefold::codec::syntax::{parse_surface, render_surface, Atom, Surface, SyntaxTerm};

/// What the verdict consult decided. Named for the routing action it implies, not for verdict's own
/// internal verdict names — `Serve` means "no floor raise", `Flagged`/`Deopt` each raise the
/// floor by one step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerdictGate {
    Serve,
    Flagged,
    Deopt,
}

/// The raw response from a verdict `/decide` call: `{"verdict": "serve" | "flagged" | "deopt"}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerdictResponse {
    pub verdict: String,
}

/// Consult a self-hosted verdict decision service at `url` about `text`.
///
/// Fails open by design: any failure at any stage — network error, non-200, a response that
/// doesn't parse, a `Bu` term missing the `verdict` key — returns `None`, exactly the same as no
/// URL being configured. A verdict outage must never turn into a routing outage; it only means the
/// floor-raising signal is unavailable for this request, not that requests stop being served.
/// Request/response bodies use wirefold's `codec::syntax` (`SyntaxTerm`/`Surface::Json`), not
/// serde_json, per this workspace's own convention.
#[must_use]
pub fn verdict_consult(url: &str, text: &str) -> Option<VerdictResponse> {
    verdict_consult_with_timeout(
        url,
        text,
        std::time::Duration::from_millis(DEFAULT_TIMEOUT_MS),
    )
}

/// The consult's default deadline. A lookup-table verdict service answers well inside it; a
/// model-backed one (e.g. a classifier on CPU) needs [`verdict_consult_with_timeout`] instead,
/// otherwise every consult times out and fails open silently.
pub const DEFAULT_TIMEOUT_MS: u64 = 300;

/// [`verdict_consult`] with a caller-chosen deadline. Same fail-open contract: a timeout is `None`.
#[must_use]
pub fn verdict_consult_with_timeout(
    url: &str,
    text: &str,
    timeout: std::time::Duration,
) -> Option<VerdictResponse> {
    let request_term = SyntaxTerm::Bu(vec![(
        "text".to_string(),
        SyntaxTerm::B(Atom::Str(text.to_string())),
    )]);
    let body = render_surface(&request_term, Surface::Json);

    let client = reqwest::blocking::Client::builder()
        .timeout(timeout)
        .build()
        .ok()?;
    let response = client
        .post(format!("{}/decide", url.trim_end_matches('/')))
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
    fields.into_iter().find_map(|(key, value)| {
        if key != "verdict" {
            return None;
        }
        match value {
            SyntaxTerm::B(Atom::Str(s)) => Some(VerdictResponse { verdict: s }),
            _ => None,
        }
    })
}

/// Map a raw [`VerdictResponse`] to the three-way routing action. An unrecognized verdict string is
/// treated as `Deopt` — the fail-safe direction: an unparseable or unexpected signal must never
/// be silently treated as "serve".
#[must_use]
pub fn verdict_gate_of(verdict: &VerdictResponse) -> VerdictGate {
    match verdict.verdict.as_str() {
        "serve" => VerdictGate::Serve,
        "flagged" => VerdictGate::Flagged,
        _ => VerdictGate::Deopt,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verdict_gate_of_maps_known_verdicts() {
        assert_eq!(
            verdict_gate_of(&VerdictResponse {
                verdict: "serve".into()
            }),
            VerdictGate::Serve
        );
        assert_eq!(
            verdict_gate_of(&VerdictResponse {
                verdict: "flagged".into()
            }),
            VerdictGate::Flagged
        );
        assert_eq!(
            verdict_gate_of(&VerdictResponse {
                verdict: "deopt".into()
            }),
            VerdictGate::Deopt
        );
    }

    #[test]
    fn verdict_gate_of_fails_safe_on_unknown_verdict() {
        assert_eq!(
            verdict_gate_of(&VerdictResponse {
                verdict: "quantum-maybe".into()
            }),
            VerdictGate::Deopt
        );
    }

    #[test]
    fn verdict_consult_with_timeout_honours_the_deadline() {
        // A listener that accepts and never answers: the consult must give up at the caller's
        // deadline (fail open), not hang and not use the 300 ms default.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let _hold = std::thread::spawn(move || {
            let _conn = listener.accept();
            std::thread::sleep(std::time::Duration::from_secs(5));
        });
        let started = std::time::Instant::now();
        let out = verdict_consult_with_timeout(
            &format!("http://{addr}"),
            "hello",
            std::time::Duration::from_millis(1500),
        );
        let took = started.elapsed();
        assert!(out.is_none());
        assert!(
            took >= std::time::Duration::from_millis(1400),
            "gave up too early: {took:?}"
        );
        assert!(
            took < std::time::Duration::from_millis(4000),
            "did not honour the deadline: {took:?}"
        );
    }

    #[test]
    fn verdict_consult_returns_none_when_unreachable() {
        assert!(verdict_consult("http://127.0.0.1:1", "anything").is_none());
    }
}

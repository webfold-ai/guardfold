//! An optional, fail-open HTTP consult with a self-hosted `tim` decision service that can raise
//! (never lower) a [`crate::switchyard`] tier floor before [`crate::switchyard::Switchyard::route`]
//! runs. Extracted out of `ai-gateway`'s own hand-copy (2026-09-21) — genuinely generic, no
//! HTTP-pipeline/config coupling, so any switchyard consumer can use it, not just ai-gateway.

use hashtrinity::codec::syntax::{parse_surface, render_surface, Atom, Surface, SyntaxTerm};

/// What the tim consult decided. Named for the routing action it implies, not for tim's own
/// internal verdict names — `Serve` means "no floor raise", `Flagged`/`Deopt` each raise the
/// floor by one step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimGate {
    Serve,
    Flagged,
    Deopt,
}

/// The raw response from a tim `/decide` call: `{"verdict": "serve" | "flagged" | "deopt"}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimVerdict {
    pub verdict: String,
}

/// Consult a self-hosted tim decision service at `url` about `text`.
///
/// Fails open by design: any failure at any stage — network error, non-200, a response that
/// doesn't parse, a `Bu` term missing the `verdict` key — returns `None`, exactly the same as no
/// URL being configured. A tim outage must never turn into a routing outage; it only means the
/// floor-raising signal is unavailable for this request, not that requests stop being served.
/// Request/response bodies use hashtrinity's `codec::syntax` (`SyntaxTerm`/`Surface::Json`), not
/// serde_json, per this workspace's own convention.
#[must_use]
pub fn tim_consult(url: &str, text: &str) -> Option<TimVerdict> {
    let request_term = SyntaxTerm::Bu(vec![(
        "text".to_string(),
        SyntaxTerm::B(Atom::Str(text.to_string())),
    )]);
    let body = render_surface(&request_term, Surface::Json);

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_millis(300))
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
            SyntaxTerm::B(Atom::Str(s)) => Some(TimVerdict { verdict: s }),
            _ => None,
        }
    })
}

/// Map a raw [`TimVerdict`] to the three-way routing action. An unrecognized verdict string is
/// treated as `Deopt` — the fail-safe direction: an unparseable or unexpected signal must never
/// be silently treated as "serve".
#[must_use]
pub fn tim_gate_of(verdict: &TimVerdict) -> TimGate {
    match verdict.verdict.as_str() {
        "serve" => TimGate::Serve,
        "flagged" => TimGate::Flagged,
        _ => TimGate::Deopt,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tim_gate_of_maps_known_verdicts() {
        assert_eq!(
            tim_gate_of(&TimVerdict { verdict: "serve".into() }),
            TimGate::Serve
        );
        assert_eq!(
            tim_gate_of(&TimVerdict { verdict: "flagged".into() }),
            TimGate::Flagged
        );
        assert_eq!(
            tim_gate_of(&TimVerdict { verdict: "deopt".into() }),
            TimGate::Deopt
        );
    }

    #[test]
    fn tim_gate_of_fails_safe_on_unknown_verdict() {
        assert_eq!(
            tim_gate_of(&TimVerdict { verdict: "quantum-maybe".into() }),
            TimGate::Deopt
        );
    }

    #[test]
    fn tim_consult_returns_none_when_unreachable() {
        assert!(tim_consult("http://127.0.0.1:1", "anything").is_none());
    }
}

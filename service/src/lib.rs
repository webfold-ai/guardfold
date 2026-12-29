//! Stateless lexical advisory around Guardfold; no policy, action, storage or OOD guarantee.
#![forbid(unsafe_code)]
use guardfold::guard::{Guard, Sketch};
use serde::Deserialize;
use serde_json::{json, Value};
use subtle::ConstantTimeEq;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
pub const MAX_BODY: usize = 64 * 1024;
const MAX_WITNESSES: usize = 64;
const MAX_TEXT: usize = 512;
// Independent operator API token only. Exactly 32 random bytes encoded as
// lowercase hex; format checks do not prove entropy, so generate securely.
// No signed identity or cross-workspace/customer authorization is inferred.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn authorize(secret: &str, authorization: &str) -> u8 {
    let s = secret.as_bytes();
    if s.len() != 64
        || !s
            .iter()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b))
        || s.iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            < 8
        || (1..=32).any(|period| 64 % period == 0 && (period..64).all(|i| s[i] == s[i % period]))
    {
        return 0; // service not configured
    }
    let Some(token) = authorization.strip_prefix("Bearer ") else {
        return 2;
    };
    if token.len() != 64 || !bool::from(s.ct_eq(token.as_bytes())) {
        return 2;
    }
    1
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub struct ApiReply {
    status: u16,
    body: String,
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
impl ApiReply {
    pub fn status(&self) -> u16 {
        self.status
    }
    pub fn body(&self) -> String {
        self.body.clone()
    }
}
fn reply(status: u16, value: Value) -> ApiReply {
    ApiReply {
        status,
        body: value.to_string(),
    }
}
fn refusal(status: u16, code: &str) -> ApiReply {
    reply(status, json!({"error":code}))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    witnesses: Vec<String>,
    candidate: String,
    #[serde(default = "default_alpha")]
    alpha_milli: u32,
}
fn default_alpha() -> u32 {
    100
}
fn valid_text(s: &str) -> bool {
    !s.trim().is_empty()
        && s.len() <= MAX_TEXT
        && !s
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
}
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn invoke(path: &str, body: &[u8]) -> ApiReply {
    if body.is_empty() || body.len() > MAX_BODY {
        return refusal(413, "body_limit");
    }
    if path != "/v1/advisory" {
        return refusal(404, "not_found");
    }
    let Ok(input) = serde_json::from_slice::<Input>(body) else {
        return refusal(400, "invalid_input");
    };
    let n = input.witnesses.len();
    if !(2..=MAX_WITNESSES).contains(&n)
        || !(50..=500).contains(&input.alpha_milli)
        || !valid_text(&input.candidate)
        || input.witnesses.iter().any(|s| !valid_text(s))
    {
        return refusal(400, "invalid_input");
    }
    // Refuse the finite-sample truncation case; no coverage claim for any caller data.
    let k = ((n + 1) * (1000 - input.alpha_milli as usize) + 999) / 1000;
    if k > n {
        return refusal(422, "insufficient_calibration_witnesses");
    }
    let ws: Vec<Sketch> = input.witnesses.iter().map(|s| Sketch::of(s)).collect();
    let candidate = Sketch::of(&input.candidate);
    if candidate.is_empty() || ws.iter().any(Sketch::is_empty) {
        return refusal(400, "empty_lexical_sketch");
    }
    let guard = Guard::calibrate(ws, input.alpha_milli);
    let threshold = guard.threshold();
    if !threshold.is_finite() || !(0.0..1.0).contains(&threshold) || guard.witness_count() != n {
        return refusal(422, "non_discriminating_calibration");
    }
    let decision = if guard.admits(&candidate) {
        "lexical_candidate"
    } else {
        "abstain"
    };
    reply(
        200,
        json!({"operation":"lexical_advisory","decision":decision,"threshold":threshold,
      "witness_count":n,"alpha_milli":guard.alpha_milli(),"sketch":"hashed_word_unigrams_jaccard",
      "coverage_claim":false,"authorized":false,"executed":false,"retained":false}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    const TOKEN: &str = "0123456789abcdef0fedcba98765432113579bdf2468ace0a1b2c3d4e5f60718";
    fn call(v: Value) -> (u16, Value) {
        let r = invoke("/v1/advisory", &serde_json::to_vec(&v).unwrap());
        (r.status(), serde_json::from_str(&r.body()).unwrap())
    }
    #[test]
    fn bearer_fail_closed() {
        assert_eq!(authorize("", ""), 0);
        assert_eq!(authorize(&"a".repeat(64), ""), 0);
        assert_eq!(authorize(TOKEN, ""), 2);
        assert_eq!(authorize(TOKEN, &format!("Bearer {TOKEN}")), 1);
        assert_eq!(authorize(TOKEN, &format!("Bearer {}", "f".repeat(64))), 2);
    }
    #[test]
    fn caller_witnesses_are_actual_calibration() {
        let w = vec!["read sales report"; 10];
        let (s, v) = call(json!({"witnesses":w,"candidate":"read sales report"}));
        assert_eq!(s, 200);
        assert_eq!(v["decision"], "lexical_candidate");
        assert_eq!(v["threshold"], 0.0);
        assert_eq!(v["authorized"], false);
        assert_eq!(v["executed"], false);
        assert_eq!(v["coverage_claim"], false);
        let (s, v) = call(
            json!({"witnesses":vec!["calibrate plant sensor";10],"candidate":"read sales report"}),
        );
        assert_eq!(s, 200);
        assert_eq!(v["decision"], "abstain");
        let (s, v) = call(
            json!({"witnesses":vec!["calibrate plant sensor";10],"candidate":"calibrate plant sensor"}),
        );
        assert_eq!(s, 200);
        assert_eq!(v["decision"], "lexical_candidate");
    }
    #[test]
    fn strict_bounded_non_authorizing_contract() {
        let w = vec!["read sales report"; 10];
        for bad in [
            json!({"witnesses":w,"candidate":""}),
            json!({"witnesses":w,"candidate":"!!!"}),
            json!({"witnesses":w,"candidate":"a".repeat(513)}),
            json!({"witnesses":vec!["x";65],"candidate":"x"}),
            json!({"witnesses":w,"candidate":"x","alpha_milli":0}),
            json!({"witnesses":w,"candidate":"x","action":"delete"}),
        ] {
            assert_eq!(call(bad).0, 400)
        }
        assert_eq!(
            call(json!({"witnesses":["a","a"],"candidate":"a","alpha_milli":100})).0,
            422
        );
        assert_eq!(call(json!({"witnesses":(0..10).map(|i|format!("unique{i}")).collect::<Vec<_>>(),"candidate":"a"})).0,422);
        assert_eq!(
            invoke(
                "/v1/advisory",
                br#"{"witnesses":["a"],"candidate":"a","candidate":"b"}"#
            )
            .status(),
            400
        );
        assert_eq!(invoke("/v1/advisory", &vec![0; MAX_BODY + 1]).status(), 413);
    }
}

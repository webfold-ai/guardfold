# Guardfold API: self-host

Actual bounded caller-supplied witnesses and candidate, not a fixed synthetic public demo. The Rust Guardfold library builds the native hashed-word-unigram Jaccard sketch and leave-one-out threshold per request. The same WASM artifact runs on standalone Workerd or a Worker you configure yourself. Independent operator authentication only; not the hosted Webfold product identity, billing, policy or authorization. Text is inert data, never an instruction, tool call or model execution. No persisted input, caller-supplied model or decision history. Lexical similarity is not intent, safety, policy compliance, OOD detection, or a coverage guarantee for arbitrary data.

## 1. Build from this repository

Rust with the `wasm32-unknown-unknown` target, Node (for the test), wasm-bindgen CLI 0.2.131 and standalone Workerd 1.20261217.1. No extra dependencies in the Guardfold library itself; the separate API workspace locks its serialization/constant-time/wasm dependencies and uses the default zero-dependency Guardfold library. Install the tools in an environment you control:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
npm install -g workerd@1.20261217.1
cd service
cargo test --locked
sh build.sh
node local.test.mjs
```

For a locally installed CLI, use `WASM_BINDGEN=/path/to/wasm-bindgen` or `WORKERD=/path/to/workerd`. The service uses the tested compatibility date 2026-12-17; qualify a newer target with the same runtime tests before updating. The build script generates the WASM and JS glue; generated artifacts do not belong in Git.

## 2. Run an independent local service

Generate an exclusive random operator token, not a password or customer API key. Use a private file **outside source control**, with no trailing newline. The runtime rejects missing/weak formatted secrets. No token or request content logging.

```sh
umask 077
openssl rand -hex 32 | tr -d '\n' > "$HOME/.guardfold-api.token"
GUARDFOLD_API_TOKEN_FILE="$HOME/.guardfold-api.token" sh run-local.sh
# Local only: http://127.0.0.1:8787
```

The shell launcher uses standalone Workerd, a private ephemeral config directory and token binding, cleans up on exit, and defaults to loopback. The bearer is checked in constant time after fixed-length validation. This is one operator invocation boundary, not multi-tenant IAM. For a private network container explicitly set `GUARDFOLD_PRIVATE_NETWORK_LISTEN=1` and `GUARDFOLD_LISTEN=0.0.0.0:8787`; terminate TLS at your controlled proxy and rate-limit authenticated callers. Do not transmit an operator token over an untrusted plaintext network. Workerd is not a hardened sandbox; this service executes no submitted code or arbitrary outbound requests.

```sh
curl -fsS http://127.0.0.1:8787/health
# Pass the secret via curl stdin config; keep shell tracing off.
# Synthetic example only; replace with your own independently sourced witnesses.
printf 'header = "Authorization: Bearer %s"\n' "$(cat "$HOME/.guardfold-api.token")" |
  curl -fsS --config - -H 'Content-Type: application/json' \
  --data '{"witnesses":["read report","read report","read report","read report","read report","read report","read report","read report","read report","read report"],"candidate":"read report","alpha_milli":100}' \
  http://127.0.0.1:8787/v1/advisory
```

### API contract

`GET /contract.json` exposes discovery metadata; `GET /health` reports readiness. `POST /v1/advisory` requires strict JSON: `witnesses` (2–64 bounded caller-supplied UTF-8 strings), `candidate` (UTF-8 string), optional `alpha_milli` (50–500, default100). Each text max512 UTF-8 bytes, nonempty lexical sketch, no controls other than newline/tab/carriage return. Maximum JSON envelope64KiB. The service rejects too few witnesses for the finite sample quantile instead of the core truncation case, and refuses a non-discriminating threshold of1. Repeated synthetic witness strings in the example are not a calibration dataset; never infer coverage, accuracy, or safety from them.

The result `lexical_candidate` or `abstain` is the real native guard decision, with threshold, n and alpha, not an authorization result. `coverage_claim:false`, `authorized:false`, `executed:false` and `retained:false` are always explicit. Different caller-supplied witness sets yield different real decisions; lexical order/negation and hash collisions can make unrelated intent appear similar. No automatic routing/action or policy gate. 400 invalid input, 401 missing/incorrect operator token, 403 origin refused, 413 body limit, 422 insufficient/non-discriminating calibration, 503 unconfigured/unavailable.

## 3. Cloudflare Workers in your own account

The same built ES module and WASM are the Worker entrypoint. Use your own Cloudflare account and explicitly chosen public route or custom domain. Default example is inert (workers.dev and previews false, no routes); no canonical Webfold environment reused. Keep independent operator auth secrets in your account. Before deployment verify account/plan limits and configure your TLS, WAF/rate limit, telemetry retention and route:

```sh
cp wrangler.example.jsonc wrangler.jsonc # ignored local config
# Add your own approved route/domain to wrangler.jsonc, not the upstream service.
# When explicitly ready to configure your own account:
wrangler secret put GUARDFOLD_API_TOKEN --config wrangler.jsonc < "$HOME/.guardfold-api.token"
wrangler deploy --dry-run --config wrangler.jsonc
# Only after reviewing the result and approving deployment:
# wrangler deploy --config wrangler.jsonc
```

Check health plus admitted, refused and oversized requests against your own HTTPS origin. Workerd local test establishes runtime behavior; remote Cloudflare deployment, plan CPU limits, load/traffic caps, and remote metrics are not established here. Do not make a free-tier throughput promise. See [Worker secrets](https://developers.cloudflare.com/workers/configuration/secrets/) and [Worker self-host runtime](https://github.com/cloudflare/workerd).

## 4. Docker / Kubernetes

After building locally, the Dockerfile packages the real generated modules and pinned Workerd executable. It starts the same local launcher, runs unprivileged and expects a read-only mounted token file; no secret baked into image.

```sh
docker build -t guardfold-api:local .
docker run --rm --read-only --tmpfs /tmp:rw,noexec,nosuid,size=64m \
  --user "$(id -u):$(id -g)" -p 127.0.0.1:8787:8787 \
  --mount "type=bind,src=$HOME/.guardfold-api.token,dst=/run/secrets/guardfold-token,readonly" \
  guardfold-api:local
```

For Kubernetes, build/push an image you own, set its immutable digest in `kubernetes.example.yaml` (replace local image placeholder), then create your Secret in the chosen isolated namespace and review the manifest:

```sh
kubectl -n YOUR_NAMESPACE create secret generic guardfold-api-token --from-file=token="$HOME/.guardfold-api.token"
kubectl -n YOUR_NAMESPACE apply --dry-run=server -f kubernetes.example.yaml
# Operator-reviewed cluster apply only when ready:
# kubectl -n YOUR_NAMESPACE apply -f kubernetes.example.yaml
kubectl -n YOUR_NAMESPACE port-forward service/guardfold-api 8787:8787
```

The manifest is private ClusterIP, no Ingress, no service account token, read-only filesystem, resource bounds, restricted namespace pod ingress, deny egress. NetworkPolicy requires enforcement by your CNI; label only intended caller pods, and add a private TLS/rate-limiting ingress explicitly before remote access. Docker image build and actual Kubernetes cluster tests were not executed during this source qualification.

## Verification

Exact public Guardfold owner 8cda03e3b3a7f2b693ae1b075b398629eda6c3e2. Default-feature native library 31/31 direct rustc tests (optional HTTP consult features not enabled); native API 3/3; locked release WASM build, actual standalone Workerd HTTP 21/21 (authenticated real user inputs, changed witness set/decision, strict bounds, unknown/duplicate input, insufficient/non-discriminating calibration, weak token fail closed, no execution/authorization/reuse of state). Actual Workerd compatibility 2026-12-17. No external service, customer data, benchmarks, remote Cloudflare activation, Docker build or Kubernetes cluster execution; container/manifests are source-only examples. 

Self-hosting follows the practical independent clone, private configuration, build, test and explicit deployment model of [BugDrop's guide](https://bugdrop.dev/docs/self-hosting), not its credentials, upstream infrastructure, or app authority.

Shared admission follow-up: exact Servelet operator token pin
`319e58066fa8205ced4f3d61f361b91c8a6e7ec9`. Existing independent operator
contract is unchanged. Worker bounds the string ABI before WASM admission
and never logs or retains credentials. Locked native adapter remains 3/3;
fresh locked WASM built and actual local Workerd passes 23/23, including
overlong and combined credential refusal. New WASM SHA-256
`cc72009eb3231d47ff8cf1abb23e8b2ff1e64cc9e263a67fe36f7fdb5d6613f3`.

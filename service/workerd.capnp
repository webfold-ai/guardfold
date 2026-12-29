using Workerd = import "/workerd/workerd.capnp";
const config :Workerd.Config = (
  services = [
    (name = "main", worker = (
      compatibilityDate = "2026-12-17",
      modules = [
        (name = "worker.mjs", esModule = embed "worker.mjs"),
        (name = "web/guardfold_api.js", esModule = embed "web/guardfold_api.js"),
        (name = "guardfold_api_bg.wasm", wasm = embed "guardfold_api_bg.wasm")
      ],
      bindings = [(name = "GUARDFOLD_API_TOKEN", text = embed "api-token")]
    ))
  ],
  sockets = [(name="api", address="127.0.0.1:8787", http=(), service="main")]
);

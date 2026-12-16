# Delivery plan / Umsetzungsplan

Source: `9b3999eb446a24d0b57be71a52c7964f572a3648`; authoritative phase IDs in [ROADMAP-50](ROADMAP-50.md). No guaranteed completion dates.

| Priority | Stage | Gate |
|---|---|---|
| P0 | Reconcile source, branch and evidence | exact SHA and actual job logs, no duplicate tasks |
| P0 | OS peer identity and native IPC; verifier/host ABI capability contracts; SDK, WASM and native adapters; bytecode inspector and packages. | bounded implementation and positive/negative regression |
| P1 | Platform adapter and SDK | native execution on declared target; threat model and capability denial |
| P1 | Studio / developer tools | reproducible functional smoke, accessibility checks |
| P2 | Portable and signed release packages | clean install, upgrade, uninstall, rollback, SBOM/license and explicit approval |

Dependency order: evidence → security → adapter/SDK → studio → packaging → release approval. Maximum two active development tasks across federation; stop on failed or unavailable gate. No unauthorized cost or merges. Owner roles: maintainer, core lead, verification reviewer (proposed, not invoked agents).

DE: Sicherheits- und CI-Abnahme zuerst; anschließend native Adapter, SDK, Studio und Installer.

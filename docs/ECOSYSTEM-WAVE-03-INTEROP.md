# Wave 03 reconciliation: exported ABI and wire probe

Base 84d4c6c78451ac25922d9a4748cb7595367b5699. Original PR #1 merged before this mission. Existing project-specific implementation preserved (PHP AST/parser and token spans; Runtime bytecode verifier and encoder). Wave 02 CI successful on Linux, Windows, macOS (original job steps inspected). Latest historical project CI also successful.

New: isolated cdylib wrapper around existing ABI version function, C header, bounded binary stdin/stdout probe, Python standard-library dynamic symbol and negative frame regression. No pointers, network, shell, or privileged execution in wrapper. Test execution pending on new PR; local rustc/cargo unavailable. Cross-repository producer/consumer orchestration in Runtimes-OM. Native full IPC/auth, Android/iOS/WASM, installer and full platform acceptance remain open. No merge or paid service requested.

DE: Quellcode erweitert, Abnahme nur nach tatsächlichem CI-Nachweis. Phase 05/ABI partiell; alte Roadmap nicht pauschal abgehakt.

## Federation acceptance

Pinned producer/consumer matrix in tools/federation_pins.json; local Runtime is the fourth peer. All 12 ordered distinct pairs must accept valid HELLO and reject truncation. Runs on existing Linux CI job, no extra runner. Per-project dynamic C ABI lookup via ctypes on the three desktop OS jobs. Temporary clones removed; no shell invocation, no write token, no dependency installation. Source and test implementation only; results pending. Pins are draft commits and must be retained for replay.

The 200-phase roadmap remains open for all phases without full relevant evidence. Historical baseline 12/12 CI jobs successful; new integration not accepted until actual run succeeds.

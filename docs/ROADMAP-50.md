# 50 prioritized phases / 50 priorisierte Phasen

Status V = verified for the stated bounded scope; P = partial; A = authored, not tested; C = CI configured, not verified; O = open. No phase accepted without evidence. Sequence is dependency-first; only one bounded wave at a time.

| ID | Deliverable | Status | Acceptance evidence |
|---|---|---|---|
| RT-01 | Core baseline | V | Runnable core baseline demonstration and relevant positive/negative tests at pinned commit |
| RT-02 | Frame codec | V | Runnable frame codec demonstration and relevant positive/negative tests at pinned commit |
| RT-03 | Bytecode decoder | V | Runnable bytecode decoder demonstration and relevant positive/negative tests at pinned commit |
| RT-04 | Desktop CI | V | Successful Linux/Windows/macOS jobs at same commit |
| RT-05 | Protocol interoperability | V | Runnable protocol interoperability demonstration and relevant positive/negative tests at pinned commit |
| RT-06 | Bytecode encoder | V | Runnable bytecode encoder demonstration and relevant positive/negative tests at pinned commit |
| RT-07 | Static stack verifier | V | Runnable static stack verifier demonstration and relevant positive/negative tests at pinned commit |
| RT-08 | Version negotiation | V | Runnable version negotiation demonstration and relevant positive/negative tests at pinned commit |
| RT-09 | Control flow | O | Runnable control flow demonstration and relevant positive/negative tests at pinned commit |
| RT-10 | Branch verifier | O | Runnable branch verifier demonstration and relevant positive/negative tests at pinned commit |
| RT-11 | Call frames | O | Runnable call frames demonstration and relevant positive/negative tests at pinned commit |
| RT-12 | Functions | O | Runnable functions demonstration and relevant positive/negative tests at pinned commit |
| RT-13 | Typed values | O | Runnable typed values demonstration and relevant positive/negative tests at pinned commit |
| RT-14 | Heap handles | O | Runnable heap handles demonstration and relevant positive/negative tests at pinned commit |
| RT-15 | Object layout | O | Runnable object layout demonstration and relevant positive/negative tests at pinned commit |
| RT-16 | Reference tracking | O | Runnable reference tracking demonstration and relevant positive/negative tests at pinned commit |
| RT-17 | Tracing GC | O | Runnable tracing gc demonstration and relevant positive/negative tests at pinned commit |
| RT-18 | GC stress tests | O | Runnable gc stress tests demonstration and relevant positive/negative tests at pinned commit |
| RT-19 | Memory budget | O | Runnable memory budget demonstration and relevant positive/negative tests at pinned commit |
| RT-20 | Execution cancellation | O | Runnable execution cancellation demonstration and relevant positive/negative tests at pinned commit |
| RT-21 | Host ABI | O | Runnable host abi demonstration and relevant positive/negative tests at pinned commit |
| RT-22 | Capability table | O | Runnable capability table demonstration and relevant positive/negative tests at pinned commit |
| RT-23 | IPC transport | P | Runnable ipc transport demonstration and relevant positive/negative tests at pinned commit |
| RT-24 | WASM module parser | O | Runnable wasm module parser demonstration and relevant positive/negative tests at pinned commit |
| RT-25 | WASM validation | O | Runnable wasm validation demonstration and relevant positive/negative tests at pinned commit |
| RT-26 | WASM execution | O | Runnable wasm execution demonstration and relevant positive/negative tests at pinned commit |
| RT-27 | Native IR | O | Runnable native ir demonstration and relevant positive/negative tests at pinned commit |
| RT-28 | Register allocation | O | Runnable register allocation demonstration and relevant positive/negative tests at pinned commit |
| RT-29 | x86-64 backend | O | Runnable x86-64 backend demonstration and relevant positive/negative tests at pinned commit |
| RT-30 | AArch64 backend | O | Runnable aarch64 backend demonstration and relevant positive/negative tests at pinned commit |
| RT-31 | Executable memory policy | O | Runnable executable memory policy demonstration and relevant positive/negative tests at pinned commit |
| RT-32 | JIT prototype | O | Runnable jit prototype demonstration and relevant positive/negative tests at pinned commit |
| RT-33 | AOT object emission | O | Runnable aot object emission demonstration and relevant positive/negative tests at pinned commit |
| RT-34 | Linker integration | O | Runnable linker integration demonstration and relevant positive/negative tests at pinned commit |
| RT-35 | Debug symbols | O | Runnable debug symbols demonstration and relevant positive/negative tests at pinned commit |
| RT-36 | Profiler | O | Runnable profiler demonstration and relevant positive/negative tests at pinned commit |
| RT-37 | Language adapter SDK | O | Runnable language adapter sdk demonstration and relevant positive/negative tests at pinned commit |
| RT-38 | Runtime registry | O | Runnable runtime registry demonstration and relevant positive/negative tests at pinned commit |
| RT-39 | CLI | O | Runnable cli demonstration and relevant positive/negative tests at pinned commit |
| RT-40 | Studio shell | O | Runnable studio shell demonstration and relevant positive/negative tests at pinned commit |
| RT-41 | Bytecode inspector | O | Runnable bytecode inspector demonstration and relevant positive/negative tests at pinned commit |
| RT-42 | Windows host | O | Runnable windows host demonstration and relevant positive/negative tests at pinned commit |
| RT-43 | Linux host | O | Runnable linux host demonstration and relevant positive/negative tests at pinned commit |
| RT-44 | macOS host | O | Runnable macos host demonstration and relevant positive/negative tests at pinned commit |
| RT-45 | Android JNI | O | Runnable android jni demonstration and relevant positive/negative tests at pinned commit |
| RT-46 | iOS static library | O | Runnable ios static library demonstration and relevant positive/negative tests at pinned commit |
| RT-47 | WASM host | O | Runnable wasm host demonstration and relevant positive/negative tests at pinned commit |
| RT-48 | Fuzzing | O | Runnable fuzzing demonstration and relevant positive/negative tests at pinned commit |
| RT-49 | Benchmarks and security audit | O | Runnable benchmarks and security audit demonstration and relevant positive/negative tests at pinned commit |
| RT-50 | Release acceptance | O | Runnable release acceptance demonstration and relevant positive/negative tests at pinned commit |

Wave 03 evidence: run 49785184817, 13 Linux Rust tests; 3/3 desktop ABI jobs; 12/12 directed HELLO pairs in Runtime run 49785184817. V for bounded core baseline, frame, CI, HELLO interoperability, bytecode decoder/encoder/verifier and ABI version negotiation only; full production/security/native coverage not implied. Wave 04 new SDK pending.

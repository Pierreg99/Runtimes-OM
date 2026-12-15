# Architecture / Architektur

## Wave 01
Typed integer stack VM with checked arithmetic, instruction and stack budgets, and no host capabilities.

Typisierte Integer-Stack-VM mit geprüfter Arithmetik, Instruktions- und Stackbudgets sowie ohne Host-Fähigkeiten.

## Wave 02+
Versioned binary bytecode, verifier, call frames, heap and GC, WASM and native backends, language adapters, capability-based host ABI, runtime SDK.

## Platform strategy / Plattformstrategie
- Windows, Linux, macOS: Rust core and native adapters; builds not verified.
- Android: NDK/JNI and platform UI; planned.
- iOS: static core and Swift/Objective-C adapter; planned.
- Web: WASM-compatible pure core where applicable; filesystem, networking and native host operations require separate adapters.

## Integration
The four repositories remain independent. The JSON manifest records the proposed v0 contract, not implemented IPC. Versioned message schemas, limits, authentication and compatibility tests must precede cross-process integration. No default host execution. No external API costs or privileged installers.

## Acceptance gates
1. Compile and execute tests on Linux, Windows and macOS.
2. Add integration fixtures and negative tests.
3. Implement native platform adapters, measure feature parity.
4. Verify package signing and rollback before release.

# OMEGA ecosystem wave 03

Base 277a1b25156ecfe59aa1097c86e0bc6f80f1452b; Wave 02 CI run 49444582696 succeeded on Linux, Windows and macOS; Linux log shows 8 passed. New draft based on main.

Static linear bytecode verifier and encoder. Checks stack height, peak stack, budget and final halt; runtime overflow remains dynamically checked.

Four pinned pre-wave wire.rs files compared byte-for-byte, equal (2364 characters each). Shared hello fixture 4f4d4741010001000400000000000100; opcode 1, payload u32 LE ABI 0x00010000. Reject incompatible major/newer minor, malformed length and wrong opcode. Same safe scalar extern C function signature in each repository; symbol export, shared library, authenticated transport and live cross-process roundtrip not implemented. This is not a security boundary.

New Rust regression tests authored; CI pending at new HEAD. No device or installer claims. Phase tracking: shared interop and project-specific phase are partially implemented, not accepted until tests and live relevant integration. No cost-bearing external API requested. Rollback: revert this commit on draft branch; main unchanged.

DE: Quellcode erweitert, keine neue Abnahme ohne tatsächliche Nachweise. Keine ungeprüften Merges.

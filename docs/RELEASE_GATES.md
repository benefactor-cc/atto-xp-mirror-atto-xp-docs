# Evidence and review gates

Every target needs independently verified source commit/tree and fixture digest,
including a source graph that covers transitively imported `.atto` modules.
A hash of only `apps/<name>` is insufficient when the guest imports a shared
vendored UI module. Provenance `/3` uses `atto-xp-source-graph-v3` and
rejects unknown or escaped module imports. Older `/1` and `/2` receipts
must not be silently promoted to `/3`.

compiler source and binary digest, linked native artifact digest, CI run attempt,
stepful job logs with actual test invocations, negative-test case outcomes and
independent security approval. Every higher stage also retains earlier proof.

## Compiler input identity

A release candidate's source identity must cover the complete transitive AttoLang
import graph, including vendored modules. A digest of only the application
directory is insufficient when compilation reads sources outside that directory.

The proposed provenance /3 source-graph contract is tracked in
[Build #24](https://github.com/atto-xp/atto-xp-build/pull/24) and
[Build issue #14](https://github.com/atto-xp/atto-xp-build/issues/14).
Until the implementation is integrated and qualified, this is a release
requirement, not a claim that /3 is available on main. Legacy /1 and /2
receipts must retain their original evidence class. A compiler binary pin,
a compiler source pin, and independently authenticated source-to-binary
provenance are distinct claims.

Stages must not be conflated:

1. `reference-model`: host-only code executes; no native UI claim.
2. `abi-link`: compiled and linked real native ABI implementation.
3. `atto-guest`: compiler-produced `.atto` guest executed through linked ABI.
4. `simulator`: native app executed in iOS Simulator/Android Emulator.
5. `physical-device`: signed real hardware run and verified device identity.

The ordinary output of a strict receipt shape check is always
`REVIEW_REQUIRED`; absence of provenance is `NOT_EXECUTED` or invalid.
A source-only validator cannot authenticate GitHub or device assertions.
AttoXP M0 issue: https://github.com/ores-truffle-oreslang/oreslang-platform-conformance/issues/329

Protected main, code-owner independent review and source-export approval must
be established before sensitive merges or any cross-organization mirroring.

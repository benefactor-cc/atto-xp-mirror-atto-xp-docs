# Repository Map

One-paragraph orientation to every repository in the `atto-xp` organization,
written for a new contributor. Evidence class: `SURVEY_2026-12` — compiled from
a read-only survey of each repository's tracked files, `README`, CI workflows
and open issues at that date. It is navigation aid, not a status report; for
evidence classes and platform reach see [STATUS.md](STATUS.md), which remains
the source of truth.

## Organization shape

AttoXP is a multi-repository system: one language (`.atto`), one compiler
chain, one runtime, and per-platform integrations, each in its own repo. The
org also carries a `.github` profile repo. There is no monorepo; cross-repo
links are plain `github.com/atto-xp/...` references, and each repo's CI is
independent.

## Repositories

### Core language and ABI

| Repo | Role |
| --- | --- |
| [`atto-xp-abi`](https://github.com/atto-xp/atto-xp-abi) | Versioned native ABI and bindings. Public C headers in `include/` (guest ABI, UI ABI, wire format, counter engine), CBMC formal proofs over the arithmetic they describe, and the Rust guards that admit their sources. Start here for anything crossing the guest/host boundary. |
| [`atto-xp-docs`](https://github.com/atto-xp/atto-xp-docs) | Documentation and developer guides: architecture, release gates, the Rust testing policy, wire format notes, and this repo map. Also hosts org-wide reference tooling (`.mjs` scripts) and the docs-model CI. |

### Runtime and UI

| Repo | Role |
| --- | --- |
| [`atto-xp-runtime`](https://github.com/atto-xp/atto-xp-runtime) | The actor/UI bridge: handles, lifecycle, scheduling, and the `.atto` pure-predicate modules (`src/*.atto`) that model them. C host code with a `cc -std=c11 -Wall -Wextra -Werror -pedantic` test discipline. |
| [`atto-xp-ui`](https://github.com/atto-xp/atto-xp-ui) | Declarative `.atto` components and state, ahead of the native integrations. |
| [`atto-xp-desktop`](https://github.com/atto-xp/atto-xp-desktop) | macOS (AppKit), Windows (Win32) and Linux (GTK4) UI integration — the native window layer the guest renders into. |
| [`atto-xp-ios`](https://github.com/atto-xp/atto-xp-ios) | Swift, UIKit and iOS native integration; simulator evidence via CI. |
| [`atto-xp-android`](https://github.com/atto-xp/atto-xp-android) | Kotlin, Android Views and JNI integration; emulator evidence via CI. |

### Applications, parity and tooling

| Repo | Role |
| --- | --- |
| [`atto-xp-examples`](https://github.com/atto-xp/atto-xp-examples) | The counter app, navigation example, and other `.atto` example applications referenced by STATUS.md's pinned hashes. |
| [`atto-xp-conformance`](https://github.com/atto-xp/atto-xp-conformance) | Cross-platform security and parity tests — the harness that checks the example apps agree across platforms. |
| [`atto-xp-build`](https://github.com/atto-xp/atto-xp-build) | AOT linkage, packaging, signing, and the `axp` CLI (Rust, Cargo crate under `cli/`). |
| [`.github`](https://github.com/atto-xp/.github) | Org profile (`profile/README.md`), formal org-level documents, and the PR template. |

## Where things live, by question

- "What runs where?" → `atto-xp-docs/docs/STATUS.md`.
- "What is the wire format?" → `atto-xp-docs/docs/COUNTER_WIRE_V1.md`, then
  `atto-xp-abi/include/attoxp_wire_v1.h`.
- "What may a test be written in?" → `atto-xp-docs/docs/RUST_TESTING_POLICY.md`
  and the `testing_language_guard` in each repo's CI.
- "What gates a release?" → `atto-xp-docs/docs/RELEASE_GATES.md`.
- "How does a guest call the host?" → `atto-xp-abi/include/attoxp_guest_abi_v1.h`
  and `atto-xp-runtime`.
- "How do I build/package?" → `atto-xp-build/cli` (`axp`).

## Maintenance

When a repo is added, retired, or changes role, update this table in the same
change. The hygiene guard (`tools/docs_hygiene_guard.rs`,
`.github/workflows/docs-hygiene-guard.yml`) checks byte-level source hygiene of
every tracked Markdown file in this repo, including this one; it does not
check links or prose.

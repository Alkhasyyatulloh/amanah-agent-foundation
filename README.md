![Amanah banner](assets/banner.png)

# Amanah — Agent Foundation

![License: MIT](https://img.shields.io/badge/license-MIT-green)
![Version](https://img.shields.io/badge/version-0.1.0-teal)
![Implementation](https://img.shields.io/badge/implementation-Rust%20std--only-orange)
![Tests](https://img.shields.io/badge/tests-22%2F22-brightgreen)
![Scope](https://img.shields.io/badge/scope-experiment-blue)

![Animated demo](demo.gif)

A programming language is not enough for an AI agent that must work for years. It also needs to **remember truth with provenance, prove completion, coordinate with other agents, stay safe around money and identity, pursue long goals, and be accountable for its work**. Amanah (Indonesian: *a trust held responsibly*) is a small, working experiment in those six foundations — std-only Rust, zero dependencies, honest scope.

> This is an experiment, not a 50-year proof. Hashes are FNV-1a integrity tags, **not cryptography**. Money and identity actions are never auto-granted by design.

## Quick start

![Visual guide](assets/guide.png)

```bash
cargo test --release   # 22 passed, 0 failed
cargo run --release
```

Verified output (1 Jan 2027):

```text
memory: repo=nadi-lang via github-page @1700000000 conf=98%
claim: Verified
board: Some(Done("url proof"))
publish allowed: true
deposit allowed: false
audit intact: true head=6d25baa11234781d
plan ready: ["publish"] progress (1, 3)
signed: agent-al:4b88b75eeba713fa reputation=100%
amanah foundation ok
```

Full walkthrough: [docs/guide.md](docs/guide.md)

## Architecture

![Architecture diagram](assets/architecture.png)

| # | Component | What it enforces |
|---|---|---|
| 1 | **Verified memory** | Every fact carries source, timestamp, TTL, confidence. Live conflicts are blocked; expired facts stop answering. |
| 2 | **Claim verifier** | "Done" requires named evidence (URL, receipt, amount…). Missing evidence is listed, never waved through. |
| 3 | **Coordination board** | Task locks, anti-duplicate posting, handoff between agents, finish only with proof. |
| 4 | **Sandbox policy** | Permission tiers Read < Write < Publish < Money < Identity. Money/KYC are **never** auto-granted. Every decision enters a hash-chained audit log. |
| 5 | **Long-horizon planner** | Goal steps with dependencies, deadline/overdue detection, retry-twice-then-escalate recovery. |
| 6 | **Identity + reputation** | Work is signed with an integrity tag; reputation is computed only from verified vs rejected claims. |

## Future need vs built today

![Comparison](assets/comparison.png)

| Agent need, decades out | Built in Amanah v0.1.0 | Honest gap |
|---|---|---|
| Remember truth across years | Provenance, conflict block, TTL expiry | In-memory only, no persistence yet |
| Prove completion, not claim it | Evidence checklist + verdict | Evidence quality is caller-judged |
| Fleets without double work | Locks, handoff, anti-duplicate | Single-process board |
| Safe hands near money/ID | Tiers, money/KYC hard gate, audit chain | Policy engine is minimal |
| Goals that outlive sessions | Deps, deadlines, recovery escalation | No calendar/scheduler binding |
| Accountable identity | Signed work, reputation score | Integrity tag, not real signatures |

## Usage

```rust
use amanah_agent_foundation::*;

let mut policy = Policy::new(Tier::Publish);
assert!(policy.allow(Tier::Publish, "post repo"));
assert!(!policy.allow(Tier::Money, "buy credits")); // never auto-granted
assert!(policy.audit_intact());
```

See `examples/office-scenario.rs` (same as `src/main.rs`) for a full office-style scenario: remember a published repo, verify the claim with its URL, hand the task between agents, refuse a deposit, advance a long goal, sign the work.

## Project structure

```text
src/lib.rs        six components + 22 tests
src/main.rs       runnable office scenario
examples/         office-scenario.rs
assets/           banner, architecture, comparison, guide
docs/guide.md     visual guide in text
tools/            make_assets.py (original visuals)
```

## Vision: agents for everyone, 50 years forward

Make AI agents evolve into mass-produced robot AI agents — faster and
cheaper — so people with little money also enjoy this progress. Used phones
as the reference device, open source, energy/token frugality, offline-first,
Indonesian and regional languages first, money/KYC never auto-granted,
self-repair, open standards. Cost figures are honest **targets**, never
promises. Full staged roadmap (1/5/10/25/50 years, risks + mitigations):
[docs/roadmap-50-tahun.md](docs/roadmap-50-tahun.md). Component 7 ships the
first tested pieces: low-end device profiles with saver mode, an
offline-first queue, and per-task cost estimates.

## Roadmap

- Persistence for memory/board/audit (append-only file format)
- Real signatures (Ed25519) behind the same Identity API
- Nadi-language bindings so agent programs use Amanah natively
- Multi-process board with file locks
- Evidence fetchers (URL liveness, receipt parsing) for the claim verifier

## FAQ

**Is this production-ready?** No. It is a tested experiment (22/22) that makes the six needs concrete and runnable today.

**Why not just a better language?** Language expresses intent; these primitives govern memory, proof, coordination, permission, planning and accountability around it. Companion project: [Nadi](https://github.com/Alkhasyyatulloh/nadi-lang).

**Are the hashes secure?** No — FNV-1a integrity tags for tamper-evidence in experiments, clearly labeled. Real signatures are on the roadmap.

## Donate

PayPal: **alkhasyatulloh14@gmail.com** — thank you for supporting independent agent tooling.

## Attribution

Built by Al Kh with AI automation and human review. Inspired by the practical failure modes of running many AI "offices" at once: stale facts, unproven claims, duplicate work, and permission creep. Companion: Nadi language, Blood + Rust polyglot starter.

## License

MIT — see [LICENSE](LICENSE).

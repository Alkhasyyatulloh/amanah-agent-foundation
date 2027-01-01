# Amanah guide — zero to verified in 3 steps

![Visual guide](../assets/guide.png)

## Step 1 — Test

```bash
cargo test --release
# 22 passed; 0 failed
```

## Step 2 — Run the office scenario

```bash
cargo run --release
```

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

Read it as a story: a fact is remembered **with its source**, a claim is verified **only with a URL**, a task is handed between agents and finished **only with proof**, publishing is allowed but a **deposit is refused**, the audit chain is intact, the long plan advances one ready step, and the work is signed.

## Step 3 — Embed

```rust
use amanah_agent_foundation::*;

let mut mem = Memory::new();
mem.remember(Fact { key: "balance".into(), value: "0.50".into(),
    source: "dashboard".into(), recorded_at: 100, ttl_secs: 3600,
    confidence_pct: 95 }, 100).unwrap();
// A conflicting live fact is blocked, not silently overwritten:
assert!(mem.remember(Fact { key: "balance".into(), value: "99".into(),
    source: "guess".into(), recorded_at: 110, ttl_secs: 3600,
    confidence_pct: 10 }, 110).is_err());
```

## Rules that never bend

- Money and identity (KYC) actions are never auto-granted, whatever the tier.
- "Done" without named evidence is `Unproven`, with the missing items listed.
- Expired facts stop answering; conflicts block instead of overwriting.
- Hashes are integrity tags, not cryptography. Experiment, honest scope.

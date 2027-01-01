# Amanah + Nadi — 50-Year Roadmap: Agents for Everyone

> Vision (Al, 1 January 2027): *"Make the future of AI agents advance more
> than 50 years, so more AI agents can evolve and become mass-produced robot
> AI agents — faster and cheaper — so people with little money can also enjoy
> this progress."*

This is a roadmap, not a promise. Every cost figure below is a **target** we
measure against, never a guarantee. Progress counts only when it is tested,
published, and usable by someone with a used phone and a small budget.

## Ringkas (Bahasa Indonesia)

Tujuannya: agent AI yang berevolusi jadi robot agent produksi massal, cepat
dan murah, supaya kalangan bawah ikut menikmati. Jalurnya: HP bekas dan
perangkat murah, open-source, hemat energi/token, offline-first, bahasa
Indonesia dan bahasa daerah, keamanan uang/KYC tidak pernah otomatis,
perbaikan mandiri, standar terbuka. Target biaya adalah target ukur, bukan
janji. Tahapan 1/5/10/25/50 tahun di bawah; risiko + mitigasi dicantumkan
jujur.

## Principles

1. **Cheap hardware first.** A used phone is the reference device, not a
   flagship. If it does not run there, it is not done.
2. **Open source, open standards.** MIT code, portable skills, no lock-in.
   Anyone can fork, repair, and re-host.
3. **Energy and token frugality.** Saver profiles, small models, caching,
   and honest per-task cost estimates before work starts.
4. **Offline-first.** Work queues safely without a link and syncs in order
   when connectivity returns. No lost work, no duplicates.
5. **Local language first.** Indonesian and regional languages before
   English polish; voice for people who prefer speaking to typing.
6. **Money and identity stay human.** Payments, KYC, and identity steps are
   never auto-granted, at any scale, ever.
7. **Self-repair.** Agents diagnose, roll back, and escalate to a human
   instead of silently failing or silently spending.
8. **Verified, not claimed.** Memory with provenance, claims with evidence,
   reputation from verified work only.

## Honest cost targets (targets, not promises)

| Item | Target | Why it matters |
|---|---|---|
| Reference device | used phone, already owned | zero new hardware to start |
| Per-task token budget (saver) | ≤ 2,000 tokens | fits free/cheap tiers |
| Per-task energy (phone, ~5 W, minutes) | a fraction of 1 kWh | charging stays affordable |
| Software cost | Rp0 / $0 open source | no subscription wall |
| Robot agent unit (long term) | falling every generation, published BOM | mass production only helps if the bill of materials is public |

We publish measured numbers when we have them and label targets as targets
when we do not.

## Stages

### Year 1 — Software agents anyone can run
- **First priority (Al): the automatic self-evolution loop.** The agent
  scores itself (tests, benchmarks, verified claims), proposes an
  improvement, builds the next generation, tests it, and keeps it only if
  measurably better; failure rolls back. Every step is audit-logged,
  money/KYC are never automatic, and a human keeps publish approval.
  Shipped tested as Amanah component 8 (`EvolutionLoop`).
- Nadi language generations evolve daily; Amanah components gain persistence,
  real signatures (Ed25519), and a Nadi binding.
- Saver profiles, offline queue, and cost estimates ship tested (done in
  Amanah v0.1.0 component 7).
- Indonesian-first skills and guides; used-phone reference testing.

### Year 5 — Agent kits for small teams and families
- Multi-process agent boards, shared verified memory, repair playbooks.
- Cheap sensor/actuator kits (second-hand parts, public BOM) driven by the
  same verified-claim and sandbox rules.
- Regional-language voice packs; offline model bundles for low-connectivity
  areas.

### Year 10 — Mass-produced helper robots, first wave
- Open reference designs manufactured by many small factories, not one
  monopoly; spare parts and repair manuals public.
- Robot agents inherit Amanah policy tiers: money/identity still human.
- Cost per unit published and falling; rental/cooperative ownership models
  for low-income households.

### Year 25 — Evolving agent ecosystems
- Agents propose, test, and verify their own improvements; humans approve
  money, identity, and safety changes.
- Interoperable standards across vendors; reputation portable between
  platforms.
- Energy budgets audited like money budgets.

### Year 50 — Abundant, accountable robot agents
- Robot AI agents are ordinary household and village infrastructure, cheap
  because designs are open and production is mass.
- Accountability is built in: provenance memory, claim evidence, audit
  chains, and human gates remain non-negotiable.
- The measure of success is not the smartest agent; it is the cheapest
  trustworthy one a low-income family can own, repair, and understand.

## Risks and mitigations

| Risk | Mitigation |
|---|---|
| Cheap agents used for scams/spam | sandbox tiers, money/KYC human gate, audit chain, reputation |
| False claims at scale | claim verification: no evidence, no "done" |
| Lock-in by one vendor | MIT open source, open standards, portable skills/memory |
| Energy cost excludes the poor | saver profiles, token budgets, published cost estimates |
| Unsafe robot behavior | policy tiers, self-repair with escalation, human approval |
| Language exclusion | Indonesian/regional-first, voice interfaces |
| Hype outrunning reality | targets labeled targets, measured numbers only |

## How Nadi fits

Nadi is the agent-first language layer: typed effects, refinement types,
ownership, and diagnostics an agent can act on. Amanah is the trust layer
around it. Each Nadi generation and each Amanah component must pass the same
test: **does this make a trustworthy agent cheaper for someone with little
money?** If not, it waits.

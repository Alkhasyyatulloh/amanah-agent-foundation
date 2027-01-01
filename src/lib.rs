//! Amanah — foundation primitives an AI agent needs beyond a language.
//! Experiment, std-only. Hashes here are FNV-1a integrity tags, NOT cryptography.

use std::collections::HashMap;

pub fn tag(s: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); }
    format!("{:016x}", h)
}

// ---------- 1. Verified memory: provenance, conflict, expiry ----------
#[derive(Clone, Debug, PartialEq)]
pub struct Fact { pub key: String, pub value: String, pub source: String,
    pub recorded_at: u64, pub ttl_secs: u64, pub confidence_pct: u8 }
impl Fact {
    pub fn expired(&self, now: u64) -> bool { now > self.recorded_at + self.ttl_secs }
    pub fn provenance(&self) -> String {
        format!("{}={} via {} @{} conf={}%", self.key, self.value, self.source, self.recorded_at, self.confidence_pct)
    }
}
#[derive(Default)]
pub struct Memory { facts: Vec<Fact> }
impl Memory {
    pub fn new() -> Self { Self::default() }
    /// Returns Err on a live conflict (same key, different value, both unexpired).
    pub fn remember(&mut self, f: Fact, now: u64) -> Result<(), String> {
        for old in &self.facts {
            if old.key == f.key && old.value != f.value && !old.expired(now) {
                return Err(format!("conflict {}: '{}' ({}) vs '{}' ({})",
                    f.key, old.value, old.source, f.value, f.source));
            }
        }
        self.facts.push(f); Ok(())
    }
    pub fn recall(&self, key: &str, now: u64) -> Option<&Fact> {
        self.facts.iter().rev().find(|f| f.key == key && !f.expired(now))
    }
    pub fn stale(&self, now: u64) -> usize { self.facts.iter().filter(|f| f.expired(now)).count() }
}

// ---------- 2. Claim verification: no evidence, no "done" ----------
#[derive(Clone, Debug, PartialEq)]
pub enum Verdict { Verified, Unproven(Vec<String>) }
pub struct Claim { pub text: String, pub evidence: Vec<String>, pub required: Vec<String> }
impl Claim {
    pub fn check(&self) -> Verdict {
        let missing: Vec<String> = self.required.iter()
            .filter(|r| !self.evidence.iter().any(|e| e.contains(r.as_str())))
            .cloned().collect();
        if missing.is_empty() && !self.evidence.is_empty() { Verdict::Verified }
        else { Verdict::Unproven(missing) }
    }
}

// ---------- 3. Multi-agent coordination: locks, anti-duplicate, handoff ----------
#[derive(Clone, Debug, PartialEq)]
pub enum TaskState { Open, Locked(String), Done(String), HandedOff(String) }
#[derive(Default)]
pub struct Board { tasks: HashMap<String, TaskState> }
impl Board {
    pub fn new() -> Self { Self::default() }
    pub fn post(&mut self, id: &str) -> Result<(), String> {
        if self.tasks.contains_key(id) { return Err(format!("duplicate task {id}")); }
        self.tasks.insert(id.into(), TaskState::Open); Ok(())
    }
    pub fn lock(&mut self, id: &str, agent: &str) -> Result<(), String> {
        match self.tasks.get(id) {
            Some(TaskState::Open) => { self.tasks.insert(id.into(), TaskState::Locked(agent.into())); Ok(()) }
            Some(s) => Err(format!("task {id} not open: {s:?}")),
            None => Err(format!("unknown task {id}")),
        }
    }
    pub fn handoff(&mut self, id: &str, from: &str, to: &str) -> Result<(), String> {
        match self.tasks.get(id) {
            Some(TaskState::Locked(a)) if a == from => {
                self.tasks.insert(id.into(), TaskState::HandedOff(to.into())); Ok(()) }
            _ => Err(format!("{from} does not hold {id}")),
        }
    }
    pub fn finish(&mut self, id: &str, agent: &str, proof: &str) -> Result<(), String> {
        if proof.is_empty() { return Err("done requires proof".into()); }
        match self.tasks.get(id) {
            Some(TaskState::Locked(a)) | Some(TaskState::HandedOff(a)) if a == agent => {
                self.tasks.insert(id.into(), TaskState::Done(proof.into())); Ok(()) }
            _ => Err(format!("{agent} does not hold {id}")),
        }
    }
    pub fn state(&self, id: &str) -> Option<&TaskState> { self.tasks.get(id) }
}

// ---------- 4. Sandbox policy: tiers, money/KYC gate, audit chain ----------
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier { Read, Write, Publish, Money, Identity }
pub struct Policy { pub granted: Tier, pub audit: Vec<String>, last: String }
impl Policy {
    pub fn new(granted: Tier) -> Self { Self { granted, audit: vec![], last: "genesis".into() } }
    pub fn allow(&mut self, need: Tier, action: &str) -> bool {
        // Money and Identity are never auto-granted, whatever the tier.
        let ok = need <= self.granted && need < Tier::Money;
        let entry = format!("{}|{:?}|{}|{}", self.last, need, action, if ok {"allow"} else {"deny"});
        self.last = tag(&entry); self.audit.push(entry); ok
    }
    pub fn audit_head(&self) -> &str { &self.last }
    pub fn audit_intact(&self) -> bool {
        let mut prev = "genesis".to_string();
        for e in &self.audit {
            if !e.starts_with(&format!("{prev}|")) { return false; }
            prev = tag(e);
        }
        prev == self.last
    }
}

// ---------- 5. Long-horizon planner: deps, deadline, recovery ----------
#[derive(Clone, Debug)]
pub struct Step { pub id: String, pub depends_on: Vec<String>, pub done: bool, pub retries: u8 }
pub struct Plan { pub goal: String, pub deadline: u64, pub steps: Vec<Step> }
impl Plan {
    pub fn ready(&self) -> Vec<&str> {
        let done: Vec<&str> = self.steps.iter().filter(|s| s.done).map(|s| s.id.as_str()).collect();
        self.steps.iter().filter(|s| !s.done && s.depends_on.iter().all(|d| done.contains(&d.as_str())))
            .map(|s| s.id.as_str()).collect()
    }
    pub fn complete(&mut self, id: &str) { if let Some(s) = self.steps.iter_mut().find(|s| s.id == id) { s.done = true; } }
    /// Failure recovery: retry twice, then escalate to a human decision.
    pub fn fail(&mut self, id: &str) -> &'static str {
        if let Some(s) = self.steps.iter_mut().find(|s| s.id == id) {
            s.retries += 1; if s.retries <= 2 { return "retry"; }
        }
        "escalate-to-human"
    }
    pub fn overdue(&self, now: u64) -> bool { now > self.deadline && self.steps.iter().any(|s| !s.done) }
    pub fn progress(&self) -> (usize, usize) {
        (self.steps.iter().filter(|s| s.done).count(), self.steps.len())
    }
}

// ---------- 6. Identity + reputation: signed work, verified history ----------
pub struct Identity { pub name: String, pub verified: u32, pub rejected: u32 }
impl Identity {
    pub fn new(name: &str) -> Self { Self { name: name.into(), verified: 0, rejected: 0 } }
    pub fn sign(&self, work: &str) -> String { format!("{}:{}", self.name, tag(&format!("{}|{}", self.name, work))) }
    pub fn record(&mut self, verdict: &Verdict) {
        match verdict { Verdict::Verified => self.verified += 1, Verdict::Unproven(_) => self.rejected += 1 }
    }
    pub fn reputation_pct(&self) -> u32 {
        let total = self.verified + self.rejected;
        if total == 0 { 0 } else { self.verified * 100 / total }
    }
}

// ---------- 7. Cheap mass access: low-end profile, offline queue, cost ----------
// Vision (Al, 1 Jan 2027): agent progress must reach low-income people too —
// used phones, offline-first, tiny energy/token budgets, honest cost targets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DeviceProfile { UsedPhone, LowEnd, Standard }
impl DeviceProfile {
    /// Hard per-task budget: (max tokens, max bytes kept in memory).
    pub fn budget(&self) -> (u32, usize) {
        match self { Self::UsedPhone => (2_000, 1_000_000),
            Self::LowEnd => (8_000, 8_000_000), Self::Standard => (64_000, 64_000_000) }
    }
    pub fn fits(&self, tokens: u32, bytes: usize) -> bool {
        let (t, b) = self.budget(); tokens <= t && bytes <= b
    }
    /// Saver mode drops optional work first, never safety checks.
    pub fn saver_plan(&self, tasks: &[(&str, bool)]) -> Vec<String> {
        tasks.iter().filter(|(_, optional)| !optional || *self == Self::Standard)
            .map(|(name, _)| name.to_string()).collect()
    }
}
/// Offline-first queue: work waits safely, syncs in order when a link returns.
#[derive(Default)]
pub struct OfflineQueue { pending: Vec<String> }
impl OfflineQueue {
    pub fn new() -> Self { Self::default() }
    pub fn enqueue(&mut self, job: &str) -> Result<(), String> {
        if self.pending.iter().any(|j| j == job) { return Err(format!("duplicate job {job}")); }
        self.pending.push(job.into()); Ok(())
    }
    pub fn drain_when_online(&mut self, online: bool) -> Vec<String> {
        if !online { return vec![]; }
        std::mem::take(&mut self.pending)
    }
    pub fn waiting(&self) -> usize { self.pending.len() }
}
/// Honest cost estimate per task in micro-USD. A target/estimate, never a promise.
pub fn estimate_cost_microusd(tokens: u32, price_per_1k_microusd: u32, device_watts: u32, seconds: u32, kwh_price_microusd: u32) -> u64 {
    let token_cost = tokens as u64 * price_per_1k_microusd as u64 / 1_000;
    // energy: watts * seconds = watt-seconds; 1 kWh = 3_600_000 watt-seconds
    let energy_cost = device_watts as u64 * seconds as u64 * kwh_price_microusd as u64 / 3_600_000;
    token_cost + energy_cost
}

// ---------- 8. Automatic self-evolution loop (Al priority, 1 Jan 2027) ----------
// "paling penting otomatis evolusi ai agent dulu": the agent scores itself
// (tests/benchmarks/verified claims), proposes an improvement, builds the
// next generation, tests it, and keeps it ONLY if measurably better.
// Failure rolls back. Every step is audit-logged. Money/KYC never auto, and
// a human keeps publish approval — evolution proposes, humans release.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Score { pub tests_passed: u32, pub tests_total: u32,
    pub bench_ms_x100: u32, pub verified_claims: u32, pub rejected_claims: u32 }
impl Score {
    /// Higher is better. A generation with any failing test scores 0.
    pub fn value(&self) -> i64 {
        if self.tests_total == 0 || self.tests_passed < self.tests_total { return 0; }
        self.verified_claims as i64 * 100 - self.rejected_claims as i64 * 50
            - self.bench_ms_x100 as i64 / 100
    }
    pub fn all_tests_pass(&self) -> bool {
        self.tests_total > 0 && self.tests_passed == self.tests_total
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum EvolutionVerdict { Kept, RolledBack(String), AwaitingHumanPublish }
pub struct EvolutionLoop { pub generation: u32, pub current: Score,
    pub audit: Vec<String>, last: String }
impl EvolutionLoop {
    pub fn new(generation: u32, current: Score) -> Self {
        Self { generation, current, audit: vec![], last: "genesis".into() } }
    fn log(&mut self, entry: &str) {
        let e = format!("{}|gen{}|{}", self.last, self.generation, entry);
        self.last = tag(&e); self.audit.push(e);
    }
    /// Evaluate a candidate generation. Kept only if all tests pass AND the
    /// measured score strictly improves; otherwise rolled back. Even a kept
    /// generation waits for human publish approval before release.
    pub fn evaluate(&mut self, proposal: &str, candidate: Score) -> EvolutionVerdict {
        self.log(&format!("propose:{proposal}"));
        if !candidate.all_tests_pass() {
            self.log("rollback:tests-failing");
            return EvolutionVerdict::RolledBack("tests failing".into());
        }
        if candidate.value() <= self.current.value() {
            self.log("rollback:not-measurably-better");
            return EvolutionVerdict::RolledBack("not measurably better".into());
        }
        self.generation += 1; self.current = candidate;
        self.log("kept:awaiting-human-publish");
        EvolutionVerdict::AwaitingHumanPublish
    }
    /// Human gate: publish only after explicit human approval. Money/KYC
    /// actions are never part of an evolution step (see Policy tier gate).
    pub fn publish(&mut self, human_approved: bool) -> EvolutionVerdict {
        if human_approved { self.log("published:human-approved"); EvolutionVerdict::Kept }
        else { self.log("publish:held-by-human");
            EvolutionVerdict::RolledBack("human did not approve publish".into()) }
    }
    pub fn audit_intact(&self) -> bool {
        let mut prev = "genesis".to_string();
        for e in &self.audit {
            if !e.starts_with(&format!("{prev}|")) { return false; }
            prev = tag(e);
        }
        prev == self.last
    }
}

// ---------- 9. Self-hosted resident agent: user's own laptop/PC ----------
// Vision (Al, 1 Jan 2027): the agent repairs itself, embedded in the user's
// own laptop/PC — local-first, data belongs to the user, offline-capable,
// generation updates with backup + rollback, permission before action.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HostOs { Windows, Linux, MacOs, Other }
#[derive(Clone, Debug)]
pub struct SelfHostProfile { pub os: HostOs, pub ram_mb: u32, pub disk_free_mb: u32,
    pub data_local_only: bool, pub offline_capable: bool }
impl SelfHostProfile {
    /// Minimums chosen for old hardware: 1 GB RAM, 256 MB free disk.
    pub fn readiness(&self) -> Result<(), Vec<String>> {
        let mut missing = vec![];
        if self.ram_mb < 1_024 { missing.push(format!("ram {}MB < 1024MB", self.ram_mb)); }
        if self.disk_free_mb < 256 { missing.push(format!("disk {}MB < 256MB", self.disk_free_mb)); }
        if !self.data_local_only { missing.push("data must stay local (user-owned)".into()); }
        if missing.is_empty() { Ok(()) } else { Err(missing) }
    }
    pub fn installer_name(&self) -> &'static str {
        match self.os { HostOs::Windows => "amanah-setup.msi (or portable zip)",
            HostOs::Linux => "amanah-linux.tar.gz (or AppImage)",
            HostOs::MacOs => "amanah-macos.zip", HostOs::Other => "build from source (cargo)" }
    }
}
/// Generation update on the user's device. Applies only with backup +
/// passing tests + human approval; works offline if the package is local.
#[derive(Clone, Debug)]
pub struct UpdatePlan { pub from_generation: u32, pub to_generation: u32,
    pub backup_ready: bool, pub tests_pass: bool, pub human_approved: bool,
    pub package_local: bool, pub online: bool }
impl UpdatePlan {
    pub fn steps(&self) -> Vec<&'static str> {
        vec!["backup current generation", "run full test suite",
            "measured score must improve", "human approves",
            "switch generation", "verify audit log intact",
            "rollback to backup on any failure"]
    }
    pub fn can_apply(&self) -> Result<(), Vec<String>> {
        let mut blocked = vec![];
        if self.to_generation <= self.from_generation { blocked.push("not a newer generation".into()); }
        if !self.backup_ready { blocked.push("backup not ready".into()); }
        if !self.tests_pass { blocked.push("tests not passing".into()); }
        if !self.human_approved { blocked.push("human approval missing".into()); }
        if !self.package_local && !self.online { blocked.push("offline and package not local".into()); }
        if blocked.is_empty() { Ok(()) } else { Err(blocked) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fact(k:&str,v:&str,src:&str,at:u64,ttl:u64)->Fact{
        Fact{key:k.into(),value:v.into(),source:src.into(),recorded_at:at,ttl_secs:ttl,confidence_pct:90}}
    #[test] fn memory_recall_with_provenance(){ let mut m=Memory::new();
        m.remember(fact("balance","0.50","dashboard",100,3600),100).unwrap();
        assert!(m.recall("balance",200).unwrap().provenance().contains("dashboard")); }
    #[test] fn memory_conflict_blocked(){ let mut m=Memory::new();
        m.remember(fact("level","3","screen",100,3600),100).unwrap();
        assert!(m.remember(fact("level","4","guess",110,3600),110).is_err()); }
    #[test] fn memory_expires(){ let mut m=Memory::new();
        m.remember(fact("quota","12","api",100,60),100).unwrap();
        assert!(m.recall("quota",1000).is_none()); assert_eq!(m.stale(1000),1); }
    #[test] fn expired_fact_no_conflict(){ let mut m=Memory::new();
        m.remember(fact("quota","12","api",100,60),100).unwrap();
        assert!(m.remember(fact("quota","0","api",1000,60),1000).is_ok()); }
    #[test] fn claim_needs_evidence(){ let c=Claim{text:"published".into(),evidence:vec![],
        required:vec!["url".into()]}; assert!(matches!(c.check(),Verdict::Unproven(_))); }
    #[test] fn claim_verified_with_url(){ let c=Claim{text:"published".into(),
        evidence:vec!["url https://example.test/x".into()],required:vec!["url".into()]};
        assert_eq!(c.check(),Verdict::Verified); }
    #[test] fn claim_missing_named(){ let c=Claim{text:"paid".into(),
        evidence:vec!["screenshot".into()],required:vec!["receipt".into(),"amount".into()]};
        match c.check(){Verdict::Unproven(m)=>assert_eq!(m.len(),2),_=>panic!()} }
    #[test] fn board_anti_duplicate(){ let mut b=Board::new(); b.post("t1").unwrap();
        assert!(b.post("t1").is_err()); }
    #[test] fn board_lock_exclusive(){ let mut b=Board::new(); b.post("t1").unwrap();
        b.lock("t1","agent-a").unwrap(); assert!(b.lock("t1","agent-b").is_err()); }
    #[test] fn board_handoff_then_finish(){ let mut b=Board::new(); b.post("t1").unwrap();
        b.lock("t1","agent-a").unwrap(); b.handoff("t1","agent-a","agent-b").unwrap();
        b.finish("t1","agent-b","url proof").unwrap();
        assert!(matches!(b.state("t1"),Some(TaskState::Done(_)))); }
    #[test] fn board_done_needs_proof(){ let mut b=Board::new(); b.post("t1").unwrap();
        b.lock("t1","agent-a").unwrap(); assert!(b.finish("t1","agent-a","").is_err()); }
    #[test] fn policy_read_write_publish(){ let mut p=Policy::new(Tier::Publish);
        assert!(p.allow(Tier::Read,"check")); assert!(p.allow(Tier::Publish,"post")); }
    #[test] fn policy_money_never_auto(){ let mut p=Policy::new(Tier::Identity);
        assert!(!p.allow(Tier::Money,"deposit")); assert!(!p.allow(Tier::Identity,"upload-id")); }
    #[test] fn policy_above_grant_denied(){ let mut p=Policy::new(Tier::Read);
        assert!(!p.allow(Tier::Write,"edit")); }
    #[test] fn audit_chain_intact(){ let mut p=Policy::new(Tier::Write);
        p.allow(Tier::Read,"a"); p.allow(Tier::Money,"b");
        assert!(p.audit_intact()); assert_eq!(p.audit.len(),2); }
    fn plan()->Plan{ Plan{goal:"first payout".into(),deadline:1000,steps:vec![
        Step{id:"build".into(),depends_on:vec![],done:false,retries:0},
        Step{id:"publish".into(),depends_on:vec!["build".into()],done:false,retries:0},
        Step{id:"verify".into(),depends_on:vec!["publish".into()],done:false,retries:0}]} }
    #[test] fn plan_ready_respects_deps(){ let p=plan(); assert_eq!(p.ready(),vec!["build"]); }
    #[test] fn plan_progress(){ let mut p=plan(); p.complete("build");
        assert_eq!(p.progress(),(1,3)); assert_eq!(p.ready(),vec!["publish"]); }
    #[test] fn plan_recovery_escalates(){ let mut p=plan();
        assert_eq!(p.fail("build"),"retry"); assert_eq!(p.fail("build"),"retry");
        assert_eq!(p.fail("build"),"escalate-to-human"); }
    #[test] fn plan_overdue(){ let p=plan(); assert!(p.overdue(2000)); assert!(!p.overdue(500)); }
    #[test] fn identity_signs_work(){ let i=Identity::new("agent-al");
        assert!(i.sign("repo v1").starts_with("agent-al:")); assert_ne!(i.sign("a"),i.sign("b")); }
    #[test] fn reputation_from_verdicts(){ let mut i=Identity::new("agent-al");
        i.record(&Verdict::Verified); i.record(&Verdict::Verified);
        i.record(&Verdict::Unproven(vec!["url".into()])); assert_eq!(i.reputation_pct(),66); }
    #[test] fn tag_stable(){ assert_eq!(tag("amanah"),tag("amanah")); assert_ne!(tag("a"),tag("b")); }
    #[test] fn used_phone_budget_small(){ assert!(DeviceProfile::UsedPhone.fits(1_500,500_000));
        assert!(!DeviceProfile::UsedPhone.fits(50_000,500_000)); }
    #[test] fn saver_drops_optional_keeps_safety(){ let tasks=[("safety-check",false),("fancy-render",true)];
        assert_eq!(DeviceProfile::UsedPhone.saver_plan(&tasks),vec!["safety-check"]);
        assert_eq!(DeviceProfile::Standard.saver_plan(&tasks).len(),2); }
    #[test] fn offline_queue_waits_then_syncs(){ let mut q=OfflineQueue::new();
        q.enqueue("post-1").unwrap(); q.enqueue("post-2").unwrap();
        assert!(q.enqueue("post-1").is_err());
        assert!(q.drain_when_online(false).is_empty()); assert_eq!(q.waiting(),2);
        assert_eq!(q.drain_when_online(true),vec!["post-1","post-2"]); assert_eq!(q.waiting(),0); }
    #[test] fn cost_estimate_honest_math(){
        // 2000 tokens @ 100 microUSD/1k = 200; 5W*3600s=0.005kWh @200_000 microUSD/kWh=1000
        assert_eq!(estimate_cost_microusd(2_000,100,5,3_600,200_000),1_200);
        assert_eq!(estimate_cost_microusd(0,100,0,0,200_000),0); }
    fn score(pass:u32,total:u32,bench:u32,ver:u32,rej:u32)->Score{
        Score{tests_passed:pass,tests_total:total,bench_ms_x100:bench,verified_claims:ver,rejected_claims:rej} }
    #[test] fn evolution_keeps_only_measurably_better(){
        let mut e=EvolutionLoop::new(1,score(22,22,164,10,1));
        assert_eq!(e.evaluate("faster-check",score(26,26,119,12,1)),
            EvolutionVerdict::AwaitingHumanPublish);
        assert_eq!(e.generation,2); }
    #[test] fn evolution_rolls_back_failing_tests(){
        let mut e=EvolutionLoop::new(1,score(22,22,164,10,1));
        assert!(matches!(e.evaluate("broken",score(20,26,50,99,0)),
            EvolutionVerdict::RolledBack(_)));
        assert_eq!(e.generation,1); }
    #[test] fn evolution_rolls_back_not_better(){
        let mut e=EvolutionLoop::new(1,score(22,22,164,10,1));
        assert!(matches!(e.evaluate("same",score(22,22,164,10,1)),
            EvolutionVerdict::RolledBack(_))); }
    #[test] fn evolution_publish_needs_human(){
        let mut e=EvolutionLoop::new(1,score(22,22,164,10,1));
        e.evaluate("better",score(26,26,119,12,1));
        assert!(matches!(e.publish(false),EvolutionVerdict::RolledBack(_)));
        assert_eq!(e.publish(true),EvolutionVerdict::Kept);
        assert!(e.audit_intact()); assert!(e.audit.len()>=4); }
    #[test] fn selfhost_old_laptop_ready(){
        let p=SelfHostProfile{os:HostOs::Windows,ram_mb:4_096,disk_free_mb:2_048,
            data_local_only:true,offline_capable:true};
        assert!(p.readiness().is_ok()); assert!(p.installer_name().contains("msi")); }
    #[test] fn selfhost_blocks_weak_or_cloud_data(){
        let p=SelfHostProfile{os:HostOs::Linux,ram_mb:512,disk_free_mb:100,
            data_local_only:false,offline_capable:true};
        assert_eq!(p.readiness().unwrap_err().len(),3); }
    fn update()->UpdatePlan{ UpdatePlan{from_generation:1,to_generation:2,
        backup_ready:true,tests_pass:true,human_approved:true,package_local:true,online:false} }
    #[test] fn update_applies_offline_with_local_package(){
        assert!(update().can_apply().is_ok()); assert_eq!(update().steps().len(),7); }
    #[test] fn update_refuses_without_backup_tests_human(){
        let mut u=update(); u.backup_ready=false; u.tests_pass=false; u.human_approved=false;
        assert_eq!(u.can_apply().unwrap_err().len(),3);
        let mut u2=update(); u2.package_local=false; // offline, no local package
        assert!(u2.can_apply().is_err()); }
}

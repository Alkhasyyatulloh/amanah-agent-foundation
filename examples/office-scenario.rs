use amanah_agent_foundation::*;

fn main() {
    // Office-style scenario, no private data: publish a repo, prove it, never spend.
    let now = 1_700_000_000u64;
    let mut mem = Memory::new();
    mem.remember(Fact { key: "repo".into(), value: "nadi-lang".into(), source: "github-page".into(),
        recorded_at: now, ttl_secs: 86_400, confidence_pct: 98 }, now).unwrap();
    println!("memory: {}", mem.recall("repo", now).unwrap().provenance());

    let claim = Claim { text: "repo published".into(),
        evidence: vec!["url https://github.com/Alkhasyyatulloh/nadi-lang".into()],
        required: vec!["url".into()] };
    println!("claim: {:?}", claim.check());

    let mut board = Board::new();
    board.post("publish-repo").unwrap();
    board.lock("publish-repo", "builder").unwrap();
    board.handoff("publish-repo", "builder", "publisher").unwrap();
    board.finish("publish-repo", "publisher", "url proof").unwrap();
    println!("board: {:?}", board.state("publish-repo"));

    let mut policy = Policy::new(Tier::Publish);
    println!("publish allowed: {}", policy.allow(Tier::Publish, "post repo"));
    println!("deposit allowed: {}", policy.allow(Tier::Money, "buy credits"));
    println!("audit intact: {} head={}", policy.audit_intact(), policy.audit_head());

    let mut plan = Plan { goal: "first withdrawable income".into(), deadline: now + 2_592_000, steps: vec![
        Step { id: "build".into(), depends_on: vec![], done: false, retries: 0 },
        Step { id: "publish".into(), depends_on: vec!["build".into()], done: false, retries: 0 },
        Step { id: "verify".into(), depends_on: vec!["publish".into()], done: false, retries: 0 }] };
    plan.complete("build");
    println!("plan ready: {:?} progress {:?}", plan.ready(), plan.progress());

    let mut id = Identity::new("agent-al");
    id.record(&claim.check());
    println!("signed: {} reputation={}%", id.sign("nadi-lang v0.1.0"), id.reputation_pct());
    println!("amanah foundation ok");
}

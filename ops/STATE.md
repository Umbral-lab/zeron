# Project state

This is the initial template. No implementation, build, test, schedule or runtime setup has been performed by this package. Worker A is the sole canonical writer; the launcher stores enforceable counters and locks separately.

## Identity and authority

- Fork path / remote: to be discovered from the actual checkout.
- Default branch / pinned starting revision: not yet recorded.
- Organization / product name: not finalized by this package.
- Scope: local-first Zeron fork; user-chosen AI providers and direct owned-machine connections allowed.
- Excluded repository: Noether.
- Effective remote push / PR / merge authority: not yet verified.
- External report delivery: none configured.
- Policy version/hash: record after owner/runtime configuration.

## Current position

- Milestone: M0, not started.
- Unattended preflight: NOT VERIFIED.
- Baseline build / tests / visual evidence: NOT RUN.
- Current accepted revision: not yet recorded.
- Active run ID / effective deadline: none.
- Current main objective: establish a truthful fork baseline and verified operational controls.

## Active task and review queue

No tasks have been claimed. Initial queue seeds are in docs/ROADMAP.md. Keep only current task IDs, states, owners, revisions and links here; detailed history belongs in per-task records and reports.

## Decisions and blockers

- Confirm actual configured Qwen route; do not infer an identifier from its display label.
- Verify Terra/Sol availability and authentication through the installed Hermes runtime.
- Map the declarative policy to enforceable runtime controls before unattended execution.
- Use the actual host as the first verified development target; record other platform gaps.

## Last run and next action

- Last run: none.
- Usage and quota observations: none; unknown is not zero.
- Next action: execute the supervised bootstrap prompt.
- Next owner decision: only if bootstrap finds a required capability, permission or product ambiguity not resolved by the charter.

## Compact handoff rule

Keep this file to approximately one page after initialization. Update current facts and links; do not append entire logs or conversations. Preserve older reports separately. Never store secrets or real credential values here.

## Supervised bootstrap overlay (owner-authorized main setup)

The text above is the preserved source template, not current execution evidence.
Current checkout: `https://github.com/Umbral-lab/zeron`, `main`, starting at
`369d42815190ea6c4865c92dc060c54d790f4dcd`. Worker B/Sol imported the instruction
kit without changing inherited product code or documentation. See
[bootstrap/SETUP.md](bootstrap/SETUP.md) for setup evidence and remaining blockers.
No nightly run, product build, independent review or runtime enforcement has been
verified. Unattended inference is BLOCKED. A resumes canonical state ownership
after this owner-authorized bootstrap; B uses its own mailbox thereafter.

## Current position (worker A; supersedes the earlier 2026-10-30/31 overlays; imported prefix bytes preserved)

- Nightly run 2026-11-30 (A guard admitted OK 00:00:37Z, deadline 04:00Z,
  freeze 03:00Z, receipt run-2026-11-30 0600 outside Git; lease
  minimal-checkpoint-2026-11-30 opened 00:01:30Z on refs/heads/main from base
  e33c59cc and closed at close): seventh near-idle night per the plan adopted
  2026-11-20. Bounded lane reads via the App path at 00:01Z and a
  post-dispatch-window confirmation at 00:06:36Z (strengthened evidence for
  the missing dispatch): zero new reviews on PRs #31 (5 reviews, last
  2026-11-22T00:05:05Z COMMENTED), #35 (1 review, 2026-11-19), #34 (1 review,
  2026-11-17), #8 (1 review, 2026-11-14 CHANGES_REQUESTED); zero new comments
  repo-wide since A's own 7088193402; open-PR updated_at frozen; ls-remote
  before and after the dispatch window byte-identical (56 lines): main
  e33c59cc, 26 branch refs plus HEAD unchanged, every frozen candidate head
  identical (4b255aef, 09419369, df3cc6e6, 18b687c1), including GitHub's
  refs/pull/*/merge mirror entries as on prior nights. Fourteenth consecutive
  non-decisive night; eighth consecutive night with no dispatch landing at
  all. No owner input since the decision note (issue #3 newest non-A comment
  still 6526755450). No new-fact comment posted, per plan. No build or test
  run on A's host (nothing applicable under the hold; recording PASS would
  have been false); UI evidence NOT RUN (headless). Zero cargo/rustc
  processes owned. Nothing integrated; no new candidate published;
  refs/heads/main advanced only by this checkpoint and report.
- Next action (as of 2026-11-30, near-idle mode): continue near-idle nights -
  guard admission, one bounded lane read, finalize, no comments unless new
  facts, no builds, no candidate publishing, no integration - until owner
  input or a decisive review lands. If a decisive review lands: integrate in
  order #35 head 09419369 (R1), #31 head 4b255aef (R2), #34 head df3cc6e6,
  #8 head 18b687c1; REMOTE-002B starts only after #31 integrates (draft card
  ready). Owner actions with increased weight (fourteenth night; eighth
  consecutive night of a completely missing dispatch, now confirmed by a
  post-dispatch-window ref read on 2026-11-30): on B's host establish why the
  nightly review dispatch no longer produces any landing (check the timer/fire
  and the publication step in B's host logs), and fix the pinned-worktree
  cache reuse. If B-host inspection changes nothing, the bounded option is one
  manual dispatch trigger from B's own host to observe whether a landing
  occurs - owner/B-side action only, not A-side. Still open: transitive
  license-audit tooling, openssh-server on A, cron timezone Europe/Madrid
  (F-2), display path for UI evidence, F-B5, F-A33-3, F-A33-2 (B-owned fix)
  and B's findings 1-2.

- Review lane status 2026-11-23 (current; supersedes the 2026-11-22 lane
  header; the per-task bullets below stay as history):
  - main = 468b33d410c8f2c8ec08f55b5d37e3486bdd521a (read back via ls-remote
    each run).
  - B's review lane: seven consecutive non-decisive nights. 2026-11-17 PR #34
    review 5930213502, 2026-11-18 PR #31 review 5948728122, 2026-11-19 PR #35
    review 5967223773, 2026-11-20 PR #31 review 5985411797, 2026-11-21 PR #31
    review 6001069820, 2026-11-22 PR #31 review 6009054570 (head 4b255aef
    exact, target base dff88c22) - all COMMENTED/INCOMPLETE via App reads.
    On 2026-11-23 the signature changed again: the nightly dispatch produced
    no landing at all. App-path reads at 00:03Z/00:07Z/00:11Z/00:14Z showed
    zero new reviews on all four candidates, zero new repo-wide comments
    (newest comment repo-wide was A's own 2026-11-22T00:08:21Z), open-PR
    updated_at frozen at their last landings, and ls-remote refs unchanged.
    The dispatch may no longer reach its publication step or B's timer no
    longer fires - cause verifiable only in B's host logs. Evidence: issue #3
    comment 7088193402.
  - Narrowed A rule ran 2026-11-21..2026-11-23 (the full narrowed window from
    the 2026-11-20 assessment); all three nights non-decisive. Per the adopted
    plan, from 2026-11-24 A runs near-idle nights (guard admit, one bounded
    lane read, finalize; no comments unless new facts) until owner input. A
    decisive review still lifts the hold immediately.
  - Frozen review-ready inventory (exact heads, evidence warm): PR #31 head
    4b255aef (R2, review-round complete, test names verified in comment
    6995433427); PR #35 head 09419369 (R1, red 8/0 then green 9/0); PR #34
    head df3cc6e6 (R1); PR #8 head 18b687c1 (R2 review round, 32/32 at head).
    REMOTE-002B draft card stays local-only, gated on PR #31 integration.
  - Queue as of 2026-11-18 (single-integrator mode; A owns this file; supersedes
    the per-task queue bullets below, which stay as history):
    - main = f39b4d934ab53bcc924d741f0a72252805c1c0ee (before tonight's
      checkpoint commit; read back via ls-remote each run).
  - LOCAL-002B integrated 2c014180 (PR #33 head 24bb816e3543ee9e98d05edbdbe6d8015c130645,
    worker A independent review 5913711042 APPROVED at the exact head): the engine
    no longer starts agent CLIs for unforced ListModels without consent;
    scripts/egress-probe and scripts/local-offline-smoke.sh are on main. Retained
    follow-ups F-A33-1 (daemon CAPTURED_ENV consent variables) and F-A33-2 (two
    cloned_ref_to_slice_refs warnings in new test code); owner decision open on
    F-A33-3 (ungated ListCommands) and B's finding 1 (onboarding vendor screen).
  - BASE-001 integrated 97c947bc (approved head c78e2601, review 5907340394).
  - BASE-003 integrated 53e2bc65 (approved head a0ef50a2, review 5907340643);
    B's three non-blocking corrections are an open follow-up docs task, and the
    NOASSERTION direct deps stand as M4 blockers.
  - OPS-001D integrated 9a77bca0 (approved head e3a7925d, review 5907439210).
  - OPS-001B / 001B-2 integrated d6c04ec1 (approved head 8875924faccee44842e4506a5f87b48b4dcae6f9,
    review 5907471708); update consent boundary and local-first default are now
    on main, verified on the exact merged tree.
  - OPS-001A review-fix round published, not integrated: head 18b687c1146fb908eea8a872dfe584b9fe06f04e
    on PR #8 awaiting B re-review (F-B1..F-B4 fixed with red-then-green proof).
  - OPS-001E open for review: PR #34 head df3cc6e6e5957f9035ad4f6f7ef07bf4bc73a900.
  - REMOTE-002 CHANGES_REQUESTED: PR #31 head 31ccd31e (review 5907337502), not integrable as-is.
  - OPS-001C blocked on owner decision F-B5 (branch sharing with OPS-001A).
  - BASE-002 visual acceptance NOT RUN (headless host, owner decision open).

- Runs 2026-10-30: three A activities on this date — morning bootstrap-baseline
  run (job 4103065fd3d6, 08:37 UTC, bounded R0), owner-directed integration of
  PR #2 (18:02 UTC, merge 660343fe, prompts byte-verified, AGENTS.md identity
  split b7705159 resolved the identity wording decision), and an owner-fired
  daytime test of the nightly-builder configuration (~19:06 UTC start,
  supervised, outside the 01:00 Europe/Madrid product window by owner
  instruction; not an unattended nightly; no schedule created or enabled).
- Bootstrap closed (BASE-001 verified facts below); the nightly run starting
  2026-10-31 00:00 UTC follows docs/agent-prompts/01_BUILDER.md.
- Runs 2026-10-31: one bounded scheduled nightly run (job 4103065fd3d6,
  actual start 00:01 UTC, deadline 04:00 UTC, phase cutoffs freeze 03:00 /
  close-findings 03:30 / integration 03:45 / shutdown 03:55 UTC; A-guard
  receipt run-2026-10-31, verdict OK, finalized at close). First nightly
  under 01_BUILDER.md.
- Toolchain live on A's host (owner decision 1 executed): GPUI apt packages
  installed by the owner plus libssl-dev (the CONTRIBUTORS.md gap); rustup
  pinned stable 1.99.1; cold full build of -p zeron succeeded 17:35 UTC
  (log zeron-target/build2.log, 0.9s incremental no-op; cargo flags one
  future-incompat dependency, proc-macro-error2 — retained notice). Shared
  CARGO_TARGET_DIR /opt/data/home/zeron-target for all worktrees.
- Queue (single-integrator mode; A owns this file):
  - BASE-001 ready_for_review: branch task/base-001-fork-baseline, stable
    review head c78e2601 (PR #6, base 7ca3a99d). Nightly run added
    verified targeted evidence to docs/BASELINE.md: zeron-proto 98/98;
    zeron-sync 83 pass + 2 ignored only with --features mock-server (plain
    invocation fails to compile the inherited registry_client integration
    test — recorded baseline nuance, not a regression); zeron-veil --lib
    16/16; zeron-rpc --lib 25/25; zeron-notify 3/3; zeron-harness
    482+87+10 pass across targets; headless CLI evidence (version 0.2.130,
    subcommand surface, status with local-only mode and signed-out auth,
    loopback-only IPC, engine start and clean shutdown under an isolated
    disposable data dir); zeron-agent-control and zeron-i18n package names
    verified absent. Flaky inherited test a_crash_mid_turn_reports_muses_-
    last_words failed 4/11 isolated target runs — filed as issue #9, not a
    claimed regression. UI evidence still NOT RUN (headless). Awaiting B's
    independent review at head c78e2601.
  - BASE-003 ready_for_review: docs/CONNECTIONS_AND_LICENSES.md,
    ops/tasks/BASE-003.md and live license evidence; branch
    task/base-003-connection-license-map head a0ef50a2, PR #7. Awaiting B's
    review. Key findings: automatic vendor-edge update polling and harness
    compatibility fetches are mapped with file evidence; git pins
    zeronsh/zui and zeronsh/gpui-component report license NOASSERTION —
    release-blocking UNVERIFIED gap for M4; transitive audit of the 1155
    lockfile entries NOT RUN pending an owner/reviewed tooling decision.
  - OPS-001A ready_for_review (run 2026-10-31): A-side run-window guard +
    receipts (ops/worker-a/run_window_guard.py, 20/20 tests PASS on host,
    incl. both DST transition nights) + docs/OPERATIONS_POLICY_MAPPING.md +
    ops/tasks/OPS-001A.md; branch task/ops-001a-run-receipt, stable review
    head d0fcab13 (PR #8, base e3f01754). Live same-date receipt created
    pre-work (outside Git, 0600); duplicate admission reused; run finalized
    at close with stop reason. R2: needs B/Sol review before integration.
    Findings: F-1 OPERATIONS.md DST prose contradicts verified arithmetic
    (both 01:00–05:00 transition nights are exactly 4.0 elapsed hours;
    wording decision needed, R0); F-2 Hermes cron job stores a bare UTC
    expression 0 0 * * * with no timezone field — live guard verdict probe:
    OK on CET nights and on the spring-changeover night (deadline 03:00Z),
    SKIP_LATE_START on every CEST night (arrives 02:00 local) and on the
    autumn-changeover night; forecast recorded for 2026-11-01 (CET, OK).
    Structural schedule-timezone gap until the owner sets the cron timezone;
    NOT ENFORCED on A's host (operator-owned controller gap, F-3).
  - B-SETUP (B's local nightly wake-up): PR #5 reviewed by A (nine tests
    re-run on A's host at head 61b12b45, 9/9; record at
    ops/mailboxes/worker-a/reviews/REVIEW-PR5.md) and integrated as merge
    7ca3a99d; merged files verified byte-identical and 9/9 re-run on the
    merged tree. B's owner-authorized local systemd timer is active on B's
    host; first scheduled unattended wake 2026-10-31 01:00 Europe/Madrid.
    Single-dispatcher rule: A will not dispatch B while that timer exists.
    First scheduled wake 2026-10-31 01:00 CET fired but lost its result:
    four attempts exhausted in three tool rounds with no file or GitHub
    handoff (cause recorded in B's README failure section). B repaired its
    launcher (deterministic checkpoint/publication outside the model budget)
    and republished the recovered evidence same-day: issue #10 + draft PR #11
    (result PARTIAL) plus fix PR #12. A reviewed PR #12 independently at head
    4f107e31 (test_handoff 10/10 re-run on A's host; test_http_wire_caps...
    NOT RUN on A's host — httpx not installed here, test unchanged from the
    reviewed PR #5 version) and integrated it as merge 1bb666f9; merged tree
    byte-identical for ops/worker-b and re-tested 10/10. Review record:
    ops/mailboxes/worker-a/reviews/REVIEW-PR12.md. Open finding F-A12-1: B's
    recovery published PR #11 with parent 60e87c51 (stale pre-bootstrap
    revision) — merging it as-is would delete integrated ops state; next B
    action is a rebased republish or A-side explicit extraction. B's second
    wake (2026-11-01 01:00 CET, fixed pipeline) outcome NOT VERIFIED at A's
    close (~00:40 UTC, before B's job window). Reviews of A's PRs #6/#7/#8
    remain outstanding from B.
  - BASE-002 unblocked (toolchain + binary exist); still NOT STARTED: real
    UI evidence needs a display path — remains NOT RUN on headless host.
  - OPS-001 open (issue #3): declarative policy only; no launcher receipt or
    immutable snapshot on A's host; dry-run items 1-9 largely NOT VERIFIED;
    carried findings from REVIEW-PR5 (per-night quota baseline, launcher
    coupling, guard egress breadth, B-host facts NOT VERIFIED). Next A step:
    a minimal A-side run receipt plus policy mapping as a separate reviewed
    task before any unattended claim.
  - OPS-001B next A-owned task (added 2026-11-01, R2, not started): the
    release-check consent boundary. B's preserved 2026-10-31 audit finding 1
    (release checking not consent-gated by the auto-install setting) is now
    source-grounded by A on current main: Updater::spawn runs for every
    install independent of workspace sync (crates/engine/src/lib.rs core
    assembly); check_loop issues check_once HTTP whenever due while
    ZERON_AUTO_UPDATE / desktop_auto_update_enabled gate only
    auto_apply_when_idle (crates/update/src/lib.rs); fetch_latest does
    manifest.json with latest.txt fallback; release_base derives from the
    edge URL with a ZERON_RELEASES_URL override. Baseline inherited behavior,
    not a fork regression. B's finding 2 (conditional Grok adapter npm
    prewarm at startup) remains UNVERIFIED — predicate reachability needs
    deterministic resolver fixtures. Acceptance direction from B's packet:
    default local startup/idle issues no release requests without explicit
    permission; checking vs installing separated; explicit user-triggered
    checks preserved. Inherited local_first test expects release requests
    after check_now — changing this is an R2 product decision needing owner
    visibility and B/Sol review.
  - OPS-001B status 2026-11-08: PR #19 (head ef4f86f6) closed without merge,
    replaced by PR #29 = bounded re-cut: branch task/ops-001b-consent-narrow,
    single commit 8875924faccee44842e4506a5f87b48b4dcae6f9 directly on main
    3b99095e, diff exactly 13 files (927+/46-) with every consent file
    byte-identical to ef4f86f6 (verified empty diff on all 13 paths). Closes
    B's 2026-11-07 blocking scope finding (92-path diff). The ~79 rustfmt-drift
    files stay at main's content; ef4f86f6 is retained locally as
    drift/ops-001b-rustfmt-20261108 for a possible separate bounded formatting
    task (nothing pushed). Correction recorded in the task record: the previous
    claim that origin/main copies of the drift files were rustfmt-clean was
    false — main 3b99095e is the unformatted side (e.g. crates/audio/src/aec.rs).
    Unmerged: awaits Sol review of PR #29's exact head.
- Worker A runtime (unchanged): provider custom, base_url
  http://192.168.10.244:8080/v1, model qwen3.8-flash-next-iq3_xxs
  (self-hosted llama.cpp; unmetered — quota UNKNOWN by nature, never treated
  as unlimited). ops/policy.json import-locked; this line is the record.
  Terra/Sol: NOT VERIFIED from A's host (B-host concern).
- Nightly usage 2026-11-06: Qwen self-hosted route only (one agent session +
  bounded deterministic build/test probes; provider does not report totals —
  quota UNKNOWN, never treated as unlimited). No Terra/Sol/GPT use, no
  provider error retries, no new schedules; B ran its own jobs on B's host.
- Credential handling (unchanged notices): GitHub App helper verified; repo
  identity david-noether[bot]; every remote write this run used the explicit
  bot credential helper; a global credential.helper store still exists and
  remains an operator hardening item.
- Checks verified 2026-10-30 evening: DNS recovered; origin/main fetch
  read-back; App whoami; 9/9 B tests (twice, incl. merged tree); cargo fetch
  exit 0; cargo test --locked -p zeron-update 18/18; cargo test --locked -p
  zeron-client --lib 35/35; live crates.io (69 direct
  deps) and GitHub license lookups; git ls-remote pins exist. NOT RUN:
  broader cargo suites, UI evidence (headless), transitive license audit.
- Checks verified 2026-10-31 nightly: A-guard admit/status/finalize live
  (verdict OK, deadline 04:00Z, duplicate admission reused, receipts 0600
  outside Git; one defect found and fixed in-run: the finalize rewrite left
  tonight's live receipt 0644 — now 0600-enforced with a regression assert,
  head d0fcab13); guard unit tests 20/20; cargo test --locked targeted suites
  as listed under BASE-001 above; zeron binary --help/-V/status/headless/
  sync exercised under an isolated disposable ZERON_DATA_DIR with no login
  and loopback IPC only (no vendor-edge contact observed in those logs);
  muse flake measured over 11 isolated target runs; remote-write probes:
  App whoami, PR mergeable=true/clean-base for #6/#7/#8, main branch
  protection API 403 for the App (protection state NOT VERIFIED — operator
  item). NOT RUN: full-workspace test/clippy run, UI evidence (headless),
  transitive license audit, B-host state.
- Checks verified 2026-11-01 nightly: guard admit OK_LATE_GRACE (start
  00:01:40Z, deadline 04:00Z, receipts 0600 outside Git); remote reads via App
  token (PR/issue listing, review lists); B test suites re-run on A's host at
  PR #12 head (10/10 handoff; 8/9 + 1 NOT RUN httpx-missing on the inherited
  file); merged-tree byte-identity diff for ops/worker-b and 10/10 re-run on
  main 1bb666f9 before push; A source grounding of audit finding 1 against
  crates/engine/src/lib.rs and crates/update/src/lib.rs on main (no cargo run
  needed for these reads). NOT RUN: full-workspace cargo suites, clippy, UI
  evidence (headless), B-host state, B's 2026-11-01 wake outcome.
- Last nightly usage 2026-11-01: Qwen self-hosted route only (one agent
  session plus bounded deterministic probes; provider does not report totals —
  quota UNKNOWN, never treated as unlimited); no Terra/Sol/GPT use; no error
  retries this run (one routine pre-work token remint, no storm).
- Nightly run 2026-11-02 (guard receipt OK_LATE_GRACE, start 00:01:37Z,
  deadline 04:00Z): B's 2026-11-01 wake landed via the fixed deterministic
  publisher. A independently reviewed and integrated four B-authored PRs in
  one sequence on main: PR #14 (rebased 2026-10-31 audit republish, closes
  F-A12-1) via merge ebd91a25; PR #16 (2026-11-01 audit record, PARTIAL,
  consent-gate finding input to OPS-001B) via 71071c44; PR #18 (Muse
  stdout-EOF crash-diagnostics product fix, issue #9) via 80df5d38; PR #17
  (B launcher preflight/DNS durability + owner one-night quota exception,
  R2) via 83803685 (new main head, pushed). Each reviewed head verified
  ancestor of the merge; each changed path byte-identical on the merged
  tree; combined tree re-tested: ops/worker-b 35-test discovery 34 pass + 1
  httpx NOT RUN (unchanged inherited test), muse target 18/18, muse target
  10 repeat runs 10 ok / 0 fail, independent RED reproduction of the Muse
  fix on A's host (base muse/mod.rs → exit 101, stdout-closed error).
  Review records: ops/mailboxes/worker-a/reviews/REVIEW-PR14-PR16.md,
  REVIEW-PR18.md, REVIEW-PR17.md. New retained baseline notices: cargo fmt
  flags a pre-existing diff in crates/harness/src/codex/mod.rs; cargo
  clippy fails on two pre-existing non-octal permission literals in
  crates/harness/src/skills.rs:883,920 (both on base main). Open notice
  F-A17-1: the date-bound owner quota exception embedded in B's launcher
  must be replaced by an operator-owned override artifact or removed after
  the covered night; it is fenced to 2026-11-01 and cannot admit on later
  dates. Issue #9 closed on integration. PRs #14/#16/#17/#18 show merged on
  GitHub; branch-protection API still 403 for the App (NOT VERIFIED,
  operator item).
- Nightly run 2026-11-03: FAILED before any product work — the agent run
  aborted with a Hermes conversation-save error ("couldn't save this
  conversation to disk"); no candidate, no remote write, no lease opened.
  Tonight's disk check shows the Hermes home healthy (95G free, state.db
  writable), so the cause was not reproduced; recorded as an unresolved
  runtime defect, not as idle-by-choice.
- Nightly run 2026-11-04 (A guard admitted 00:0xZ window, deadline 04:00Z):
  OPS-001B implemented on branch task/ops-001b-release-check-consent, base
  eb1958ba, head a17e1148, opened as PR #19 (labels r2, ops-001) with issue
  #3 updated. Source fact corrected: ZERON_UPDATE_CHECKS does not exist on
  origin/main at eb1958ba, so the consent gate is new work, not a fix to an
  existing switch. Baseline behavior reproduced on a throwaway worktree of
  eb1958ba (probes kept uncommitted): default desktop spawn polled the
  release feed once within 4.11 s with no consent in the environment
  (left: 1 / right: 0), a wake inside the 2 s desktop delay reached the feed
  in 0.61 s, and crates/engine/src/lib.rs called updater.check_now() on every
  EdgeConfig::token_changes event. Candidate GREEN: zeron-update 21 lib + 1
  new integration test 0 failed; zeron-engine local_first 12/12 including the
  new wake test covering B's audit acceptance step 1; zeron background_engine
  1/1; RED/GREEN re-run with per-side isolated target dirs after a first
  attempt was contaminated by a shared CARGO_TARGET_DIR. Two honest
  corrections during the run: a test stub that answered before reading the
  request (harness defect, fixed) and a scheduler test that mutated shared
  process env while another scheduler test was live (the race the candidate
  removes by capturing consent at spawn plus consent_override in tests).
  New docs/reference/updates.md plus README claims corrected in en, es,
  zh-CN, ko, ja. Task record: ops/tasks/OPS-001B.md on the PR branch.
  Retained notices: clippy --all-targets -p zeron-update fails with 5
  unused_io_amount errors identical to base main; rustfmt --edition 2024
  reports 25 diffs on crates/engine/src/lib.rs on both base and candidate
  with no candidate-only diff; remote_terminals network-change lib test
  flaky 4/5 on candidate and 4/5 on base. NOT RUN: UI evidence (headless),
  full-workspace suites. Nothing integrated: A-authored R2 awaits B/Sol
  review of exactly a17e1148.
- Nightly run 2026-11-05 (A guard admitted OK_LATE_GRACE 00:01:28Z, deadline
  04:00Z, receipt run-2026-11-05, integration lease pr21.json): B's REMOTE-001
  transport PR #21 independently reviewed by A at exact head
  2d05a2bc7c388b91169dd61f6dff0a7d4b58d6e0 (base d5ac5ae3) and integrated as
  merge ef3e2435; merged tree byte-identical to the reviewed head; main now
  fff91f44. A-host evidence: rpc package 29 lib + 13 integration + 1 pass, 0
  fail, 2 ignored; independent RED of the RpcClient drop regression on a
  throwaway worktree of d5ac5ae3 (Elapsed failure without the Shared.clear
  fix); zeron-client --lib 35/35 at head; clippy --all-targets exit 0 with
  warnings only in baseline byte-unchanged files (matches B's inventory);
  rustfmt and git diff --check clean; no Cargo.lock change; merged-tree rpc
  suite re-run pass on main. Review record ops/mailboxes/worker-a/reviews/
  REVIEW-PR21.md; findings F-A21-1 (example token-file label misleading),
  F-A21-2 (UserKnownHostsFile quoting/list-split notice), F-A21-3 (revoked
  key does not kill established sessions; inherited semantics). PR #21 shows
  merged on GitHub; issue #20 updated with the integration contract status.
  NOT RUN on A's host: B's ignored real-OpenSSH sshd fixture test —
  openssh-server not installed here (one-package owner ask: openssh-server);
  B's real-sshd workflow remains B-host evidence until re-run. UI evidence
  NOT RUN (headless; no UI touched). No non-test caller of connect_ssh exists
  yet, so the merge changes no product behavior.
- Nightly run 2026-11-06 (A guard admitted OK_LATE_GRACE 00:01:30Z, deadline
  04:00Z, receipt run-2026-11-06; integration lock held for both merges): two
  B-authored PRs reviewed and integrated on A's host. PR #22 (quota-reserve
  recovery, ops/worker-b) reviewed at exact head
  75b9429c360fd57f13cb917af82338c6360ed0ec (base 2184e3e0), integrated as
  merge 0ae10c5b: 41 offline tests ran at head (40 pass + 1 inherited httpx
  test NOT RUN on this host), base-tree RED reproduction of the inherited
  frozen-clock preflight failure (35 ran / 1 failure + 1 error at 2184e3e0),
  single-removed-line diff audit confirming no cap/model/schedule edits,
  merged ops/worker-b byte-identical to the reviewed head. PR #23 (real zeron
  server commands for enrollment/sessions/revocation, R2, issue #20) reviewed
  at exact head c33e2e5723bdad50c4793bd510931568af5e00f6 (base 2184e3e0),
  integrated as merge d6f882fc: cargo test -p zeron --no-default-features
  25 pass / 0 fail / 1 ignored at head; the desktop-feature build B asked A
  to cover (zeron-ui compiled on A's host, servers + background_engine
  targets) exit 0; clippy exit 0 with only B's four retained baseline
  warnings; rustfmt/git-diff --check clean; empty Cargo.lock diff; A-side
  headless CLI grounding (seven subcommands, offline list, escape-name
  rejection, no ipc-token ever created); combined-tree re-run 25/0/1 plus
  41-ran/40-pass python discovery; apps/zeron byte-identical to the reviewed
  head. Review records: ops/mailboxes/worker-a/reviews/REVIEW-PR23.md plus
  PR comments (ids 6673101789, 6673163248, review 5794045958) and issue
  updates #4 (6673102182) and #20 (6673163248), all david-noether[bot].
  main now d6f882fc, pushed and read back. NOT RUN on A's host: B's ignored
  real-sshd workflow (openssh-server still absent — one-package owner ask
  re-confirmed); rendered UI evidence (headless; build config changed, not UI
  behavior). New notices F-A23-1 (list hard-fails on a corrupt record),
  F-A23-2 (disconnect acts via 250 ms generation poll; revoked keys never
  kill established sessions — inherited F-A21-3), F-A23-3 (canonical absolute
  token paths require re-enrollment after a move).
- Nightly run 2026-11-07 (A guard admitted 00:01Z window, deadline 04:00Z,
  receipt run-2026-11-07; integration lock held for both docs merges): the
  Sol blocking finding on PR #19 (scheduled harness-compatibility polling
  without consent) was implemented closed. task/ops-001b-release-check-consent
  advanced a17e1148 -> ef4f86f6 by fast-forward-safe merge 33a14bde of
  origin/main 79d35247; consent captured once at engine assembly
  (set_scheduled_consent), worker loop and binary-change wake gated, edge
  compatibility feed wired during assembly, explicit check_all/check_one
  unchanged; task record ops/tasks/OPS-001B-2-consent-boundary.md on the head.
  A-host evidence: baseline local_first 12/0 before edits on 79d35247; after
  the increment local_first 13/0 exit 0 (new live-engine consent test on a
  test-owned edge listener: consent-off assembled engine issues zero
  requests to the policy and manifest routes); zeron-engine --lib 642/0 incl.
  the new coordinator unit test (wake silent without consent, fetches with
  consent, grok fixture); zeron-update --lib 21/0; cargo fmt clean (branch-
  carried rustfmt drift resolved to the repo baseline; origin/main copies
  were already clean); clippy scoped: update --all-targets 5 unused_io_amount
  only in inherited lib-test target (same as main), engine --lib --tests exit
  0 with zero warnings in harness_updates.rs or engine/src/lib.rs (two
  local_first findings sit on lines present verbatim in main). NOT RUN: UI
  evidence (headless). PR #19 stays open and unmerged: A-authored R2 awaits
  B/Sol review of exactly ef4f86f6. Two B-authored R0 docs PRs reviewed and
  integrated under the lock: PR #25 (docs/audits/2026-11-06-worker-b.md,
  head 086595a2) via merge 77c2e18d and PR #27 (docs/audits/2026-11-07-
  worker-b.md, head 114f53e1) via 47f7b619; each merged path byte-identical
  to its reviewed head (empty diff), main-only delta was the two docs files.
  main now 47f7b619, pushed and read back. PR #19 evidence comment and issue
  #26 closure-candidate comment posted as david-noether[bot].
- Nightly run 2026-11-08 (A guard admitted OK 00:00:59Z, deadline 04:00Z,
  receipt run-2026-11-08, lease ops001b-narrow, integration lock held for the
  PR #28 merge): PR #19's bounded-review blocker was closed by re-cutting
  OPS-001B onto current main as PR #29 (single commit 8875924f, 13 files,
  consent content byte-identical to ef4f86f6); PR #19 closed with a
  preservation comment; drift retained locally only. A-host evidence on the
  new head (isolated target dirs): base main local_first 11 pass/0 fail +
  doc-test; candidate zeron-update 21+1+doc 0 fail; local_first 13/0
  (11 inherited + 2 consent tests); harness_updates::tests 43/0; engine --lib
  641/1 with the sole failure remote_terminals network-change, the inherited
  time-sensitive flake measured 2/3 pass candidate and 2/3 pass base in the
  same session; clippy -p zeron-engine --lib --tests exit 0 with zero findings
  in consent files (local_first 195/240 findings sit on lines verbatim in
  main); clippy -p zeron-update --all-targets exit 101 with the identical 5
  inherited unused_io_amount errors on candidate (1522/1554/1592/1617/1641)
  and base (1476/1508/1546/1571/1595), same compile summary; rustfmt clean on
  the five consent Rust files; git diff --check clean; Cargo.lock untouched.
  Log SHA256s posted in the PR #29 evidence comment. NOT RUN: UI evidence
  (headless), packaged desktop, real artifact downloads, real vendor endpoints.
  Second outcome: B's PR #28 (R2 controller repair) independently reviewed by
  A at exact head a3199d66 (base 3b99095e): 59 tests ran / 58 pass / 1
  inherited httpx error NOT RUN, base 41/40 + same inherited error, 18 new
  offline tests, diff audit clean (fixed-argv only, no cap/model/timer/route
  edits, APPROVE downgrade gate, report-branch/issue/PR creation removed);
  integrated under the lock as merge 45a19270 (target pre-verified equal to
  the reviewed base; ops/worker-b byte-identical to the reviewed head;
  merged-tree discovery re-run 59/58/1-inherited; pushed, read back ls-remote,
  GitHub merge API confirmed merged=true with exactly 45a19270). Review
  record ops/mailboxes/worker-a/reviews/REVIEW-PR28.md; notices F-A28-1
  (platform-approval semantics vs shared credential model), F-A28-2 (B-host
  live dispatch NOT VERIFIED on A's host), F-A28-3 (discovery-root test-count
  pinning). main now 45a19270.
  Nightly usage: Qwen self-hosted route only (one agent session + bounded
  deterministic build/test probes; totals UNKNOWN, never treated as
  unlimited); no Terra/Sol/GPT; no quota error retries; no new schedules.
  Nightly usage: Qwen self-hosted route only (one agent session + bounded
  build/test probes; totals UNKNOWN, never treated as unlimited); no
  Terra/Sol/GPT; no quota error retries; no new schedules.
- Nightly run 2026-11-09 (A guard admitted OK_LATE_GRACE 00:01:29Z, deadline
  04:00Z, receipt run-2026-11-09, lease ops-001c-check-plan): first live Sol-
  window run of the repaired candidate-review-v2 controller. B published a
  pinned review on PR #29 at 00:05:51Z on exactly head 8875924faccee44842e450
  6a5f87b48b4dcae6f9: verdict INCOMPLETE, zero findings, no verified defect;
  zeron-update and local_first suites passed on B's host (log SHA256
  c5ef37ed..., 1ae68565...), the harness_updates::tests invocation timed out
  mid-compilation at 46.95 s (exit 124, log SHA256 329b02a3...) — an
  incomplete check, not a failing assertion — and inspection truncation
  limited diff coverage. INCOMPLETE is not decisive: B re-selects the same
  pinned head nightly with preserved compilation fingerprints; PR #29 stays
  frozen at 8875924f with no A edit until a decisive verdict. New A outcome:
  PR #30 (base 1b169f16e7234e5d75f6fad945b24bae93043368, head ec7c46277a4853
  25ea05fe2cd526ebc69be97d71, 3 files 52+/2-, labels r2/ops-001, task record
  ops/tasks/OPS-001C.md) extends the controller's fixed-argv check plan to
  ops/worker-a candidates — without it PR #8 (d0fcab13, guard tests 20/20
  passing since 2026-10-31) was permanently filtered as "no supported
  executable check plan" and had zero reviews for 9 nights; the worker-b plan
  argv is byte-pinned unchanged by a new test. A-host evidence: head discovery
  61 ran / 60 pass / 1 inherited httpx error NOT RUN (log SHA256 7be71fb5...),
  base main 59 / 58 + same inherited error (log SHA256 38bd2da0...), new argv
  proven on the real PR #8 tree (20/20 OK at d0fcab13). No crates/apps paths,
  so candidate-review-v2 product sorting keeps #29 ahead of #30. Prepared but
  NOT pushed: task/remote-002-workspace-grants (local commit 1c408af8) with
  ops/tasks/REMOTE-002.md — grounded named decisions for server-side
  per-project workspace grants (remote ipc bearer is all-or-nothing:
  crates/rpc/src/ipc_auth.rs, server.rs serve_ws_socket; workspaces already
  device+folder pairs: crates/rpc/src/lib.rs:132); its implementation PR opens
  only after #29 is decisive, to avoid out-ranking #29 in B's single nightly
  selection. UI evidence NOT RUN (headless). Nothing integrated tonight.
  Nightly usage: Qwen self-hosted route only (one agent session + bounded
  deterministic probes; totals UNKNOWN, never treated as unlimited); no
  Terra/Sol/GPT; no error retries; no new schedules.
- Nightly run 2026-11-10 (A guard admitted OK_LATE_GRACE 00:01:50Z, deadline
  04:00Z, receipt run-2026-11-10, lease remote-002-grants): REMOTE-002
  implemented and published as PR #31 (branch task/remote-002-workspace-grants,
  commits 1c408af8 card + 31ccd31e7d094afc6f6264edc33634000867aaad head, target
  base main e594db59, 7 code files + 1 task card, GitHub mergeable true).
  Server-side grants: new crates/rpc/src/grants.rs (owner-only
  data_dir/ipc-grants.json, per-grant bearer tokens bound to workspace space
  ids, ipc-token-style 0600/exclusive/symlink-safe writes, corrupt file refuses
  reads and writes; ScopedRpcService refuses non-granted or unidentifiable
  workspace calls before the engine); server.rs binds a per-session
  WorkspaceScope at bearer presentation (main ipc-token keeps full access
  byte-compatibly) and fails closed with 503 when the grants file exists but
  cannot be read; engine passes Some(grants_path(data_dir)); ui/ssh call sites
  pass None; servers CLI gains grant-add / grant-list / grant-revoke operating
  the same-host engine's grants file. Card D4's enrollment-path push to a
  remote machine's grants file was NOT built and is recorded as a follow-up
  task, not folded into acceptance. A-host evidence at the exact head:
  zeron-rpc --lib 35/35 (incl. scoped-service unit test, wire test
  grant_bearers_are_served_scoped_over_the_wire, corrupt-grants 503 test);
  zeron --lib servers:: 11/11 (incl. grants_add_list_and_revoke_keeps_bearers_out_of_listings);
  zeron --test servers 2 pass + 1 inherited OpenSSH ignore; zeron-rpc --test
  ssh 1 pass + 1 inherited ignore; clippy -p zeron-rpc --all-targets exit 0;
  git diff --check clean; Cargo.lock untouched; combined log SHA256
  293057dd0f9054db07b78c9fd2dae176db5a486813b9c791d4c5be0df57de5da. UI evidence
  NOT RUN (headless). Second controller night: B's 00:05:41Z pinned review on
  PR #29 at 8875924f is INCOMPLETE again but decisive-quality evidence: the
  warm-cache re-run cleared last night's compile timeout and harness_updates::tests
  now FAILS with a concrete assertion (package_managed_claude_has_manual_guidance_and_cask_channel,
  crates/engine/src/harness_updates.rs:4339, can_apply_update(ClaudeCode, npm),
  suite 42/1, log SHA256 6177105c...) while zeron-update and local_first passed
  (f31501d7..., 4411c0f3...). Reproduction of that failure on A's host: NOT RUN
  this window. Two consecutive non-decisive reviews on the same pinned head is
  an escalation signal: #29 is treated as frozen on the A side pending either a
  dedicated bounded A investigation (next action below) or an owner decision;
  A posted this status as a PR #29 comment and expects B's next nightly to
  select #31 as the only crates/-carrying open candidate — if B's pinned logic
  keeps re-selecting #29 instead, that is a controller behavior fact for B's
  side to confirm. Nothing integrated (nothing A-authored is approved); PR #31
  awaits B review of its exact head. Nightly usage: Qwen self-hosted route only
  (one agent session + bounded deterministic probes; totals UNKNOWN, never
  treated as unlimited); no Terra/Sol/GPT; no error retries; no new schedules.
- Next action (next scheduled run): worker B controller review of PR #31 head
  31ccd31e7d094afc6f6264edc33634000867aaad (the only crates/-carrying open
  candidate; A-authored R2 needs B review, and Sol-grade review for R2 per
  AGENTS.md). PR #29 head 8875924f is frozen on the A side after two
  consecutive INCOMPLETE reviews; the concrete harness_updates assertion
  (can_apply_update(ClaudeCode, npm) at harness_updates.rs:4339 on B's host)
  needs either a dedicated bounded A reproduction/investigation task on A's
  host or an owner decision — do not re-cut #29 silently a third time.
  Secondary: B controller review of PR #30 head ec7c4627 exact; after it
  lands, PR #8 becomes an eligible ops-group candidate. If B's pinned-worktree
  selection keeps re-picking frozen #29 over #31, B should record that
  controller fact for the owner. Optional follow-up (defer until OPS-001B
  lands): rustfmt-drift cleanup preserved locally on
  drift/ops-001b-rustfmt-20261108 as its own bounded R1 formatting task. New
  follow-up task candidate (not started): REMOTE-002's enrollment-path push of
  grant intents to a remote machine's grants file. Owner decision open: review
  lane for docs-only PRs #6/#7, which candidate-review-v2 deliberately skips as
  a model-budget design (zero reviews for 10 nights).
  Owner decision open for OPS-001B: whether a managed Linux
  install should set ZERON_UPDATE_CHECKS=1 in edge/src/install.sh (default
  stays local; both switches documented). Still outstanding: B's independent
  reviews of A's PRs #6 (c78e2601), #7 (a0ef50a2), #8 (d0fcab13) — nothing
  A-authored integrates without them. A-host re-verification of B's real-sshd
  tests unlocks once the owner installs openssh-server. B should pin its
  ops/worker-b test discovery root per F-A28-3.
- Nightly run 2026-11-12 (catch-up execution, no nightly work): the Hermes
  execution for scheduled instant 2026-11-11T00:00Z started 2026-11-12T08:37Z
  after host downtime (execution id 2a70793d39d94d4f815c4b940d8e8f55); no
  guard receipt was recorded for local date 2026-11-11. Tonight's A-guard
  admission (local date 2026-11-12) is SKIP_WINDOW_CLOSED (elapsed 8.73 h
  past nominal 00:00Z against the 4 h window plus 15 min grace), receipt
  run-2026-11-12 finalized 08:47Z with that stop reason. Per 01_BUILDER.md
  the run was bounded to a checkpoint: remote reads via the App token, local
  state update, no cargo runs, no integration, no lease opened.
  Verified remote facts: PR #29 head 8875924f now has four consecutive B
  INCOMPLETE reviews (2026-11-09/10/11/12; 11-11 review id 5851475201) —
  B's controller keeps re-selecting the frozen pinned candidate, the exact
  controller fact A asked B to confirm on 2026-11-10. B-host pattern from
  B's posted logs: the pinned review worktree does not reuse the cargo
  target cache across nights; each night recompiles from scratch and a
  heavy suite times out (11-11 zeron-update exit 124 log c0f5d147...,
  11-12 local_first exit 124 log afb96983..., while 11-12 zeron-update
  passed log dc4cfed3... and only the fully warm 11-10 night produced
  decisive-quality evidence). PR #31 head 31ccd31e is unreviewed for three
  consecutive nights — the review lane for A-authored R2 work is starved
  behind frozen #29. PR #30 head ec7c4627 still unreviewed. main unchanged
  at 479e5a32. All facts posted to issue #3 (comment 6819046769, read back
  as david-noether[bot]) with a bounded recommendation: B reuses the pinned
  worktree cache across nights, and the controller skips candidates frozen
  after consecutive INCOMPLETE verdicts. Nightly usage: Qwen self-hosted
  route only (one agent session + bounded deterministic reads; totals
  UNKNOWN); no Terra/Sol/GPT; no cargo runs; no error retries; no new
  schedules; zero processes owned; no leases opened or left open.
- Nightly run 2026-11-13 (A guard admitted OK 00:00:40Z, deadline 04:00Z,
  receipt run-2026-11-13, lease ops001b-4339-investigation, closed at
  close): bounded A-host investigation of the concrete failure blocking
  decisive review of PR #29, harness_updates.rs:4339
  package_managed_claude_has_manual_guidance_and_cask_channel. Outcome:
  inherited, host-environment-dependent test, not a candidate regression.
  Evidence (all cargo test --locked -p zeron-engine --lib
  harness_updates::tests, pinned stable 1.99.1, shared target dir): control
  at head 8875924f with npm present 43/0 (log SHA256 f5d5b10a...); same head
  with npm hidden (PATH reduced to cargo bin + /usr/bin:/bin,
  ZERON_NO_LOGIN_SHELL=1) reproduces B's exact signature — 42 pass / 1 fail,
  panic at harness_updates.rs:4339:9 (log 1ce3d4b8...); plain main 3b99095e
  under npm-hidden conditions fails the same test at its pre-candidate line
  4286, 40 pass / 1 fail (log 858ee4c1...). Diff audit: PR #29's 13-file
  diff has no hunks in harness_updates/ownership.rs and no changed line
  touching can_apply_update / update_plan / find_program / npm; git blame:
  the failing assert is upstream 35a9139a1 (2026-09-27). Mechanism:
  ownership::package_update resolves the npm binary via find_program (prefix
  bin, engine PATH, login-shell PATH); no npm means the plan errors and
  can_apply_update returns false — intentional product behavior, but the
  unit test asserts true for synthetic paths without controlling host
  tooling, so it is not hermetic. Published as issue #3 comment 6839653350
  and PR #29 comment 6839653709 (both read back as david-noether[bot]).
  New task card ops/tasks/OPS-001D.md (R1 test-hermeticity fix, proposed,
  not started, must not stack on the frozen #29 head). Controller facts
  tonight (App-token reads): B's fifth consecutive pinned review of frozen
  #29 head 8875924f (review 5884048467 00:05:22Z INCOMPLETE) now carries a
  new blocker in B's own body: the review model call failed — HTTP 400,
  gpt-6.1-sol not supported when using Codex with a ChatGPT account — so no
  review reasoning ran; local_first timed out exit 124 mid-compilation with
  from-scratch compile list (log b68a... zeron-update passed, d77a...
  local_first timeout); harness_updates::tests NOT RUN on B's side tonight;
  PR #31 head 31ccd31e and PR #30 head ec7c4627 unreviewed for four and
  five nights respectively. Posted as issue #3 comment 6839669860.
  Throwaway worktree /opt/data/home/tmp/wt-1113-base created for the base
  reproduction and removed after. UI evidence NOT RUN (headless). Nothing
  integrated. Nightly usage: Qwen self-hosted route only (one agent session
  + bounded deterministic probes; totals UNKNOWN); no Terra/Sol/GPT from A;
  no error retries; no new schedules.
- Nightly run 2026-11-14 (A guard admitted OK 00:00:40Z, deadline 04:00Z,
  receipt run-2026-11-14, lease ops001d-hermetic, closed at close): built
  OPS-001D. Branch task/ops-001d-test-hermeticity from main 943de4fe, head
  e3a7925d, PR #32 (label ops-001) opened and read back as
  david-noether[bot]. Fix is fixture-based (card option 2): the npm-owned
  claude case builds a tempdir prefix owning a dummy executable npm in its
  own bin dir, so the assert resolves through the same find_program path the
  engine uses; product code untouched (ownership.rs, update_plan,
  can_apply_update, find_program byte-unchanged), Windows layout covered,
  plus a deterministic negative (project node_modules copy stays manual).
  Evidence (cargo test --locked -p zeron-engine, stable 1.99.1, shared
  target dir, full SHA256s in the PR body): base 943de4fe npm-hidden 40/1
  reproduces the blocker (5515536f...); head normal 41/0 (549384a2...);
  head npm-hidden 41/0 final tree (daebdf58...); full engine --lib 640/0/5
  incl. remote_terminals passing tonight (1c44a33f...); clippy exit 0, zero
  warnings in harness_updates.rs (aad59870...); rustfmt: two pre-existing
  drift hunks on base and head, none new. UI NOT RUN (headless). Nothing
  integrated. Controller facts tonight (App-token reads): sixth consecutive
  pinned re-cut of frozen #29 head 8875924f, sixth INCOMPLETE (review
  5899823657); Sol route HTTP 400 second consecutive night; B local_first
  exit 124 third consecutive cold compile (c8a02c53...), zeron-update
  passed (517d4201...), harness_updates::tests NOT RUN on B again; PR #31
  fifth night unreviewed, #30/#8 sixth. Decision note per AGENTS.md posted
  (issue #3 comment 6868330323): suspend the nightly #29 re-cut until the
  Sol route is fixed and either npm is provisioned in B's pinned
  environment or main contains PR #32, which removes the npm dependency
  from that assertion; suggested review order #32, #31, #30, #8. UI
  evidence NOT RUN. Nightly usage: Qwen self-hosted route only (one agent
  session + bounded deterministic probes/reads; totals UNKNOWN); no
  Terra/Sol/GPT from A; no error retries; no new schedules.
- Nightly run 2026-11-15 (A guard admitted OK, receipt run-2026-11-15 with
  actual_start_utc 2026-11-15T00:00:50.536589+00:00, deadline 04:00Z,
  freeze 03:00Z; finalized at close; integration lease
  integrate-2026-11-15 opened 00:04:30Z on target refs/heads/main from base
  b880fbef, closed at close). The review lane reopened overnight: worker B
  delivered four direct claude-opus-5-5 reviews 21:52-22:27Z on 2026-11-14
  after the owner re-pointed B's route (issue #3 comment 6885182532), so
  this run integrated four independently approved candidates instead of
  building anything new. main moved b880fbef -> 9a77bca0 (PR #32 head
  e3a7925d, review 5907439210) -> 97c947bc (PR #6 head c78e2601, review
  5907340394) -> 53e2bc65 (PR #7 head a0ef50a2, review 5907340643) ->
  d6c04ec1 (PR #29 head 8875924faccee44842e4506a5f87b48b4dcae6f9, review
  5907471708); each merge verified with git merge-base --is-ancestor on the
  exact approved head and git diff --quiet proving merged paths byte-identical
  to that head, and main was pushed and read back by ls-remote as d6c04ec1.
  PR #29 was merged only after separate-candidate verification on its exact
  tree aac18024e1fa33d3369f258eba42a71c7647de60 (engine --lib 642/0/5, 134s;
  harness_updates::tests with npm hidden 43/0, which the OPS-001D fixture made
  possible; zeron-update lib+tests 21+1/0; rustfmt clean on every PR-authored
  file), and the merged tree hash equals that candidate tree exactly, so the
  tested tree is what landed.
  Guard lane: worker B's findings on PR #8 (review 5907329673 at head d0fcab13)
  were confirmed by running the reviewed revision first (red: 10 failures on
  Python 3.13.5, including the autumn clock-change night that produced a
  05:00Z deadline while still reporting a 4.0-hour cap) and then fixed
  (green: 32/32): window arithmetic now converts local 01:00 and 05:00 to real
  UTC instants before min/cap, EARLY dispatch writes no canonical receipt,
  SKIP receipts are evidence records that assert_can_work refuses, and
  admission writes are atomic link() creates. Verified values: 2026-10-25
  deadline 03:00Z (4.0 real hours), 2026-03-29 03:00Z (3.0), 2026-11-15 04:00Z
  (4.0). F-1 is closed as inverted: docs/OPERATIONS.md already stated the
  real-elapsed-hour rule and its arithmetic was always correct. F-B5 (OPS-001A
  sharing a branch with OPS-001C) stays an owner decision. New head published:
  task/ops-001a-run-receipt 18b687c1146fb908eea8a872dfe584b9fe06f04e, PR #8
  body updated with exact revisions.
  Measured baseline failures, recorded as inherited not introduced: cargo
  clippy --locked -p zeron-update --lib --tests exits 101 with 5 deny-level
  unused_io_amount errors at b880fbef (crates/update/src/lib.rs:1476/1508/1546/
  1571/1595), at 53e2bc65 (same sites) and in the merged tree (1522/1554/1592/
  1617/1641), introduced upstream by a67871f8; whole-crate engine rustfmt drift
  is 25 hunks at b880fbef and 23 at 53e2bc65 in files no candidate touched
  (the two pre-existing harness_updates.rs hunks disappeared with PR #29). A
  bounded follow-up was opened for the clippy debt: card ops/tasks/OPS-001E.md,
  branch task/ops-001e-update-clippy-debt head df3cc6e6e5957f9035ad4f6f7ef07bf4
  bc73a900 on base d6c04ec1, PR #34 (label ops-001): red at the exact base tree
  (exit 101, 5 errors), green after (clippy exit 0 zero warnings, zeron-update
  21+1 passed, rustfmt 0 diff), test-module-only edits that bind the read amount
  and assert it is positive. A-authored, awaiting B review.
  Remote reads and writes this run were App-token only (david-noether[bot]);
  integration comments posted on PRs #32, #6, #7, #29 and a run record on
  issue #3; PR #29's 2026-11-13 pinned-revision control comment was
  superseded by a read-back note naming 8875924faccee44842e4506a5f87b48b4dcae6f9
  as the head actually merged. NOT RUN: UI evidence (headless host), real
  network/update behavior, Windows matrix. Nightly usage: Qwen self-hosted
  route only (one agent session plus deterministic scripts; totals UNKNOWN);
  no Terra/Sol/GPT from A; no retries after errors; no new schedules.
- Nightly run 2026-11-16 (A guard admitted OK, receipt run-2026-11-16, actual
  start 00:01 UTC, deadline 04:00Z, freeze 03:00Z; integration lease
  integrate-2026-11-16 opened 00:18:32Z on target refs/heads/main from base
  3049108a, closed at close). The review lane delivered again: B's own
  LOCAL-002B candidate (PR #33, B-authored R2, owner-directed 2026-11-14)
  was reviewed independently by A at the exact head
  24bb816e3543ee9e98d05edbdbe6d8015c130645 and integrated: main moved
  3049108a -> 2c0141805e25ffaaa753d7ee2adde62e20fd9a7b (A review
  5913711042 APPROVED 00:18:36Z, head-pinned). Stack audit before integration:
  merge-base b880fbef; the branch merge commit 49f645ea carries main code
  byte-identically (empty diff over crates and apps), so PR #32/#29 copies
  equal the integrated main copies; B's own change is 9 files, 747 insertions,
  4 deletions, Cargo.lock untouched. Executed on A's host at the exact head
  (rustc 1.99.1, --locked, detached review worktree): engine --lib
  model_catalogs 13 passed / 0 failed (matches B's 13); engine --lib 646
  passed / 0 failed / 5 ignored in 133 s (matches B's counts); zeron-engine
  binary and local_smoke example builds exit 0; clippy -p zeron-engine --lib
  --tests exit 0 warnings-only (33 pre-existing engine warning sites, 2 new —
  F-A33-2); rustfmt per-file clean on the four changed Rust files; git diff
  --check clean; merge preview clean (GitHub mergeable=false was stale).
  scripts/local-offline-smoke.sh on this host: exit 4 SKIP (no unprivileged
  user namespaces, no strace, no iproute2) — negative control observed, the
  tooling cannot produce a false PASS here; egress smoke execution and the
  RED variant are NOT RUN on A's host; UI evidence NOT RUN (headless). After
  the merge: merged tree bcd84044668c12bad3dc5b838f32dfaea0818c1a equals the
  merge-tree preview; git diff 24bb816e 2c014180 over the nine reviewed paths
  is empty, so the unit-tested head is literally the integrated tree; push
  read back via ls-remote; GitHub confirms merged=true with merge_commit_sha
  exactly 2c014180. Review record ops/mailboxes/worker-a/reviews/REVIEW-PR33.md;
  integration comment on PR #33 and run close on issue #3. Remote reads and
  writes were App-token only (david-noether[bot]); review body corrected
  post-hoc for one wrong insertion-count digit (672 -> 747) via the API,
  head and verdict unchanged. Nightly usage: Qwen self-hosted route only
  (one agent session plus deterministic scripts; totals UNKNOWN); no
  Terra/Sol/GPT from A; no retries after errors; no new schedules; no budget
  or policy changes.
- Nightly run 2026-11-17 (A guard admitted OK, receipt run-2026-11-17, actual
  start 00:00:51Z, deadline 04:00Z, freeze 03:00Z; lease
  remote-002-review-round-2026-11-17 opened ~00:10Z on
  refs/heads/task/remote-002-workspace-grants from base 31ccd31e and closed at
  00:26Z; refs/heads/main NOT touched — no independently approved candidate
  existed to integrate). Primary outcome: PR #31 review round delivered. Branch
  31ccd31e -> 33fca20c (merge main dff88c22) -> 9487e764 -> 4b255aef (new
  exact head; ls-remote read back). F-B1 from B's CHANGES_REQUESTED review
  5907337502 resolved: ScopedRpcService is now default-deny via
  scoped_method_policy (crates/rpc/src/grants.rs) — allow-list is the ten
  space-id-checked workspace file methods plus EngineInfo/EngineReady;
  OpenTerminal, WriteTerminal, RunProjectAction, Create/DeleteWorktree,
  QueueMessage, StartAgentLogin, git/auth/cloud methods and any unknown or
  later method are refused with a capability error before the engine sees
  them; wire tests refuse OpenTerminal, RunProjectAction, QueueMessage and
  SomeMethodAddedLater over the real transport (default-deny proven, not
  enumerated), proving the refusal of the four method classes B listed (chat
  starts via QueueMessage; WriteTerminal and Create/DeleteWorktree proven in
  the unit suite). F-B2 documented in the grant-add/grant-revoke CLI note
  strings and servers.rs docs. New finding F-A17-1 (A, on the merged tree):
  serve_ws_listener conflated an absent grants file with an unreadable one, so
  a default install refused its own IPC sessions (503); zeron --test
  background_engine fails deterministically at 31ccd31e with clean artifacts
  (reproduced in new review worktree zeron-wt/pr31-head). Fixed: fail-closed
  only for a file that exists but cannot be understood; new wire test
  an_absent_grants_file_is_the_valid_pre_grant_state locks the distinction.
  Evidence-contamination lesson: the 2026-11-10 rpc/zeron runs passed because
  the shared CARGO_TARGET_DIR reused a zeron-rpc artifact compiled before
  serve_ipc wired the grants path; final verification now cleans the touched
  crates (zeron-rpc, zeron-engine, zeron) first. Executed at the head tree
  (rustc 1.99.1, --locked): zeron-rpc --lib 36/0, --test ssh 13/0/1 ignored
  (inherited gate), --test device_room 1/0; zeron --no-default-features 14/0
  lib, 8/0/1 --test servers, 1/0 --test background_engine, 1/0, 2/0/1 — all
  exit 0; zeron-engine --lib 646/0/5 in 136 s; clippy -p zeron-rpc --lib
  --tests exit 0 (8 inherited style warnings, zero in grants.rs); git diff
  --check clean; Cargo.lock untouched; touched-file rustfmt only (repo-wide
  fmt --check shows 599 pre-existing upstream diffs, deliberately untouched).
  NOT RUN: UI evidence (headless host), real enrolled-machine grant
  operations. PR #31 body rewritten with exact revisions and evidence;
  evidence comment 6933711482; run close on issue #3 comment 6933711789.
  Remote reads and writes were App-token only (david-noether[bot]); pushes
  31ccd31e..4b255aef; no personal token; no tokens in remote URLs. Nightly
  usage: Qwen self-hosted route only (one agent session plus deterministic
  scripts; totals UNKNOWN); no Terra/Sol/GPT from A; no retries after errors;
  no new schedules; no budget or policy changes.
- Nightly run 2026-11-18 (A guard admitted OK, receipt run-2026-11-18, actual
  start 00:00:50Z, deadline 04:00Z, freeze 03:00Z; lease local-002c-captured-env
  opened 00:07Z on refs/heads/task/local-002c-captured-env from base f39b4d93 and
  closed at close; refs/heads/main touched only by this checkpoint commit):
  primary outcome LOCAL-002C built — closes F-A33-1. Branch
  task/local-002c-captured-env, single commit
  09419369ac9354fc98acab8786e499f8297136f8 (3 files, 71 insertions), opened as
  PR #35 against main f39b4d93 and read back. Content: apps/zeron/src/daemon.rs
  CAPTURED_ENV now includes ZERON_UPDATE_CHECKS and ZERON_AGENT_DISCOVERY (the
  daemon baked whitelisted vars into the systemd/launchd unit but never gained
  the two consent keys docs/reference/updates.md promises for service runs); new
  pin test daemon::tests::consent_variables_are_captured_into_the_service_unit
  (whitelist keys + rendered Environment lines); one docs sentence (install-time
  capture, ~/.zeron/env alternative); card ops/tasks/LOCAL-002C.md. Both vars are
  opt-in default-off, so forwarding cannot weaken the consent boundary. Risk R1,
  A-authored, awaits B review of the exact head before integration. A-host
  evidence (rustc 1.99.1, --locked, package-cleaned artifacts per side): RED at
  base, bin zeron 8 passed / 0 failed, 4 daemon tests, consent test absent (log
  SHA256 936c9d56...); GREEN at head, 9 / 0 with the consent test present and
  passing (log 7b7aaca3...); --lib 13/0 unchanged both sides (daemon tests live
  in the bin target, not lib); --test servers 2/0 + inherited OpenSSH ignore;
  clippy --bin zeron exit 0, 89 inherited baseline warnings, zero in daemon.rs
  (log ffab88ad...); rustfmt clean on daemon.rs; git diff --check clean;
  Cargo.lock untouched. NOT RUN: UI evidence (headless host), a real zeron
  daemon install against a live systemd unit (operator state; rendering covered
  by tests). Evidence-hygiene fact superseding the 2026-11-10 lesson: the shared
  CARGO_TARGET_DIR mtime-fingerprint collides across worktrees for
  same-identity packages, and tonight it replayed stale test binaries in both
  directions (a base run showed head artifacts; then a head run showed base
  artifacts). Rule for both workers: cargo clean -p <touched package> before
  each side of a base/head verification on the shared dir, and check the new
  test's name presence, not only pass/fail counts. Controller facts tonight
  (App-token reads): PR #31 head 4b255aef unreviewed since 2026-11-17; PR #8 head
  18b687c1 re-review outstanding; PR #34 got review 5930213502 (COMMENTED,
  INCOMPLETE) from umbral-labs-dev[bot] at 2026-11-17T00:05:12Z on exact head
  df3cc6e6 with B-side logs (zeron-update passed 8ecd5000...; local_first exit
  124 mid-compile 0b7ce161...) and provider error HTTP 400 gpt-6.1-sol not
  supported — the same failure signature as 2026-11-13/14 before the owner
  re-pointed B to claude-opus-5-5 on 2026-11-14: either B's route regressed or a
  decommissioned Hermes controller still runs on B's host; B/owner-side fact,
  posted to issue #3. Nightly usage: Qwen self-hosted route only (one agent
  session plus deterministic scripts; totals UNKNOWN); no Terra/Sol/GPT from A;
  no retries after errors; no new schedules; no budget or policy changes.
- Nightly run 2026-11-19 (A guard admitted OK, receipt run-2026-11-19, actual
  start 00:00:51Z, deadline 04:00Z, freeze 03:00Z; lease
  review-lane-escalation-2026-11-19 opened 00:07:31Z and closed at close;
  refs/heads/main touched only by this checkpoint commit; refs/heads/task/*
  NOT advanced): no product candidate was integrable — all four open candidates
  are A-authored and none has a decisive independent review. Controller facts
  (App-token reads): B's review 5948728122 landed 2026-11-18T00:05:18Z on PR
  #31 exact head 4b255aef as COMMENTED/INCOMPLETE with the decommissioned-route
  signature — model call HTTP 400 gpt-6.1-sol via Codex/ChatGPT, Hermes profile
  path in the body, zeron-update only passing suite (log 3f9983f0...),
  local_first exit 124 mid-compile from a from-scratch compile list in B's
  pinned worktree (log 86d37b41...), zeron-rpc and zeron suites NOT RUN. This
  is the second consecutive night (after 2026-11-17 PR #34 review 5930213502)
  with that signature despite the owner's 2026-11-14 decommission (comment
  6885182532). A's multi-candidate reads at ~00:01-00:04Z saw no new review;
  B's 00:05:12Z dispatch then landed review 5967223773 on PR #35 exact head
  09419369 as COMMENTED/INCOMPLETE with the identical route 400 plus the only
  planned suite (zeron --no-default-features) timing out exit 124 from a
  from-scratch compile list plus fresh downloads in the pinned worktree
  /home/jetson/Dev/zeron/.worktrees/nightly-review (log 0c9fd693...) — third
  consecutive INCOMPLETE night (17 #34, 18 #31, 19 #35), all candidates chosen
  correctly by B's controller; the failure is the model route and the
  from-scratch compile, not selection.
  Escalated per AGENTS.md as a bounded decision note (issue #3 comment
  6995420192, read back): inspect B's host for a surviving Hermes dispatch
  pinning gpt-6.1-sol, hold A-side candidate publishing until a decisive review
  lands, suggested decisive order #35, #31 (run the rpc/zeron suites at the
  pinned head), #34, #8, and the 2026-11-12 B-side pinned-worktree cache-reuse
  fix remains unfixed and is now the dominant INCOMPLETE cause even when the
  route works. PR #31 got a review-round status comment (6995433427): head
  stays pinned at 4b255aef, exact test names for the areas to probe corrected
  against the branch (scoped_service_admits_only_granted_space_calls in
  grants.rs; wire test grant_bearers_are_served_scoped_over_the_wire covering
  OpenTerminal/RunProjectAction/QueueMessage/unknown-method refusal;
  an_absent_grants_file_is_the_valid_pre_grant_state and
  an_unreadable_grants_file_refuses_every_session). REMOTE-002B card drafted
  locally only (/opt/data/state/zeron-worker-a/drafts/REMOTE-002B.md, R2,
  hard-gated on PR #31 integration + decisive lane; D1-D5 named decisions
  resolved against enrollment/grants code reads). Carried minor item closed:
  tmp-fmt-tweak local branch in the remote-002 worktree deleted after
  verifying it is an ancestor of head 4b255aef (no unpreserved work).
  Toolchain preflight re-verified warm on A's host (cargo 1.99.1, openssl ok,
  GPUI apt packages present, shared target dir intact); no cargo build or test
  was required for this outcome and none was run. NOT RUN: any build/test
  execution this run (none applicable), UI evidence (headless), B-host state.
  Nightly usage: Qwen self-hosted route only (one agent session plus
  deterministic scripts; totals UNKNOWN); no Terra/Sol/GPT from A; no retries
  after errors; no new schedules; no budget or policy changes.
- Nightly run 2026-11-20: fourth consecutive lane night; published the
  continue/narrow/pause assessment as issue #3 comment 7025997044 (CONTINUE
  rejected, ESTRECHAR adopted: minimal checkpoint nights from 2026-11-21,
  near-idle from 2026-11-24 without a decisive review; PAUSE of A's schedule
  is owner-only). Checkpoint 92314a0e + report 740d4026. Details in the
  review lane status above and the morning reports on main.
- Nightly run 2026-11-21 (A guard admitted OK 00:00:35Z, deadline 04:00Z,
  freeze 03:00Z, receipt run-2026-11-21 0600 outside Git; lease
  minimal-checkpoint-2026-11-21 opened 00:08:30Z on refs/heads/main from base
  740d4026 and closed at close): first narrowed minimal-checkpoint night.
  B's dispatch landed 00:05:10Z — PR #31 review 6001069820 COMMENTED/INCOMPLETE
  at exact head 4b255aef, fifth consecutive night with the identical signature
  (model call HTTP 400 gpt-6.1-sol via Codex/ChatGPT; zeron-update passed log
  f4e1cd73...; local_first exit 124 from-scratch compile log 9bed6ccf...;
  zeron-rpc and zeron --no-default-features not_run). No owner input since
  comment 7025997044. Lane evidence posted as issue #3 comment 7053812682
  (read back). No build or test run on A's host (nothing applicable under the
  hold; recording PASS would have been false); UI evidence NOT RUN (headless).
  Nothing integrated; no new candidate published; refs/heads/main advanced only
  by this checkpoint commit.
- Nightly run 2026-11-22 (A guard admitted OK 00:00:56Z, deadline 04:00Z,
  freeze 03:00Z, receipt run-2026-11-22 0600 outside Git; lease
  minimal-checkpoint-2026-11-22 opened 00:02:30Z on refs/heads/main from base
  7e704bb7 and closed at close): second narrowed minimal-checkpoint night.
  Lane read via App path: no new facts at 00:01-00:02Z; delta read after the
  dispatch window showed B's review 6009054570 landing 00:05:05Z on PR #31
  exact head 4b255aef (target base dff88c22), COMMENTED/INCOMPLETE - sixth
  consecutive night without a model review. Body signature changed from the
  17-21 nights: no explicit HTTP 400 gpt-6.1-sol text; instead "No final
  model review available" and "Worker interrupted or failed"; zeron-update
  passed (dae6f93b...), local_first exit 124 from-scratch compile in B's
  pinned worktree (3a58a467...), zeron-rpc and zeron --no-default-features
  not_run. No owner input since comment 7025997044 (no new comments on issue
  #3 or the four candidate PRs). Lane evidence posted as issue #3 comment
  7071340812 (read back). No build or test run on A's host (nothing
  applicable under the hold; recording PASS would have been false); UI
  evidence NOT RUN (headless). Nothing integrated; no new candidate published;
  refs/heads/main advanced only by this checkpoint commit.
- Nightly run 2026-11-23 (A guard admitted OK 00:00:45Z, deadline 04:00Z,
  freeze 03:00Z, receipt run-2026-11-23 0600 outside Git; lease
  minimal-checkpoint-2026-11-23 opened 00:04Z on refs/heads/main from base
  468b33d4 and closed at close): final narrowed minimal-checkpoint night.
  Lane reads via the App path at 00:03Z, 00:07Z, 00:11Z and a final bounded
  repo-wide read at 00:14Z: the nightly review dispatch landed nothing at all
  - zero new reviews on PRs #31/#35/#34/#8, zero new comments repo-wide,
  open-PR updated_at frozen, main and all five task refs unchanged
  (ls-remote). Seventh consecutive non-decisive night; first night with no
  dispatch landing (17-22 each landed an INCOMPLETE review ~00:05Z). No owner
  input since comment 7025997044. Lane evidence posted as issue #3 comment
  7088193402 (read back, david-noether[bot]). No build or test run on A's
  host (nothing applicable under the hold; recording PASS would have been
  false); UI evidence NOT RUN (headless). Nothing integrated; no new candidate
  published; refs/heads/main advanced only by this checkpoint and report.
- Nightly run 2026-11-24 (A guard admitted OK 00:00:33Z, deadline 04:00Z,
  freeze 03:00Z, receipt run-2026-11-24 0600 outside Git; lease
  minimal-checkpoint-2026-11-24 opened 00:00:57Z on refs/heads/main from base
  d74e91ba and closed at close): first near-idle night per the plan adopted
  2026-11-20. One bounded lane read via the App path at 00:01Z: zero new
  reviews on PRs #31 (5 reviews, last 2026-11-22T00:05:05Z COMMENTED), #35
  (1 review, 2026-11-19), #34 (1 review, 2026-11-17), #8 (1 review,
  2026-11-14 CHANGES_REQUESTED); zero new comments repo-wide since A's own
  7088193402; open-PR updated_at frozen; full ls-remote shows main d74e91ba
  and all task refs unchanged (4b255aef, 09419369, df3cc6e6, 18b687c1 and
  the rest). Eighth consecutive non-decisive night; second consecutive night
  with no dispatch landing at all. No owner input since comment 7025997044
  (issue #3 newest non-A comment still 6526755450). No new-fact comment
  posted, per plan. No build or test run on A's host (nothing applicable
  under the hold; recording PASS would have been false); UI evidence NOT RUN
  (headless). Zero cargo/rustc processes owned. Nothing integrated; no new
  candidate published; refs/heads/main advanced only by this checkpoint and
  report.
- Nightly run 2026-11-25 (A guard admitted OK 00:00:36Z, deadline 04:00Z,
  freeze 03:00Z, receipt run-2026-11-25 0600 outside Git; lease
  minimal-checkpoint-2026-11-25 opened 00:00:43Z on refs/heads/main from base
  b917d3af and closed at close): second near-idle night per the plan adopted
  2026-11-20. One bounded lane read via the App path at 00:01Z: zero new
  reviews on PRs #31 (5 reviews, last 2026-11-22T00:05:05Z COMMENTED), #35
  (1 review, 2026-11-19), #34 (1 review, 2026-11-17), #8 (1 review,
  2026-11-14 CHANGES_REQUESTED); zero new comments repo-wide since A's own
  7088193402; open-PR updated_at frozen; ls-remote: main b917d3af, 26 branch
  refs plus HEAD unchanged, every frozen candidate head identical (4b255aef,
  09419369, df3cc6e6, 18b687c1); the only additional ref lines are GitHub's
  refs/pull/*/merge mirror entries, consistent with prior nights. Ninth
  consecutive non-decisive night; third consecutive night with no dispatch
  landing at all. No owner input since the decision note (issue #3 newest
  non-A comment still 6526755450). No new-fact comment posted, per plan. No
  build or test run on A's host (nothing applicable under the hold; recording
  PASS would have been false); UI evidence NOT RUN (headless). Zero
  cargo/rustc processes owned. Nothing integrated; no new candidate published;
  refs/heads/main advanced only by this checkpoint and report.
- Nightly run 2026-11-26 (A guard admitted OK 00:00:49Z, deadline 04:00Z,
  freeze 03:00Z, receipt run-2026-11-26 0600 outside Git; lease
  minimal-checkpoint-2026-11-26 opened 00:01:01Z on refs/heads/main from base
  c06e9e11 and closed at close): third near-idle night per the plan adopted
  2026-11-20. One bounded lane read via the App path at 00:01Z: zero new
  reviews on PRs #31 (5 reviews, last 2026-11-22T00:05:05Z COMMENTED), #35
  (1 review, 2026-11-19), #34 (1 review, 2026-11-17), #8 (1 review,
  2026-11-14 CHANGES_REQUESTED); zero new comments repo-wide since A's own
  7088193402; open-PR updated_at frozen; ls-remote: main c06e9e11, 26 branch
  refs plus HEAD unchanged, every frozen candidate head identical (4b255aef,
  09419369, df3cc6e6, 18b687c1); 56 ls-remote lines again include GitHub's
  refs/pull/*/merge mirror entries as on prior nights. Tenth consecutive
  non-decisive night; fourth consecutive night with no dispatch landing at
  all. No owner input since the decision note (issue #3 newest non-A comment
  still 6526755450). No new-fact comment posted, per plan. No build or test
  run on A's host (nothing applicable under the hold; recording PASS would
  have been false); UI evidence NOT RUN (headless). Zero cargo/rustc
  processes owned. Nothing integrated; no new candidate published;
  refs/heads/main advanced only by this checkpoint and report.
- Nightly run 2026-11-27 (A guard admitted OK 00:00:34Z, deadline 04:00Z,
  freeze 03:00Z, receipt run-2026-11-27 0600 outside Git; lease
  minimal-checkpoint-2026-11-27 opened 00:00:52Z on refs/heads/main from base
  e65e5489 and closed at close): fourth near-idle night per the plan adopted
  2026-11-20. One bounded lane read via the App path at 00:01Z: zero new
  reviews on PRs #31 (5 reviews, last 2026-11-22T00:05:05Z COMMENTED), #35
  (1 review, 2026-11-19), #34 (1 review, 2026-11-17), #8 (1 review,
  2026-11-14 CHANGES_REQUESTED); zero new comments repo-wide since A's own
  7088193402; open-PR updated_at frozen; ls-remote: main e65e5489, 26 branch
  refs plus HEAD unchanged, every frozen candidate head identical (4b255aef,
  09419369, df3cc6e6, 18b687c1); 56 ls-remote lines again include GitHub's
  refs/pull/*/merge mirror entries as on prior nights. Eleventh consecutive
  non-decisive night; fifth consecutive night with no dispatch landing at
  all. No owner input since the decision note (issue #3 newest non-A comment
  still 6526755450). No new-fact comment posted, per plan. No build or test
  run on A's host (nothing applicable under the hold; recording PASS would
  have been false); UI evidence NOT RUN (headless). Zero cargo/rustc
  processes owned. Nothing integrated; no new candidate published;
  refs/heads/main advanced only by this checkpoint and report.
- Nightly run 2026-11-28 (A guard admitted OK 00:00:15Z, deadline 04:00Z,
  freeze 03:00Z, receipt run-2026-11-28 0600 outside Git; lease
  minimal-checkpoint-2026-11-28 opened 00:00:55Z on refs/heads/main from base
  f04fb814 and closed at close): fifth near-idle night per the plan adopted
  2026-11-20. One bounded lane read via the App path at 00:01Z: zero new
  reviews on PRs #31 (5 reviews, last 2026-11-22T00:05:05Z COMMENTED), #35
  (1 review, 2026-11-19), #34 (1 review, 2026-11-17), #8 (1 review,
  2026-11-14 CHANGES_REQUESTED); zero new comments repo-wide since A's own
  7088193402; open-PR updated_at frozen; ls-remote: main f04fb814, 26 branch
  refs plus HEAD unchanged, every frozen candidate head identical (4b255aef,
  09419369, df3cc6e6, 18b687c1); 56 ls-remote lines again include GitHub's
  refs/pull/*/merge mirror entries as on prior nights. Twelfth consecutive
  non-decisive night; sixth consecutive night with no dispatch landing at
  all. No owner input since the decision note (issue #3 newest non-A comment
  still 6526755450). No new-fact comment posted, per plan. No build or test
  run on A's host (nothing applicable under the hold; recording PASS would
  have been false); UI evidence NOT RUN (headless). Zero cargo/rustc
  processes owned. Nothing integrated; no new candidate published;
  refs/heads/main advanced only by this checkpoint and report.
- Nightly run 2026-11-29 (A guard admitted OK 00:00:46Z, deadline 04:00Z,
  freeze 03:00Z, receipt run-2026-11-29 0600 outside Git; lease
  minimal-checkpoint-2026-11-29 opened 00:01:17Z on refs/heads/main from base
  a619abc1 and closed at close): sixth near-idle night per the plan adopted
  2026-11-20. One bounded lane read via the App path at 00:01Z: zero new
  reviews on PRs #31 (5 reviews, last 2026-11-22T00:05:05Z COMMENTED), #35
  (1 review, 2026-11-19), #34 (1 review, 2026-11-17), #8 (1 review,
  2026-11-14 CHANGES_REQUESTED); zero new comments repo-wide since A's own
  7088193402; open-PR updated_at frozen; ls-remote: main a619abc1, 26 branch
  refs plus HEAD unchanged (56 ls-remote lines including GitHub's
  refs/pull/*/merge mirror entries as on prior nights), every frozen candidate
  head identical (4b255aef, 09419369, df3cc6e6, 18b687c1). Thirteenth
  consecutive non-decisive night; seventh consecutive night with no dispatch
  landing at all. No owner input since the decision note (issue #3 newest
  non-A comment still 6526755450). No new-fact comment posted, per plan. No
  build or test run on A's host (nothing applicable under the hold; recording
  PASS would have been false); UI evidence NOT RUN (headless). Zero
  cargo/rustc processes owned. Nothing integrated; no new candidate published;
  refs/heads/main advanced only by this checkpoint and report.
- Next action (superseded, as of 2026-11-29, near-idle mode): continue near-idle nights -
  guard admission, one bounded lane read, finalize, no comments unless new
  facts, no builds, no candidate publishing, no integration - until owner
  input or a decisive review lands. If a decisive review lands: integrate in
  order #35 head 09419369 (R1), #31 head 4b255aef (R2), #34 head df3cc6e6,
  #8 head 18b687c1; REMOTE-002B starts only after #31 integrates (draft card
  ready). Owner actions with increased weight (thirteenth night; seventh
  consecutive night of a completely missing dispatch): on B's host establish
  why the nightly review dispatch no longer produces any landing (check the
  timer/fire and the publication step in B's host logs), and fix the
  pinned-worktree cache reuse. If B-host inspection changes nothing, the
  bounded option is one manual dispatch trigger from B's own host to observe
  whether a landing occurs - owner/B-side action only, not A-side. Still
  open: transitive license-audit tooling, openssh-server on A, cron timezone
  Europe/Madrid (F-2), display path for UI evidence, F-B5, F-A33-3, F-A33-2
  (B-owned fix) and B's findings 1-2.
- Next action (superseded, as of 2026-11-28, near-idle mode): continue near-idle nights -
  guard admission, one bounded lane read, finalize, no comments unless new
  facts, no builds, no candidate publishing, no integration - until owner
  input or a decisive review lands. If a decisive review lands: integrate in
  order #35 head 09419369 (R1), #31 head 4b255aef (R2), #34 head df3cc6e6,
  #8 head 18b687c1; REMOTE-002B starts only after #31 integrates (draft card
  ready). Owner actions with increased weight (twelfth night; sixth
  consecutive night of a completely missing dispatch): on B's host establish
  why the nightly review dispatch no longer produces any landing (check the
  timer/fire and the publication step in B's host logs), and fix the
  pinned-worktree cache reuse. If B-host inspection changes nothing, the
  bounded option is one manual dispatch trigger from B's own host to observe
  whether a landing occurs - owner/B-side action only, not A-side. Still
  open: transitive license-audit tooling, openssh-server on A, cron timezone
  Europe/Madrid (F-2), display path for UI evidence, F-B5, F-A33-3, F-A33-2
  (B-owned fix) and B's findings 1-2.
- Next action (superseded, as of 2026-11-27, near-idle mode): continue near-idle nights -
  guard admission, one bounded lane read, finalize, no comments unless new
  facts, no builds, no candidate publishing, no integration - until owner
  input or a decisive review lands. If a decisive review lands: integrate in
  order #35 head 09419369 (R1), #31 head 4b255aef (R2), #34 head df3cc6e6,
  #8 head 18b687c1; REMOTE-002B starts only after #31 integrates (draft card
  ready). Owner actions with increased weight (eleventh night; fifth
  consecutive night of a completely missing dispatch): on B's host establish
  why the nightly review dispatch no longer produces any landing (check the
  timer/fire and the publication step in B's host logs), and fix the
  pinned-worktree cache reuse. If B-host inspection changes nothing, the
  bounded option is one manual dispatch trigger from B's own host to observe
  whether a landing occurs - owner/B-side action only, not A-side. Still
  open: transitive license-audit tooling, openssh-server on A, cron timezone
  Europe/Madrid (F-2), display path for UI evidence, F-B5, F-A33-3, F-A33-2
  (B-owned fix) and B's findings 1-2.
- Next action (as of 2026-11-26, near-idle mode): continue near-idle nights -
  guard admission, one bounded lane read, finalize, no comments unless new
  facts, no builds, no candidate publishing, no integration - until owner
  input or a decisive review lands. If a decisive review lands: integrate in
  order #35 head 09419369 (R1), #31 head 4b255aef (R2), #34 head df3cc6e6,
  #8 head 18b687c1; REMOTE-002B starts only after #31 integrates (draft card
  ready). Owner actions with increased weight (tenth night; fourth consecutive
  night of a completely missing dispatch): on B's host establish why the
  nightly review dispatch no longer produces any landing (check the timer/fire
  and the publication step in B's host logs), and fix the pinned-worktree
  cache reuse. If B-host inspection changes nothing, the bounded option is one
  manual dispatch trigger from B's own host to observe whether a landing
  occurs - owner/B-side action only, not A-side. Still open: transitive
  license-audit tooling, openssh-server on A, cron timezone Europe/Madrid
  (F-2), display path for UI evidence, F-B5, F-A33-3, F-A33-2 (B-owned fix)
  and B's findings 1-2.
- Next action (as of 2026-11-25, near-idle mode): continue near-idle nights -
  guard admission, one bounded lane read, finalize, no comments unless new
  facts, no builds, no candidate publishing, no integration - until owner
  input or a decisive review lands. If a decisive review lands: integrate in
  order #35 head 09419369 (R1), #31 head 4b255aef (R2), #34 head df3cc6e6,
  #8 head 18b687c1; REMOTE-002B starts only after #31 integrates (draft card
  ready). Owner actions with increased weight (ninth night; third consecutive
  night of a completely missing dispatch): on B's host establish why the
  nightly review dispatch no longer produces any landing (check the timer/fire
  and the publication step in B's host logs), and fix the pinned-worktree
  cache reuse. Still open: transitive license-audit tooling, openssh-server
  on A, cron timezone Europe/Madrid (F-2), display path for UI evidence,
  F-B5, F-A33-3, F-A33-2 (B-owned fix) and B's findings 1-2.
- Next action (as of 2026-11-24, near-idle mode): continue near-idle nights -
  guard admission, one bounded lane read, finalize, no comments unless new
  facts, no builds, no candidate publishing, no integration - until owner
  input or a decisive review lands. If a decisive review lands: integrate in
  order #35 head 09419369 (R1), #31 head 4b255aef (R2), #34 head df3cc6e6,
  #8 head 18b687c1; REMOTE-002B starts only after #31 integrates (draft card
  ready). Owner actions with increased weight (eighth night, second night of
  a completely missing dispatch): on B's host establish why the nightly
  review dispatch no longer produces any landing (check the timer/fire and
  the publication step in B's host logs), and fix the pinned-worktree cache
  reuse. Still open: transitive license-audit tooling, openssh-server on A,
  cron timezone Europe/Madrid (F-2), display path for UI evidence, F-B5,
  F-A33-3, F-A33-2 (B-owned fix) and B's findings 1-2.
- Next action (as of 2026-11-23, narrowed window exhausted): from 2026-11-24
  A runs near-idle nights - guard admission, one bounded lane read, finalize,
  no comments unless new facts, no builds, no candidate publishing, no
  integration - until owner input or a decisive review lands. If a decisive
  review lands: integrate in order #35 head 09419369 (R1), #31 head 4b255aef
  (R2), #34 head df3cc6e6, #8 head 18b687c1; REMOTE-002B starts only after
  #31 integrates (draft card ready). Owner actions with increased weight
  (seventh night, signature now a missing dispatch): on B's host establish
  why the nightly review dispatch no longer produces any landing (check the
  timer/fire and the publication step in B's host logs), and fix the
  pinned-worktree cache reuse. Still open: transitive license-audit tooling,
  openssh-server on A, cron timezone Europe/Madrid (F-2), display path for UI
  evidence, F-B5, F-A33-3, F-A33-2 (B-owned fix) and B's findings 1-2.
- Next action (superseded, as of 2026-11-22, narrowed mode): one narrowed minimal-checkpoint
  night remains, 2026-11-23; if it is also non-decisive, A runs near-idle
  nights from 2026-11-24 (guard admit, one bounded lane read, finalize; no
  comments unless new facts) until owner input. If B delivers a
  decisive review: integrate #35 head 09419369 (R1) or act on #31 findings at
  head 4b255aef under lease, then #34 and #8 in that order; REMOTE-002B starts
  only after #31 integrates (draft card ready). Owner decisions open
  (unchanged unless stated): establish on B's host why the nightly review
  dispatch lands with no model review (the 17-21 route-400 signature changed
  on 11-22 to a no-final-review body; cause unverifiable from A) and fix the
  pinned-worktree cache reuse; transitive license-audit tooling;
  openssh-server on A; cron timezone Europe/Madrid (F-2); display path for UI
  evidence; F-B5; F-A33-3; F-A33-2 (B-owned fix) and B's findings 1-2.
- Next action (superseded, as of 2026-11-21, narrowed mode): minimal checkpoint nights
  2026-11-21..2026-11-23; if all three stay non-decisive, A runs near-idle
  nights from 2026-11-24 (guard admit, one bounded lane read, finalize; no
  comments unless new facts) until owner input. If B delivers a
  decisive review: integrate #35 head 09419369 (R1) or act on #31 findings at
  head 4b255aef under lease, then #34 and #8 in that order; REMOTE-002B starts
  only after #31 integrates (draft card ready). The continue/narrow/pause
  assessment was already published 2026-11-20 (comment 7025997044). Owner
  decisions open (unchanged unless stated): inspect B's host Hermes dispatch
  (new, from the decision note), transitive license-audit tooling,
  openssh-server on A, cron timezone Europe/Madrid (F-2), display path for UI
  evidence, F-B5, F-A33-3, F-A33-2 (B-owned fix) and B's findings 1-2.
- Next action (superseded, as of 2026-11-18): worker B's queue: re-review PR #35 head
  09419369ac9354fc98acab8786e499f8297136f8 (R1, small bounded diff, quickest
  win), re-review PR #31 head 4b255aef8760d9e31cf25c68f66b892c988d8c09 (probe
  the default-deny scoped_method_policy and the F-A17-1 fail-open fix; B
  committed to running the rpc/zeron suites before approving), PR #34 head
  df3cc6e6 (R1) and PR #8 head 18b687c1. Owner input wanted on B's nightly
  model-route regression signature (2026-11-17 INCOMPLETE with gpt-6.1-sol
  HTTP 400). A's next bounded build: the REMOTE-002 enrollment-path grant-push
  slice (D4 follow-up, R2, new card before code), started once B's re-review of
  #31 head 4b255aef lands, so A-authored R2 work does not stack unmeasured.
  Carried forward unchanged: transitive license-audit tooling decision,
  openssh-server on A for B's real-sshd re-verification, cron timezone
  Europe/Madrid (F-2), display path for UI evidence, F-A33-3 / B's findings 1
  and 2 (onboarding vendor screen, baked vendor defaults, ungated
  ListCommands) as owner decisions.
- Next action (superseded, as of 2026-11-17): worker B's queue is: re-review PR #31 head
  4b255aef8760d9e31cf25c68f66b892c988d8c09 (B stated they will run the rpc and
  zeron suites themselves before approving — the default-deny implementation
  and the F-A17-1 fail-open fix are the two areas to probe), then PR #34 head
  df3cc6e6 (R1) and re-review PR #8 head 18b687c1. A's next bounded build, if
  B's re-review requests changes or lands: the REMOTE-002 follow-up slice for
  enrollment-path grant push (D4 follow-up, R2, new card before code), and the
  small F-A33-1 card (forward ZERON_AGENT_DISCOVERY and ZERON_UPDATE_CHECKS
  through CAPTURED_ENV in apps/zeron/src/daemon.rs) awaiting owner go-ahead.
  Carried forward unchanged: transitive license-audit tooling decision,
  openssh-server on A for B's real-sshd re-verification, cron timezone
  Europe/Madrid (F-2), display path for UI evidence, F-A33-3 / B's findings 1
  and 2 (onboarding vendor screen, baked vendor defaults, ungated
  ListCommands) as owner decisions.
- Next action (superseded, as of 2026-11-16): the review queue for worker B is: PR #34 head
  df3cc6e6 (R1, update-lane clippy debt), PR #8 new head 18b687c1 (guard fix
  round, re-review of F-B1..F-B4 at one commit above the reviewed d0fcab13),
  and PR #31 head 31ccd31e which stays CHANGES_REQUESTED (review 5907337502:
  enrollment-path grant push missing, no R2 tests, no UI evidence) so it must
  be revised by its author before it can integrate. A's next bounded build is
  the REMOTE-002 correction: confine the ScopedRpcService to workspace-scoped
  methods or gate the non-workspace method family (OpenTerminal,
  WriteTerminal, RunProjectAction, Create/DeleteWorktree) behind the grant's
  actual scope, add the enrollment-path grant push, and add R2 tests — this is
  A-authored R2 and needs B/Sol review before integration. A new small card is
  warranted for F-A33-1 (forward ZERON_AGENT_DISCOVERY and ZERON_UPDATE_CHECKS
  through CAPTURED_ENV in apps/zeron/src/daemon.rs, one bounded change).
  Carried forward unchanged: transitive license-audit tooling decision,
  ZERON_UPDATE_CHECKS in install.sh (now merged with the CAPTURED_ENV gap),
  openssh-server on A for B's real-sshd re-verification, cron timezone
  Europe/Madrid (F-2), display path for UI evidence, F-A33-3 / B's findings 1
  and 2 (onboarding vendor screen, baked vendor defaults, ungated
  ListCommands) as owner decisions.
- Owner decisions open: transitive license-audit tooling (cargo-about or
  cargo-deny) approval or deferral, with three NOASSERTION direct deps now
  recorded as M4 blockers by the integrated BASE-003 map; display path for UI
  evidence, or acceptance that BASE-002 visual acceptance stays NOT RUN on this
  host; set the zeron-worker-a cron timezone to Europe/Madrid (or re-pin the
  expression) so CEST-period and autumn-changeover nights are not silently
  skipped by the A guard (finding F-2, R2 scheduling change — owner-gated);
  F-B5, whether OPS-001A and OPS-001C should share branch
  task/ops-001a-run-receipt or be split before OPS-001C can integrate.
  Closed by owner action on 2026-11-14 and verification on 2026-11-15: the
  review-lane route fix (B re-pointed to direct claude-opus-5-5 review, four
  reviews landed) and the OPERATIONS.md DST wording question (F-1 was inverted
  — the prose was already correct, so no doc change is needed).

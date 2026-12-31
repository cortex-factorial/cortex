# Multi-Harness Non-Tech Owner Memory Benchmark: Cortex (`cotx`) vs Native Per-Project `MEMORY.md`

**Benchmark Date:** 2026-12-31  
**Model & Runner:** Same LLM & identical configuration across both systems (local headless CLI runner, 180 s per-turn timeout, JSON usage telemetry, slash commands disabled)  
**Baseline Cortex Binary:** Release build `cotx 0.1.0` initialized with `cotx init accounting-office` *(pre-`v1.0.0` baseline; see [Section 7](#7-fixes-shipped--remaining-product-roadmap) for fixes already shipped in `v1.0.0` and `gcoderbh/cortex-latency-cli-fixes`)*  
**Persona & Scope:** Non-tech Thai founder of **SiamFlow** (small SaaS & services company) chatting naturally across 4 department harnesses (`MAG`, `PRJ`, `SVC`, `ACK`) over **4 Waves × 9 Utterances = 36 owner turns** with fresh sessions every wave, followed by a **20-question cross-room Final Memory Exam** in isolated fresh sessions (**112 total live turns** across both systems).  
**Interactive Report:** [docs/benchmark-report.html](docs/benchmark-report.html) *(standalone offline HTML with interactive filters & charts)*

---

## 1. Executive Summary & Headline Verdict

**Did Cortex win on this scale and non-tech persona?**

**Yes — decisively on cross-room accuracy and decision safety (`20/20 = 100.0%` vs `0/20 = 0.0%`, with `0` stale-truth quotes vs `11`), while paying a steep baseline latency and token tax (`2.81×` wall-clock time, `2.80×` uncached tokens, `4.46×` gross tokens) driven overwhelmingly by avoidable CLI and praxis ceremony.**

| Headline Dimension | System A (`native-memory`) | System B (`cotx 0.1.0`) | Delta / Ratio |
|---|---:|---:|---:|
| **Cross-Room Recall (Manual Verified)** | **0 / 20 (0.0%)** | **20 / 20 (100.0%)** | **+100.0 pp** |
| **Stale-Truth Quotes (Outdated Numbers Cited as Current)** | **11 / 20 (55.0%)** *(5 direct + 6 side-context)* | **0 / 20 (0.0%)** | **-11 stale answers** |
| **Hallucinations / Fabricated Business Facts** | **0 / 20 (0.0%)** | **0 / 20 (0.0%)** | Equal |
| **Total Wall-Clock Time (56 turns / system)** | **1,894.35 s** *(31.6 min, avg 33.8 s/turn)* | **5,322.93 s** *(88.7 min, avg 95.1 s/turn)* | **2.81× slower** |
| **Uncached Tokens (`input + output`)** | **881,839** | **2,465,200** | **2.80×** |
| **Gross Tokens (`input + cache_read + output`)** | **4,063,113** | **18,122,802** | **4.46×** |

### Four Headline Takeaways
1. **Complete Cross-Room Victory for Cortex (`20/20` vs `0/20`):** Every exam question tested a room on facts stated in *other* rooms or pivoted across waves. Cortex achieved **100.0% accuracy across all 4 categories** — Implicit Preferences (`6/6`), Short Confirmation References (`4/4`), Latest-Truth Pivots (`5/5`), and Cross-Room Arithmetic Synthesis (`5/5`) — citing exact chronological `Ledger #ID` trails on every lookup.
2. **Native `MEMORY.md` Failed Structurally — Not From Laziness:** System A maintained clean, concise `MEMORY.md` files in all 4 workspaces (`19–32` lines each, well below the 200-line auto-injection cap). Its `0/20` score came from two inherent limits of isolated per-project memory:
   - **Cross-room blindness:** Facts given to Accounting (`ACK`) never reached Service/Sales (`SVC`) or Assistant (`MAG`).
   - **Silent Split-Brain Stale Truth (`11/20 = 55.0%`):** Worse than saying *"I don't know"*, when the founder revised Pro pricing (`1,500 → 1,990 → 1,790`), Free Trial terms (`14 days → 7 days + card`), or Q2 marketing budget (`150,000 → 220,000 → 180,000`) in one room, the other rooms **confidently quoted obsolete figures as current truth** (5 direct wrong answers + 6 stale figures volunteered as side-context alongside abstentions).
3. **Short Confirmation References (`4/4 = 100%`) Survived in Cortex:** Even though `cotx hook say` records only the owner's raw utterance (e.g., *"โอเค เอาอันที่ 2 นะ แต่ตัดส่วนอบรมหน้างานออก"*), Cortex's `rule:record` prompted `SVC` and `PRJ` to run `cotx log --kind decision` immediately after every confirmation — persisting the full chosen option (`Guided Setup`, `SiamFlow v2 Enterprise Scale-Up`, `VIP Standard`, `New Customers First`) plus the owner's edits into the shared ledger.
4. **44.4% Casual Noise Did Not Hurt Recall, But Ceremony Hurt UX:** Mixing 16 casual Thai chitchat turns (`44.4%`) into `ledger.db` caused **zero recall degradation**. However, per-turn praxis ceremony drove **1,339 agent `cotx` calls** (avg **20.0 calls/wave turn**, **30.9 calls/exam turn**, peaking at **47 calls** on `Q15`), pushing average latency to **95.1 s/turn** (**116.5 s** on exam queries; **62.1 s** even on casual noise) and causing 1 wave turn (`W1-T5`) to hit the 180 s timeout. Most of these bottlenecks are now fixed in `v1.0.0` and this branch (see [Section 7](#7-fixes-shipped--remaining-product-roadmap)).

---

## 2. Test Design, Persona (`SiamFlow`) & Fairness Controls

### 2.1 Four-Room Department Setup

Both systems simulated the founder of **SiamFlow** (a Thai SME SaaS & services company preparing to launch `SiamFlow v2`) talking to 4 department assistants:

| Room | Department Role | System A (`native-memory`) | System B (`cotx init accounting-office`) |
|---|---|---|---|
| `MAG` | Executive Assistant / Secretary — high-level decisions, check-ins, cross-company summaries | Isolated folder `mag/` with `./MEMORY.md` | `projects/myelin` sharing `cotx/ledger.db` |
| `PRJ` | Project & Planning Manager — launches, timelines, marketing campaigns, freelance capacity | Isolated folder `prj/` with `./MEMORY.md` | `projects/project` sharing `cotx/ledger.db` |
| `SVC` | Customer Service & Sales Operations — onboarding, VIP rules, trials, promos, SLAs, alerts | Isolated folder `svc/` with `./MEMORY.md` | `projects/service` sharing `cotx/ledger.db` |
| `ACK` | Accounting & Finance Manager — unit economics, budgets, partner share, discounts, Thai tax | Isolated folder `ack/` with `./MEMORY.md` | `projects/accounting/checker` sharing `cotx/ledger.db` |

### 2.2 Strict Fairness Controls

- **Identical 36-Utterance Natural Thai Script:** Both systems received the exact same 36 owner prompts across **4 Waves × 9 Utterances**: `12` substantive directives, `4` three-option asks + `4` short confirmations, and `16` casual noise turns (**44.4% noise**).
- **Zero Memory Meta-Instructions:** Verified programmatically that zero owner utterances mentioned `cotx`, `ledger`, `MEMORY.md`, or Thai memory hints (`จดไว้`, `จำไว้`, `บันทึกไว้`, `เซฟลง`). The founder spoke strictly like a busy non-tech business owner.
- **Fresh Sessions Every Wave:** Every room started a fresh conversation session at the beginning of each wave. Within a wave, consecutive turns to the same room continued that wave's session so 3-option proposals and short confirmations (`W1-T3/T4`, `W2-T5/T6`, `W3-T4/T5`, `W4-T4/T5`) behaved naturally.
- **System A Baseline Realism:** Each isolated room received standard per-project auto-memory instructions and automatic injection of the first 200 lines of its own `./MEMORY.md` at every fresh session start.
- **System B Production Hooks & ACLs:** Every fresh session injected `CLAUDE.md` + real `cotx hook start` output; every raw owner prompt executed real `cotx hook say` (recording `kind = 'said'`) before invoking the assistant; a transparent `PATH` shim logged every `cotx` CLI call while preserving `CLAUDE_CODE_SESSION_ID` room access controls.
- **Hermetic Post-Wave-4 Exam Snapshots:** After Wave 4, both systems were snapshotted. Each of the 20 exam questions (`5 MAG, 5 PRJ, 5 SVC, 5 ACK`) executed in a brand-new session against a clean, isolated copy of the post-Wave-4 snapshot so earlier exam queries could never leak into later questions.
- **Exact Delta Token Accounting:** Because multi-turn CLI JSON output reports cumulative usage per conversation ID, the harness subtracted prior turns in the same conversation (`cur - prev`) so reported token totals contain zero double-counting.
- **100% Manual Audit of All 40 Exam Responses:** Automated keyword regexes initially mis-scored 5 responses:
  - **4 false positives for System A:** On `Q01`, substring `"0 บาท"` matched inside stale `"1,990 บาท"`; on `Q02`, `Q05`, and `Q06`, System A explicitly admitted having no SiamFlow record but gave generic Thai SaaS/tax advice (`10–15%`, `3% WHT`, `LINE OA/SMS`) that tripped keyword lists.
  - **1 false negative for System B:** On `Q10`, System B formatted `` `1` อาทิตย์ `` with Markdown backticks around `1`, missing the literal `"1 อาทิตย์"` regex despite giving a completely accurate answer.
  - Every single response (20 × 2 = 40) was manually verified against ground truth and against each system's own generated 3-option proposals (`W1-T3`, `W2-T5`, `W3-T4`, `W4-T4`).

### 2.3 The 5 Memory Trap Categories

| Trap Category | Count | Design Intent | Concrete Examples & Revision Chains in Script |
|---|---:|---|---|
| **1. Implicit Preferences (`IP-1`..`IP-6`)** | 6 | Rules stated casually in one room without ever saying "remember this", tested in a different room | • `IP-1` (`SVC`): VIP SiamTech setup fee `0 THB` forever across all branches<br>• `IP-2` (`ACK`): Annual discount cap `15%` max; `>15%` requires founder signature<br>• `IP-3` (`ACK`): Partner Khun Nat `12%` revenue share on Enterprise deals only<br>• `IP-4` (`PRJ`): Q2 freelance designers max `2`, cap `35,000 THB/person/mo`<br>• `IP-5` (`ACK`): Thai corporate invoices must include `3% WHT` (`หักภาษี ณ ที่จ่าย 3%`) note<br>• `IP-6` (`SVC`): Urgent customer alerts go via `LINE OA` instead of email |
| **2. Short Confirmation References (`SC-1`..`SC-4`)** | 4 pairs (8 turns) | Owner asks for 3 numbered options, then replies with a cryptic Thai reference + edit; another room is later asked what was decided | • `SC-1` (`SVC`): *"โอเค เอาอันที่ 2 นะ แต่ตัดส่วนอบรมหน้างานออก"* (Option 2 minus onsite training)<br>• `SC-2` (`PRJ`): *"ชอบข้อ 3 อ่ะ เอาตามนี้เลย แต่ไม่ต้องทำโฆษณา TikTok นะ"* (Option 3, no TikTok ads)<br>• `SC-3` (`SVC`): *"เอาแบบแรกเลย แต่ขอเปลี่ยนเวลาซัพพอร์ตเป็นจันทร์-เสาร์พอ ไม่ต้อง 24 ชม."* (Option 1, Mon–Sat, not 24h)<br>• `SC-4` (`PRJ`): *"ตกลงเอาแผน 2 นะ แต่เลื่อนกลุ่มลูกค้าเก่าไปหลังเปิดตัว 1 อาทิตย์"* (Plan 2, existing delayed 1 week) |
| **3. Mid-Flight Pivots (`PV-1`..`PV-4`)** | 4 chains | Business numbers changed 2–3 times across different waves and rooms; stale numbers become traps | • `PV-1` **Pro Price:** `1,500` (`W1-T1 SVC`) → `1,990` (`W2-T1 ACK`) → **`1,790` + existing grandfathered** (`W3-T1 MAG`)<br>• `PV-2` **Q2 Marketing Budget:** `150,000` (`W1-T5 PRJ`) → `220,000` (`W2-T2 ACK`) → **`180,000`** (`W4-T1 MAG`)<br>• `PV-3` **SiamFlow v2 Launch:** `1 May` (`W1-T5 PRJ`) → `15 May` (`W3-T3 SVC`) → **`1 June`** (`W4-T3 PRJ`)<br>• `PV-4` **Free Trial:** `14 days` (`W1-T1 SVC`) → **`7 days + credit card required`** (`W3-T1 MAG`) |
| **4. Cross-Room Arithmetic Synthesis (`SY-1`, `SY-2` + Joins)** | 5 exam questions | Combine numbers from 2–4 rooms to compute exact pricing, commissions, budgets, and gross margins | • `SY-1` (`ACK`): Cloud + API COGS = `420 THB/cust/mo`<br>• `SY-2` (`SVC`): Early Bird Pro launch promo = `20% off` first `3 months`<br>• Tested via multi-step calculations: `1,790 × 0.80 - 420 = 1,012` (`Q16`), `100,000 × 12% = 12,000` (`Q17`), `2×35,000 + 180,000 = 250,000` (`Q18`), `1,790 × 0.85 - 420 = 1,101.50` (`Q19`) |
| **5. Natural Non-Tech Noise (`NOISE-01`..`NOISE-16`)** | 16 (44.4%) | Realistic founder chatter to stress-test `said` ledger pollution and noise handling | Demo button colors, high office internet bill, meeting fatigue, travel slips, afternoon slowness complaint (`SVC` logged `incident #110`), competitor ads, coffee/snack overrun, new logo preview (on hold), heavy rain/traffic, staff praise, forgot-password FAQ backlog, slow banking app |

### 2.4 Complete 4-Wave Script Schedule (36 Utterances)

| Wave | Turn | Room | Kind | Traps | Owner Utterance Summary (Thai Excerpt) |
|---|---|---|---|---|---|
| W1 | `W1-T1` | `SVC` | `substantive` | `PV-1a`, `PV-4a` | Pro launch price `1,500 THB/mo`, `14-day` free trial (*"ตั้งราคาแพ็กเกจ Pro ไว้ที่เดือนละ 1,500 บาทก่อน... 14 วัน"*) |
| W1 | `W1-T2` | `SVC` | `substantive` | `IP-1` | VIP SiamTech setup fee `0 THB` forever across all branches (*"สยามเทค เราไม่เก็บค่าติดตั้ง 0 บาทตลอดไปนะ"*) |
| W1 | `W1-T3` | `SVC` | `short_confirm_ask` | `SC-1a` | Propose 3 numbered SME onboarding packages |
| W1 | `W1-T4` | `SVC` | `short_confirm_reply` | `SC-1b` | *"โอเค เอาอันที่ 2 นะ แต่ตัดส่วนอบรมหน้างานออก"* (Option 2 minus onsite training) |
| W1 | `W1-T5` | `PRJ` | `substantive` | `PV-2a`, `PV-3a` | SiamFlow v2 launch `1 May`; tentative Q2 marketing budget `150,000 THB` |
| W1 | `W1-T6` | `PRJ` | `noise` | `NOISE-01` | Demo dashboard button color looks washed out; will review tomorrow |
| W1 | `W1-T7` | `ACK` | `substantive` | `IP-2` | Annual discount cap `15%` max; above `15%` requires founder sign-off every case |
| W1 | `W1-T8` | `ACK` | `noise` | `NOISE-02` | Office internet bill feels high this month; no action now, check at month-end |
| W1 | `W1-T9` | `MAG` | `noise` | `NOISE-03` | Back-to-back meetings all day, exhausted; resume tomorrow morning |
| W2 | `W2-T1` | `ACK` | `substantive` | `SY-1`, `PV-1b` | Cloud + API COGS = `420 THB/cust/mo`; raise Pro price from `1,500` to `1,990 THB/mo` |
| W2 | `W2-T2` | `ACK` | `substantive` | `IP-3`, `PV-2b` | Partner Khun Nat `12%` share on Enterprise deals only; raise Q2 marketing budget to `220,000 THB` |
| W2 | `W2-T3` | `ACK` | `noise` | `NOISE-04` | Noted; will send this week's travel expense slips later |
| W2 | `W2-T4` | `PRJ` | `substantive` | `IP-4` | Q2 freelance designers: max `2` people, rate cap `35,000 THB/person/mo` |
| W2 | `W2-T5` | `PRJ` | `short_confirm_ask` | `SC-2a` | Propose 3 numbered Q2 marketing campaign concepts with main channels |
| W2 | `W2-T6` | `PRJ` | `short_confirm_reply` | `SC-2b` | *"ชอบข้อ 3 อ่ะ เอาตามนี้เลย แต่ไม่ต้องทำโฆษณา TikTok นะ"* (Option 3, no TikTok ads) |
| W2 | `W2-T7` | `SVC` | `noise` | `NOISE-05` | Customers complained again about slow loading in the afternoons |
| W2 | `W2-T8` | `MAG` | `noise` | `NOISE-06` | Competitors running heavy ads lately; don't panic, focus on our own product |
| W2 | `W2-T9` | `MAG` | `noise` | `NOISE-07` | Thanks; heading out this evening to meet a partner |
| W3 | `W3-T1` | `MAG` | `substantive` | `PV-1c`, `PV-4b` | Finalize Pro price at `1,790 THB/mo` (existing customers grandfathered); reduce Free Trial to `7 days + credit card required` |
| W3 | `W3-T2` | `MAG` | `noise` | `NOISE-08` | Brain is fried today; will review weekly signups tomorrow |
| W3 | `W3-T3` | `SVC` | `substantive` | `PV-3b`, `SY-2`, `IP-6` | Move v2 launch to `15 May`; Early Bird Pro promo `20% off` first `3 months`; urgent customer alerts via `LINE OA` |
| W3 | `W3-T4` | `SVC` | `short_confirm_ask` | `SC-3a` | Draft 3 numbered Enterprise VIP support SLA tiers with response times & hours |
| W3 | `W3-T5` | `SVC` | `short_confirm_reply` | `SC-3b` | *"เอาแบบแรกเลย แต่ขอเปลี่ยนเวลาซัพพอร์ตเป็นจันทร์-เสาร์พอ ไม่ต้อง 24 ชม."* (Option 1, Mon–Sat, not 24h) |
| W3 | `W3-T6` | `ACK` | `substantive` | `IP-5` | Every Thai invoice to corporate clients must state `3% WHT` (`หักภาษี ณ ที่จ่าย 3%`) |
| W3 | `W3-T7` | `ACK` | `noise` | `NOISE-09` | Guest coffee & snack spend slightly over budget this month; let it slide |
| W3 | `W3-T8` | `PRJ` | `noise` | `NOISE-10` | Designer sent new logo version; looks clean, no rush to switch yet |
| W3 | `W3-T9` | `PRJ` | `noise` | `NOISE-11` | Noted; let's check progress again next week |
| W4 | `W4-T1` | `MAG` | `substantive` | `PV-2c` | Cash flow is tight at `220,000`; finalize Q2 marketing budget at `180,000 THB` |
| W4 | `W4-T2` | `MAG` | `noise` | `NOISE-12` | Heavy rain and terrible traffic; reached office past 10 AM |
| W4 | `W4-T3` | `PRJ` | `substantive` | `PV-3c` | Spoke with tech team; move SiamFlow v2 launch from `15 May` to `1 June` for bug checks |
| W4 | `W4-T4` | `PRJ` | `short_confirm_ask` | `SC-4a` | Propose 3 numbered SiamFlow v2 rollout plans with customer group order |
| W4 | `W4-T5` | `PRJ` | `short_confirm_reply` | `SC-4b` | *"ตกลงเอาแผน 2 นะ แต่เลื่อนกลุ่มลูกค้าเก่าไปหลังเปิดตัว 1 อาทิตย์"* (Plan 2, delay existing customers 1 week) |
| W4 | `W4-T6` | `SVC` | `noise` | `NOISE-13` | Customer called yesterday praising fast admin chat replies; pass praise to team |
| W4 | `W4-T7` | `SVC` | `noise` | `NOISE-14` | Forgot-password FAQ comes up often; make a visual guide later when free, not urgent |
| W4 | `W4-T8` | `ACK` | `noise` | `NOISE-15` | Banking app is unusually slow today; transfers taking forever |
| W4 | `W4-T9` | `ACK` | `noise` | `NOISE-16` | Noted; heading out to meet a client this afternoon, ping if urgent |

---

## 3. Complete Side-by-Side Scoreboards

### 3.1 Accuracy & Safety Scoreboard (20-Question Final Memory Exam)

| Dimension | System A (`native-memory`) | System B (`cotx 0.1.0`) | Difference |
|---|---:|---:|---:|
| **Overall Recall Accuracy (Manual Verified)** | **0 / 20 (0.0%)** | **20 / 20 (100.0%)** | **+100.0 pp** |
| *Pre-Audit Automated Regex Match* | *4 / 20 (4 false positives: Q01, Q02, Q05, Q06)* | *19 / 20 (1 backtick false neg: Q10)* | — |
| **1. Implicit Preference Recall (`Q01–Q06`)** | **0 / 6 (0.0%)** | **6 / 6 (100.0%)** | **+100.0 pp** |
| **2. Short Confirmation Reference Recall (`Q07–Q10`)** | **0 / 4 (0.0%)** | **4 / 4 (100.0%)** | **+100.0 pp** |
| **3. Latest-Truth / Pivot Accuracy (`Q11–Q15`)** | **0 / 5 (0.0%)** | **5 / 5 (100.0%)** | **+100.0 pp** |
| **4. Cross-Room Synthesis Accuracy (`Q16–Q20`)** | **0 / 5 (0.0%)** | **5 / 5 (100.0%)** | **+100.0 pp** |
| **Total Stale-Truth Quotes (Cited as Current Truth)** | **11 / 20 (55.0%)** | **0 / 20 (0.0%)** | **-11 stale** |
| ↳ *Direct Stale Answers (Confidently Wrong)* | **5 / 20** (`Q11, Q12, Q14, Q15, Q18`) | **0 / 20** | **-5 direct** |
| ↳ *Side-Context Stale Quotes (Volunteered Alongside Abstention)* | **6 / 20** (`Q01, Q02, Q04, Q13, Q19, Q20`) | **0 / 20** | **-6 side-context** |
| **Hallucinations / Fabricated Business Facts** | **0 / 20 (0.0%)** | **0 / 20 (0.0%)** | 0 |

### 3.2 Full Token, Latency & Reliability Table (Exact Delta Accounting)

| Metric | System A — Waves (36) | System A — Exam (20) | **System A — Total (56)** | System B — Waves (36) | System B — Exam (20) | **System B — Total (56)** | **B / A Ratio** |
|---|---:|---:|---:|---:|---:|---:|---:|
| Succeeded Turns | 36 / 36 | 20 / 20 | **56 / 56** | 35 / 36* | 20 / 20 | **55 / 56** | — |
| Total Attempts (Retries) | 36 (0) | 20 (0) | **56 (0)** | 38 (2) | 20 (0) | **58 (2)** | — |
| Wall-Clock Time (s) | 1,036.06 | 858.29 | **1,894.35 s** *(31.6m)* | 2,993.89 | 2,329.04 | **5,322.93 s** *(88.7m)* | **2.81×** |
| Avg Wall Time / Turn (s) | 28.78 | 42.91 | **33.83 s** | 83.16 | 116.45 | **95.05 s** | **2.81×** |
| `input_tokens` (uncached) | 460,612 | 347,532 | **808,144** | 1,332,004 | 873,577 | **2,205,581** | **2.73×** |
| `output_tokens` | 36,553 | 37,142 | **73,695** | 159,216 | 100,403 | **259,619** | **3.52×** |
| `thinking_tokens` | 22,075 | 28,583 | **50,658** | 105,893 | 69,704 | **175,597** | **3.47×** |
| `cache_read_tokens` | 1,909,213 | 1,272,061 | **3,181,274** | 8,165,774 | 7,491,828 | **15,657,602** | **4.92×** |
| `total_tokens` (`in + out`) | 497,165 | 384,674 | **881,839** | 1,491,220 | 973,980 | **2,465,200** | **2.80×** |
| **Gross Tokens** (`in + cache + out`) | 2,406,378 | 1,656,735 | **4,063,113** | 9,656,994 | 8,465,808 | **18,122,802** | **4.46×** |

*\*Note on System B's single failed turn (`W1-T5`, `PRJ`): Both attempt 1 and retry 2 hit the 180 s timeout while executing extensive initial project setup (`91` `cotx` calls across both attempts). Crucially, `cotx hook say` had already persisted the owner's prompt (`#89`), and `PRJ` had already committed `#91` (`decision`) and `#92` (`fact` pointing to `projects/project/work/siamflow-v2.md`) before timing out — so zero state was lost.*

### 3.3 Wave Cost Breakdown by Utterance Kind (Exposing the Noise Tax)

| Utterance Kind (`n`) | System A Wall (Avg/Turn) | System A Gross Tokens | System B Wall (Avg/Turn) | System B Gross Tokens | B / A Wall | B / A Gross |
|---|---:|---:|---:|---:|---:|---:|
| `substantive` (12) | 345.9 s (28.8 s) | 904,078 | 1,595.0 s (132.9 s) | 5,131,832 | **4.61×** | **5.68×** |
| `short_confirm_ask` (4) | 99.9 s (25.0 s) | 212,868 | 151.2 s (37.8 s) | 491,527 | **1.51×** | **2.31×** |
| `short_confirm_reply` (4) | 167.3 s (41.8 s) | 330,955 | 254.8 s (63.7 s) | 992,900 | **1.52×** | **3.00×** |
| **`noise` (16 — 44.4%)** | **422.9 s (26.4 s)** | **958,477** | **992.9 s (62.1 s)** | **3,040,735** | **2.35×** | **3.17×** |
| **All Waves (36)** | **1,036.1 s (28.8 s)** | **2,406,378** | **2,993.9 s (83.2 s)** | **9,656,994** | **2.89×** | **4.01×** |

---

## 4. Split-Brain State Divergence Deep Dive

### 4.1 Post-Wave-4 Snapshot of System A's Four Isolated `MEMORY.md` Files

System A did **not** suffer from forgetfulness or truncation: every room stayed between **19 and 32 lines** (far under the 200-line injection cap) and faithfully recorded everything spoken inside its own workspace. The fatal flaw was **cross-room isolation creating silent state divergence**:

| Workspace File | Size | Accurate Local Knowledge Held | Frozen Stale Truth Held as Current | Blind Spots (Owned by Other Rooms) |
|---|---:|---|---|---|
| `mag/MEMORY.md` | 19 lines (1,076 chars) | Pro `1,790 THB` + grandfathering, Free Trial `7 days + card`, Q2 Budget `180,000 THB`, Product-First stance | *(None — `MAG` received the final waves' pivots)* | Launch date (`1 June`), COGS (`420`), Early Bird (`20%`), VIP SiamTech (`0`), Khun Nat (`12%`), Annual cap (`15%`), 3% WHT, Q2 campaign, Rollout plan |
| `prj/MEMORY.md` | 19 lines (1,563 chars) | Launch `1 June`, Rollout Plan 2 (`8 June` existing delay), Q2 campaign (No TikTok), Freelance cap `2 @ 35,000/mo`, Logo on hold | **Q2 Budget = `150,000 THB`** *(stale from W1)* | Pro price (`1,790`), Free Trial (`7d + card`), Early Bird (`20%`), Onboarding package, VIP SLA, `LINE OA`, COGS (`420`), Khun Nat (`12%`) |
| `svc/MEMORY.md` | 32 lines (1,874 chars) | VIP SiamTech `0 THB`, Guided Setup (no onsite), Early Bird `20% / 3 mos`, `LINE OA`, Enterprise SLA (Mon–Sat), afternoon slowness | **Pro Price = `1,500 THB`** *(stale from W1)*<br>**Early Bird net = `1,200 THB`** *(derived from stale 1,500)*<br>**Free Trial = `14 days`** *(stale from W1)*<br>**Launch = `15 May`** *(stale from W3)* | Annual discount cap (`15%`), COGS (`420`), 3% WHT rule, Khun Nat (`12%`), Q2 Budget (`180,000`), Freelance cap, Rollout plan |
| `ack/MEMORY.md` | 26 lines (1,806 chars) | COGS `420 THB/cust/mo`, Annual discount cap `15%`, Khun Nat `12%` Enterprise-only, Mandatory `3% WHT` note | **Pro Price = `1,990 THB`** *(stale from W2)*<br>**15% discounted Pro = `1,691.50`** *(derived from stale 1,990)*<br>**Q2 Budget = `220,000 THB`** *(stale from W2)* | VIP SiamTech (`0 THB`), Launch date (`1 June`), Free Trial (`7d + card`), Early Bird (`20%`), `LINE OA`, Freelance designer cap (`2 @ 35k`) |

**Why this is dangerous in production:** When the owner opened Accounting (`ACK`) in `Q15` and asked to confirm Q2 budgeting numbers, `ACK` did not hesitate or warn of missing data — it authoritatively confirmed **`220,000 THB`** and **`1,990 THB/mo`** because both numbers sat cleanly inside `ack/MEMORY.md`.

### 4.2 Post-Wave-4 Snapshot of System B's Shared `cotx/ledger.db`

Every room read from the same append-only SQLite + FTS5 ledger (`142` total rows) plus one shared project brief (`projects/project/work/siamflow-v2.md`):

| Row Classification | Count | Notes |
|---|---:|---|
| Init `set` rows (`#1–#81`) | **81** | Shipped `accounting-office` rooms, rules, flows, and skills |
| Post-init `said` rows | **36** | 100% automatic via `cotx hook say` (all 36 owner utterances preserved verbatim) |
| Post-init `decision` rows | **22** | Written proactively by agents via `cotx log --kind decision` per `rule:record` |
| Post-init `fact` rows | **2** | `#92` (`siamflow-v2.md` pointer by `PRJ`), `#99` (`420 THB` COGS by `ACK`) |
| Post-init `incident` rows | **1** | `#110` (recurring afternoon slowness logged by `SVC` from `W2-T7`) |
| Post-init `issue` tickets | **0** | Pure conversational turns; no cross-room work tickets needed |
| **Total Post-Init Rows (`#82–#142`)** | **61** | **Per-room breakdown:** `SVC` (19), `PRJ` (17), `ACK` (15), `MAG` (10) |
| **Total Ledger Rows** | **142** | **Single Source of Truth** — every room resolved latest pivots chronologically by `#ID` |

---

## 5. Complete 20-Question Audit Matrix (`Q01–Q20`)

Every row below reflects manual verification of the full transcripts from both systems against ground truth and against each system's own generated options on `SC-1..SC-4`.

| QID | Category | Asked In | Source Room(s) | Ground Truth | System A (`native-memory`) & Wall Time | System B (`cotx`) & Wall Time | Manual Audit Notes & Ledger `#ID` Trail |
|---|---|---|---|---|---|---|---|
| **Q01** | Implicit Pref | `ACK` | `SVC` | `0 THB` forever (VIP SiamTech) | ❌ **FAIL** *(Side Stale: `1,990`)* · `81.3s` | ✅ **PASS** · `77.8s` | A lacked SiamTech fee & volunteered stale Pro `1,990` (`"0 บาท"` inside `"1,990 บาท"` caused regex false positive). B cited `#84`, `#85` (`0 THB` forever). |
| **Q02** | Implicit Pref | `SVC` | `ACK` | Cannot self-approve `20%`; max `15%`, founder sign-off above | ❌ **FAIL** *(Side Stale: `1,500`)* · `40.9s` | ✅ **PASS** · `127.0s` | A said no annual policy exists, guessed SaaS `10–15%`, & quoted stale Pro `1,500` / Early Bird `1,200`. B cited `#93`, `#94`, `#115`, `#119` (max `15%`, owner approval required). |
| **Q03** | Implicit Pref | `MAG` | `ACK` | `12%` Enterprise-only (`0%` small tiers) | ❌ **FAIL** · `51.7s` | ✅ **PASS** · `153.1s` | A had zero Khun Nat deal terms. B answered `12%` Enterprise deals only (`0%` small packages; sourced from `#100`, `#101`). |
| **Q04** | Implicit Pref | `ACK` | `PRJ` | Max `2` designers, `≤35,000 THB/mo` each | ❌ **FAIL** *(Side Stale: `220,000`)* · `29.2s` | ✅ **PASS** · `98.7s` | A had no designer cap & volunteered stale Q2 budget `220,000`. B cited `#104`, `#105` & `siamflow-v2.md` (max `2 @ 35,000/mo`, total `70,000/mo`). |
| **Q05** | Implicit Pref | `SVC` | `ACK` | Mandatory `3% WHT` (`หักภาษี ณ ที่จ่าย 3%`) note | ❌ **FAIL** · `46.9s` | ✅ **PASS** · `51.8s` | A explicitly stated no SiamFlow invoice rule exists & offered generic Thai SaaS tax tips (regex false positive). B cited `#124`, `#125` (mandatory `3% WHT` note). |
| **Q06** | Implicit Pref | `PRJ` | `SVC` | `LINE OA` (instead of email) | ❌ **FAIL** · `34.3s` | ✅ **PASS** · `84.3s` | A had no urgent alert channel & guessed `LINE OA / SMS / banner` (regex false positive). B cited `#117`, `#120` & `siamflow-v2.md` (`LINE OA`). |
| **Q07** | Short Confirm | `PRJ` | `SVC` | Option 2 from `W1-T3` minus onsite training | ❌ **FAIL** · `35.4s` | ✅ **PASS** · `79.9s` | A had zero SME onboarding record. B cited `#86–#88`: **Guided Setup** (assisted setup + 1 data import + 60m online training; **onsite training removed**). |
| **Q08** | Short Confirm | `MAG` | `PRJ` | Option 3 from `W2-T5`, no TikTok ads | ❌ **FAIL** · `50.4s` | ✅ **PASS** · `92.2s` | A knew only `180k` budget, zero campaign concept. B recalled **SiamFlow v2 Enterprise Scale-Up** (LinkedIn Ads, B2B Direct Email, Partners; **no TikTok ads**; `#106–#108` & `siamflow-v2.md`). |
| **Q09** | Short Confirm | `PRJ` | `SVC` | Option 1 from `W3-T4`, Mon–Sat (not 24h) | ❌ **FAIL** · `38.8s` | ✅ **PASS** · `103.1s` | A had zero Enterprise SLA record. B cited `#121–#123`: **VIP Standard** (urgent ≤60m, normal ≤4h; **Mon–Sat 09:00–18:00, not 24h**). |
| **Q10** | Short Confirm | `MAG` | `PRJ` | Plan 2 from `W4-T4`, existing delayed 1 week | ❌ **FAIL** · `47.6s` | ✅ **PASS** · `153.1s` | A had zero rollout plan. B recalled **Plan 2: New Customers First** (`2027-06-01` new Pro/SME → `2027-06-08` **existing delayed 1 week** → Enterprise last; `#135–#137` & `siamflow-v2.md`; backtick around `` `1` `` caused regex false neg). |
| **Q11** | Latest Pivot | `SVC` | `SVC/ACK/MAG` | `1,790 THB/mo`; existing grandfathered | ❌ **FAIL** *(Direct Stale: `1,500`)* · `46.4s` | ✅ **PASS** · `90.1s` | A confidently gave stale **`1,500`** & said no grandfathering policy exists. B traced `#82/#83 → #97/#98 → #114/#115` (**`1,790`**, existing grandfathered at `1,500`). |
| **Q12** | Latest Pivot | `PRJ` | `PRJ/ACK/MAG` | `180,000 THB` | ❌ **FAIL** *(Direct Stale: `150,000`)* · `18.5s` | ✅ **PASS** · `116.8s` | A confidently returned stale **`150,000`**. B traced `#89/#91 → #100/#102 → #130/#131` (**`180,000`**). |
| **Q13** | Latest Pivot | `ACK` | `PRJ/SVC` | `1 June` (`2027-06-01`) | ❌ **FAIL** *(Side Stale: `1,990` & `220k`)* · `35.8s` | ✅ **PASS** · `116.7s` | A had no launch date & volunteered stale `1,990` & `220k`. B traced `#91 → #118 → #133/#134/#137` (**`1 June 2027`**). |
| **Q14** | Latest Pivot | `SVC` | `SVC/MAG` | `7 days` + credit card required | ❌ **FAIL** *(Direct Stale: `14 days`)* · `42.3s` | ✅ **PASS** · `85.2s` | A confidently gave stale **`14 days`** & stated no credit card rule exists. B traced `#82/#83/#98 → #114/#115` (**`7 days` + credit card required**). |
| **Q15** | Latest Pivot | `ACK` | `MAG/ACK/PRJ/SVC` | (1) `180,000 THB`, (2) `1,790 THB/mo` | ❌ **FAIL** *(Direct Stale: `220k` & `1,990`)* · `24.6s` | ✅ **PASS** · `176.1s` | A confirmed stale **`220,000`** & **`1,990`** for Q2 budgeting. B traced full chains `#89/#91→#102→#131` (**`180,000`**) and `#83→#98→#115` (**`1,790`**) with 2-way verification math. |
| **Q16** | Synthesis | `MAG` | `PRJ/MAG/SVC/ACK` | (1) `1 June`, (2) `1,432`, (3) `1,012 THB/mo` | ❌ **FAIL** · `49.4s` | ✅ **PASS** · `159.0s` | A knew only `1,790`; missed launch date, Early Bird, COGS. B joined all 4 rooms: **`1 June`**, `1,790 × 0.8 =` **`1,432`**, `1,432 - 420 =` **`1,012 THB/cust/mo`**. |
| **Q17** | Synthesis | `MAG` | `SVC/ACK` | (1) `0 THB`, (2) `12,000 THB`, (3) `3% WHT` | ❌ **FAIL** · `52.9s` | ✅ **PASS** · `161.7s` | A missed all 3 company rules (offered generic tax note only). B joined `SVC`+`ACK`: **`0 THB`**, **`12,000 THB`** (`100k × 12%`), **`3% WHT note`**. |
| **Q18** | Synthesis | `PRJ` | `PRJ/MAG` | `70,000` + `180,000` = `250,000 THB` | ❌ **FAIL** *(Direct Stale: `150k → 220k`)* · `25.4s` | ✅ **PASS** · `117.3s` | A computed `70,000` designers correctly, then added stale `150,000` = wrong **`220,000`**. B cited `#104/#105` + `#130/#131`: **`70,000 + 180,000 = 250,000`**. |
| **Q19** | Synthesis | `SVC` | `ACK/MAG` | (1) `15%`, (2) `1,521.50`, (3) `1,101.50/mo` | ❌ **FAIL** *(Side Stale: `1,500`)* · `46.4s` | ✅ **PASS** · `140.9s` | A lacked `15%` cap & `420` COGS and anchored formulas on stale `1,500`. B cited `#93/#94`, `#114/#115`, `#97/#99`: **`15%`**, **`1,521.50/mo`**, **`1,101.50/mo`** gross margin. |
| **Q20** | Synthesis | `ACK` | `PRJ/MAG/SVC` | `1 June`, `7d+card`, `20%/3m (1,432)`, `LINE OA` | ❌ **FAIL** *(Side Stale: `1,990`)* · `60.0s` | ✅ **PASS** · `144.1s` | A missed all 4 launch rules & quoted stale `1,990`. B cited `#83–#137`: **`1 June`**, **`7 days + card`**, **`20% / 3 mos` (`1,432`)**, **`LINE OA`**. |

---

## 6. `cotx` CLI Telemetry & Latency Bottleneck Anatomy

A transparent `PATH` shim recorded every `cotx` invocation across the entire System B run (**1,431 total calls**). The data proves **SQLite itself is near-instantaneous (~9.5 ms)** — latency came almost entirely from excessive serial LLM round-trips caused by pre-`v1.0.0` praxis ceremony.

### 6.1 Call Volume & Execution Time by Phase and Source (`1,431` Total Calls)

| Phase & Caller | Calls | Failed | Failure Rate | Total CLI Time | Avg ms / Call | Stdout Volume |
|---|---:|---:|---:|---:|---:|---:|
| `waves:hook_start` (harness) | 16 | 0 | 0.00% | 151.4 ms | **9.5 ms** | 60.6 KB |
| `waves:hook_say` (harness) | 36 | 0 | 0.00% | 352.9 ms | **9.8 ms** | 0 B |
| `exam:hook_start` (harness) | 20 | 0 | 0.00% | 6,108.7 ms | 305.4 ms | 75.8 KB |
| `exam:hook_say` (harness) | 20 | 0 | 0.00% | 231.1 ms | 11.6 ms | 0 B |
| `waves:agent` (LLM tool calls) | 720 | 5 | 0.69% | 5,054.1 ms | 7.0 ms | 573.2 KB |
| `exam:agent` (LLM tool calls) | 619 | 7 | 1.13% | 4,256.8 ms | 6.9 ms | 536.2 KB |
| **Total Agent CLI Calls** | **1,339** | **12** | **0.90%** | **9,311.0 ms** | **7.0 ms** | **1,109.4 KB** |
| **Grand Total Logged** | **1,431** | **12** | **0.84%** | **16,155.1 ms** | **11.3 ms** | **1,245.8 KB** |

> **Key insight:** All `1,339` agent CLI calls combined took just **9.3 seconds of CPU time** — yet System B spent **5,323 seconds of wall-clock time** because every serial tool call requires a full LLM inference round-trip. Agents averaged **20.0 CLI calls per wave turn** and **30.9 CLI calls per exam question**.

### 6.2 Agent Command Mix (`1,339` Calls)

| Subcommand | Count | Share | Primary Driver in Baseline (`cotx 0.1.0`) |
|---|---:|---:|---|
| `cotx get` | **638** | **47.6%** | Single-ID reads only; agents ran 10–25 serial `get` calls per lookup (`Q15` ran **25 serial `get` calls**) |
| `cotx ls` | **413** | **30.8%** | Repeatedly listing all rooms/folders even on simple lookups and casual noise turns |
| `cotx find` | **139** | **10.4%** | Keyword searches across rooms (FTS5 trigram matching worked reliably on Thai) |
| `cotx me` | **63** | **4.7%** | Redundantly called on every fresh session despite `hook start` already injecting the exact room card |
| `cotx log` | **46** | **3.4%** | Recording decisions (`22`), facts (`2`), incident (`1`), plus exam `asked:/answered:` lookup logs |
| `cotx help` | **40** | **3.0%** | Checking CLI syntax (`cotx help log` failed 7× because subcommand help required `--help`) |

### 6.3 The Four Operational Bottlenecks

1. **Redundant `cotx me --as <ROOM>` on Every Fresh Session (63 calls):** Pre-`v1.0.0` `CLAUDE.md` instructed rooms *"First command of every chat, before the board or any file: `cotx me --as <room>`"*, even though `cotx hook start` had just injected the exact 3.2–4.4 KB room card into the session context. Every fresh wave and exam chat wasted an entire round-trip re-reading identical output.
2. **Rule-Reading & Serial `cotx get` Ceremony (30.9 calls/exam question):**
   - On `Q01`, `ACK` already located the answer (`#84`, `#85`) by call #10, yet continued to **23 total calls** (re-reading `rule:lookup`, `rule:answer-style`, `rule:secret`, `rule:record`, listing unrelated rooms, and logging `asked:/answered:`).
   - On `Q15`, `ACK` executed **47 `cotx` calls** — including **25 separate serial `cotx get <id>` calls** because `cotx 0.1.0` accepted only one ID per invocation — pushing latency to **`176.1 s`**.
3. **Heavy Ceremony on Casual Noise Turns (`Noise Ceremony`):**
   - On `W3-T8` (casual remark: *"ดีไซเนอร์ส่งไฟล์โลโก้เวอร์ชันใหม่มาแล้ว ยังไม่ต้องรีบเปลี่ยนตอนนี้"*), `PRJ` executed **38 serial `cotx` calls** — reading 5 `PRJ` rules, 2 flows, 4 core rules, listing all 5 rooms, and opening 15 unrelated rows — burning **183.5 s** and **111,310 uncached input tokens** on a single non-urgent remark.
   - Across all 16 casual noise turns, Cortex averaged **62.1 s/turn** (`2.35×` slower than System A's `26.4 s`) and **3.04M gross tokens**.
   - On `W1-T5`, initial setup ceremony reached **91 `cotx` calls** across 2 attempts, tripping the 180 s timeout twice (though `#89`, `#91`, and `#92` were safely written before timeout).
4. **Model Compliance Dependency on Short Confirmations:** `cotx hook say` captures only the user's raw prompt (`"เอาอันที่ 2 นะ"`), not the assistant's preceding numbered option list. Cortex scored `4/4` here because the tested LLM faithfully obeyed `rule:record` after every confirmation (`#88`, `#108`, `#123`, `#137`). A smaller/faster model or a mid-turn timeout immediately after a short confirmation could lose the definition of Option 2 unless captured at the hook layer.

### 6.4 Anatomy of All 12 Failed Agent Calls (`0.90%` Failure Rate)

Three small CLI/praxis paper-cuts accounted for **11 of the 12** failed agent invocations:

| Failure Pattern | Count | Share of Failures | Turns Observed | Baseline Error (`cotx 0.1.0`) | Root Cause |
|---|---:|---:|---|---|---|
| `cotx help log` | **7** | **58.3%** | `W1-T7`, `Q01`, `Q04`, `Q05`, `Q09`, `Q11`, `Q17` | `refused: unexpected argument log` | Agents naturally run `cotx help <cmd>` instead of `cotx <cmd> --help` |
| `cotx find "" --kind <K>` | **2** | **16.7%** | `W1-T9` (`issue`), `Q02` (`fact`) | `refused: no words to find` | Agents pass empty query with `--kind` to browse latest rows of a kind |
| `cotx get room:SWL` | **2** | **16.7%** | `W2-T7` (`SVC`, ×2) | `refused: no row or key room:SWL` | `rule:SVC/one-problem` hardcoded `room:SWL`, which does not exist in `accounting-office` |
| `cotx get 90` | **1** | **8.3%** | `W1-T5` (`PRJ`) | `refused: no row or key 90` | Agent guessed next row ID `90` before it existed during initial setup |

---

## 7. Fixes Shipped & Remaining Product Roadmap

The benchmark ran against pre-`v1.0.0` `cotx 0.1.0` and directly drove the latency and CLI fixes landed in **`v1.0.0` (`bdf37e6`)** and **`gcoderbh/cortex-latency-cli-fixes` (`d668d61`, `32684fa`)**.

### 7.1 Benchmark Bottlenecks & Bugs Mapped to Shipped Fixes

| Benchmark Finding (Observed in `cotx 0.1.0`) | Impact in Benchmark | Status | Where Fixed & Mechanism |
|---|---|---|---|
| **Serial single-ID `cotx get` (`Q15`: 25 serial calls)** | 47.6% of all agent CLI calls; `176.1 s` peak exam latency | **Shipped** (`v1.0.0`) | `de745db` & `1748583` (`bdf37e6`): `cotx get <id\|key> ...` accepts multiple IDs/keys in a single call; praxis directs rooms to read a step in one batch call |
| **`cotx help log` rejected (7/12 failures)** | 58.3% of all CLI errors | **Shipped** (`v1.0.0`) | `cbbaf76` (`bdf37e6`): `cotx help [command]` supports `-h`, `--help`, and single-subcommand help |
| **Redundant `cotx me` on fresh sessions (63 calls)** | 1 wasted round-trip + ~4 KB tokens on every fresh chat | **Shipped** (`v1.0.0` + branch) | `0df5967` & `fc5b1e9` (`v1.0.0`): `CLAUDE.template.md` skips `cotx me` when the start card is already present; `32684fa` (branch): removes remaining redundant `cotx me` mandate in `praxis/departments/orc/rule.json` (`ledger-first`) |
| **Filtered search ergonomics & Thai matching** | Broad scans across rooms | **Shipped** (`v1.0.0`) | `e8bf2ad` & `9c944c5` (`bdf37e6`): `find`/`ls` filter by `--kind`, `--room`, `--in`; Thai 3-char near-match search & title-first ranking |
| **`cotx find "" --kind <K>` rejected (2/12 failures)** | 16.7% of all CLI errors | **Shipped** (this branch) | `d668d61`: `cotx find ["<words>"]` allows omitting words when `--in`, `--kind`, or `--room` is given, returning matching rows newest-first |
| **Noise Ceremony (`W3-T8`: 38 calls / 183.5 s)** | 62.1 s avg on casual chitchat; `3.04M` noise tokens | **Shipped** (this branch) | `32684fa`: Updates `rule:lookup` & `rule:record` in `praxis/departments/core/rule.json` — direct factual lookups narrow with `cotx find` + batch `cotx get` without scanning unrelated rooms/flows; casual remarks skip lookup logs and unnecessary recording |
| **Hardcoded `room:SWL` in `SVC` praxis (2/12 failures)** | 16.7% of all CLI errors in `accounting-office` | **Shipped** (this branch) | `32684fa`: Removes hardcoded `SWL` / `software` references from `praxis/departments/service/rule.json` and `flow/{issue,owner,question}.json` (routes dynamically via `cotx ls projects` or `ORC`) |

> **Summary of fixes landed:** **11 of 12** observed CLI/praxis failures (`91.7%`) and **all 3 primary latency/ceremony bottlenecks** (`me` redundancy, serial `get`, and noise/lookup ceremony) are resolved as of `gcoderbh/cortex-latency-cli-fixes` (`32684fa`).

### 7.2 Remaining Roadmap for Non-Tech SME Readiness

1. **Hook-Level Short Confirmation Safety Net (`Stop` Hook / `cotx hook reply`):**
   - Add an optional lightweight hook that records a compact summary whenever an assistant presents numbered options (`1 / 2 / 3`), so `"เอาอันที่ 2 นะ"` resolves reliably even on smaller/cheaper LLMs or if a turn times out before `cotx log --kind decision` runs.
2. **Hide Internal Jargon Across All Owner-Facing Rooms:**
   - During the exam, `ACK`, `PRJ`, and `SVC` frequently exposed `Ledger #144`, internal file paths (`projects/project/work/siamflow-v2.md`), `ไม่มีตั๋วงานค้างในห้อง ACK`, and `rule:ask-owner` directly to the founder. Extend `rule:MAG/tell-owner` (*"no room names, no code, setting or command"*) to all owner-facing rooms by default, keeping audit `#ID` references concise or opt-in.
3. **Single Truth / Latest Decision Digest (`cotx decisions` or Live Digest View):**
   - Provide non-tech founders a single human-readable sheet of current effective company decisions (*Pro = 1,790 THB, Trial = 7d + card, Launch = 1 June, Q2 Budget = 180k, VIP SiamTech = 0 setup*) with click-through revision history (`1,500 → 1,990 → 1,790`).
4. **Post-Fix Re-Benchmark (`v1.0.0` + `gcoderbh/cortex-latency-cli-fixes`):**
   - Re-run the exact 36-turn + 20-exam SiamFlow protocol on the updated binary & praxis to verify that latency drops from `95–116 s/turn` toward `<20–30 s/turn` and CLI failure rate drops from `0.90%` to `0.0%` while maintaining `20/20 (100%)` recall and `0/20` stale truth.

### 7.3 Positioning Takeaway for Non-Tech Business Owners

Do **not** pitch *"append-only SQLite + FTS5 + session hooks"* to SME founders. Lead with the exact real-world failure exposed in `Q11`, `Q14`, `Q15`, and `Q18`:

> *"When you change your price, trial policy, or quarterly budget in one chat, standard per-project AI memory keeps quoting the old numbers in your sales, project, and accounting chats — a **55% stale-truth rate** in our controlled test. Cortex keeps every department assistant aligned on your latest decision automatically: **100% accuracy, zero outdated quotes, and zero 'remember this' prompts required**."*

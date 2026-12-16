# JOB #7 — Superteam Vietnam: "Bring Your Web2 Ideas Onchain" (1,000 – 5,000 USDC Bounty)

- **Nền tảng nộp bài:** https://earn.superteam.fun/listings (Tìm listing: **Superteam Vietnam — Bring Your Web2 Ideas Onchain**)
- **Giải thưởng:** Pool **1,000 – 5,000 USDC** (trả thẳng bằng USDC trên mạng Solana vào ví Phantom / Backpack / Solflare).
- **Trạng thái thành phẩm:** Đã hoàn thiện trọn bộ **Pitch Document chuẩn mẫu Superteam + Smart Contract Anchor/Rust (`programs/viet_escrow/src/lib.rs`) + Bản chạy thử nghiệm đối chiếu phí thực tế (`demo/escrow_simulator.py`)**.

---

## BẢN NỘP CHÍNH THỨC (COPY NỘI DUNG DƯỚI ĐÂY NỘP LÊN SUPERTEAM EARN)

### 1. Project Title
**VietEscrow — Trustless Cross-Border B2B & Freelance Milestone USDC Escrow on Solana**

### 2. The Web2 Problem & Operational Bottleneck in Vietnam
Vietnam has one of Asia's fastest-growing remote engineering, design, and outsourcing workforces (1.5M+ IT engineers, indie agencies, video editors, and freelancers serving clients in the US, EU, Singapore, and Australia). Today, cross-border B2B/freelance settlement runs on broken Web2 rails:
- **Punitive Take-Rates & FX Spreads:** Platforms like Upwork charge **10%–15%** platform fees plus withdrawal fees, while PayPal/Payoneer deduct **4.4% + 3.0%–3.5% USD→VND FX spread**, costing a Vietnamese freelancer **$124–$180 on every $1,000 milestone** (`12.4%–18%` total loss).
- **Settlement Delays & Arbitrary Account Freezes:** Cross-border payouts take **5–14 days** to clear and regularly suffer rolling 21-day holds or sudden account freezes with zero transparent recourse.
- **Zero Trust for Direct Deals:** When Vietnamese freelancers close clients directly via Telegram, X, Discord, or LinkedIn to avoid 15% marketplace taxes, neither side has trustless milestone protection—clients fear paying upfront, and freelancers fear delivering code/assets without payment.

### 3. Why Bring It Onchain on Solana?
Moving milestone escrow onto **Solana SPL-USDC** eliminates both the middleman tax and counterparty risk:
1. **Sub-Second, $0.00025 Finality:** Milestones lock and release in **400ms** for less than `$0.001` in network gas, making even **$25 micro-gigs** economically viable.
2. **Cryptographic Deliverable Proof (`SHA-256` Attestation):** Before releasing funds, the freelancer anchors the immutable `SHA-256` hash of the deliverable bundle (`submit_deliverable`) directly into the `EscrowState` PDA on Solana—creating an auditable, timestamped on-chain proof of delivery for IP transfer and dispute arbitration.
3. **95% Lower Fee (`0.5%` Protocol Fee vs `12.5%–18%` Web2 Loss):** On a **$1,000 USDC** contract, the Vietnamese freelancer keeps **$995.00 USDC** instead of **~$870.21** on Upwork (**+$124.79 net income per $1k earned**).

### 4. Onchain MVP Architecture (Included in Repo)
- **Anchor Program (`programs/viet_escrow/src/lib.rs`):**
  - `create_milestone_escrow(escrow_id, amount_usdc, deadline_ts, spec_sha256)`: Initializes PDA `["escrow", client, escrow_id]` and transfers client SPL-USDC into a PDA-owned token vault.
  - `submit_deliverable(deliverable_sha256)`: Freelancer commits cryptographic hash of completed milestone artifact on-chain (`Funded -> Submitted`).
  - `approve_and_release()`: Client signs single transaction releasing `99.5%` USDC directly to freelancer wallet and `0.5%` (`50 bps`) to protocol treasury (`Submitted -> Released`).
  - `open_dispute()`: Freezes vault into `Disputed` state for 2-of-3 arbiter resolution.
- **Benchmark & State-Machine Simulator (`demo/escrow_simulator.py`):**
  - Verifies end-to-end milestone state transitions, `SHA-256` deliverable proofs, and exact net-payout math against Upwork and PayPal rails.

### 5. Sustainable Revenue Model & Go-To-Market in Vietnam
- **Revenue Model:** `0.5%` (`50 bps`) settlement fee on released escrows + `1.0%` arbitration fee only on disputed escrows + optional yield-sharing or B2B invoice-factoring for verified repeat agencies.
- **Go-To-Market (Vietnam First):** Telegram Mini-App + Shareable `vietescrow.vn/pay/<id>` Solana Pay / Blink invoice links dropped directly into Vietnam's largest remote dev, MMO, design, and Web3 builder communities—zero client signup required beyond connecting a wallet or paying via USDC QR.

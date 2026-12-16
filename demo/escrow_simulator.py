"""
VietEscrow Onchain Protocol Simulator & Fee Savings Benchmark
Run: python escrow_simulator.py
"""
import hashlib
import json
import sys
import time
from dataclasses import dataclass, asdict

sys.stdout.reconfigure(encoding='utf-8')


@dataclass
class MilestoneEscrow:
    escrow_id: int
    client_pubkey: str
    freelancer_pubkey: str
    amount_usdc: float
    spec_sha256: str
    deliverable_sha256: str = ""
    status: str = "FUNDED"
    protocol_fee_bps: int = 50  # 0.5%

    def submit_work(self, artifact_bytes: bytes) -> str:
        if self.status != "FUNDED":
            raise ValueError(f"Cannot submit in state {self.status}")
        digest = hashlib.sha256(artifact_bytes).hexdigest()
        self.deliverable_sha256 = digest
        self.status = "SUBMITTED"
        return digest

    def approve_and_settle(self) -> dict:
        if self.status not in ("FUNDED", "SUBMITTED"):
            raise ValueError(f"Cannot release in state {self.status}")
        fee_usdc = round(self.amount_usdc * (self.protocol_fee_bps / 10_000), 4)
        solana_network_fee = 0.00025
        net_freelancer_usdc = round(self.amount_usdc - fee_usdc, 4)
        self.status = "RELEASED"

        # Compare against Web2 rails (Upwork 10% service fee + $0.99/withdrawal + 3.2% VND FX loss)
        upwork_net = round(self.amount_usdc * 0.90 * (1 - 0.032) - 0.99, 2)
        paypal_net = round((self.amount_usdc * (1 - 0.044) - 0.30) * (1 - 0.035), 2)

        return {
            "escrow_id": self.escrow_id,
            "status": self.status,
            "gross_usdc": self.amount_usdc,
            "viet_escrow_net_usdc": net_freelancer_usdc,
            "solana_tx_fee_usd": solana_network_fee,
            "settlement_time_sec": 0.4,
            "web2_upwork_net_usd_equiv": upwork_net,
            "web2_paypal_net_usd_equiv": paypal_net,
            "freelancer_saved_vs_upwork_usd": round(net_freelancer_usdc - upwork_net, 2),
            "freelancer_saved_vs_paypal_usd": round(net_freelancer_usdc - paypal_net, 2),
            "deliverable_proof_sha256": self.deliverable_sha256,
        }


def run_demo():
    spec_hash = hashlib.sha256(b"Landing Page + Solana Pay Checkout Spec v1").hexdigest()
    escrow = MilestoneEscrow(
        escrow_id=20261216,
        client_pubkey="7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU",
        freelancer_pubkey="9WzDXwBbmkg8ZTbNMqUxvQRAyrZzDsGYdLVL9zYtAWWM",
        amount_usdc=1000.0,
        spec_sha256=spec_hash,
    )
    escrow.submit_work(b"Compiled Next.js + Anchor Production Bundle v1.0.0")
    receipt = escrow.approve_and_settle()
    print("=== VietEscrow Solana USDC Settlement Receipt ===")
    print(json.dumps(receipt, indent=2, ensure_ascii=False))
    assert receipt["status"] == "RELEASED"
    assert receipt["viet_escrow_net_usdc"] == 995.0
    assert receipt["freelancer_saved_vs_upwork_usd"] > 120.0
    print("\n[OK] Self-test assertions passed 100%.")


if __name__ == "__main__":
    run_demo()

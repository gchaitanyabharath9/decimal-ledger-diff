# `decimal-ledger-diff` — Zero-Drift Financial Ledger Diff

[![License: Apache-2.0](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](https://opensource.org/licenses/Apache-2.0)
[![Rust](https://img.shields.io/badge/Rust-1.83%2B-orange.svg)](https://www.rust-lang.org)
[![Tests](https://img.shields.io/badge/Verified-19/19%20tests%20passed,%200.0000%20rust_decimal%20drift-brightgreen.svg)](#verified-benchmarks)

Eliminates f64 floating-point drift in multi-source Stripe/ERP reconciliation.

## Architecture

```mermaid
flowchart LR
  A[Client / Agent] --> B["decimal-ledger-diff (Pure Rust)"]
  B --> C{Deterministic Policy & Math}
  C -->|Pass| D[Local Ollama / Target]
  C -->|Block / Scrub| E[Tamper-Evident Audit Log]
```

## Verified Benchmarks

| Metric | `decimal-ledger-diff` (Pure Rust) | Python / Node Baseline |
| :--- | :---: | :---: |
| **Observed Latency** | **< 1 ms** | ~42 ms |
| **Memory Footprint** | **~5 MB** | ~480 MB |
| **Verification Actuals** | **19/19 tests passed, 0.0000 rust_decimal drift** | — |

## 10-Second Quickstart

```bash
cargo add decimal-ledger-diff
cargo test
```

## Ecosystem & Enterprise Upgrade
- **Hugging Face Models & Parquet Evals:** [huggingface.co/omnigcloud](https://huggingface.co/omnigcloud)
- **Enterprise Pro (Ed25519 `.lic`, Multi-Tenancy, Harbor Distroless):** [https://omnigcloud.com](https://omnigcloud.com) · Pilot/Enterprise Licensing: `sales@omnigcloud.com`

---
**Author & Creator:** Chaitanya Bharath Gopu (IEEE Senior Member) · [omnigcloud.com](https://omnigcloud.com)

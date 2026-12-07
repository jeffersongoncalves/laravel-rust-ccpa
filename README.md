![Laravel Rust CCPA](banners/laravel-rust-ccpa.png)

# Laravel Rust CCPA

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-ccpa?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-ccpa/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-ccpa/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-ccpa/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-ccpa?style=flat-square)](LICENSE.md)

CCPA/CPRA (California Consumer Privacy Act) core for [Laravel for Rust](https://laravel.com/rust): personal and sensitive personal information (Cal. Civ. Code §1798.140(v) and (ae)), the statutory categories of personal information ((v)(1)(A)-(K)) and whether a column is sold or shared, typed on each column, on top of the [laravel-rust-privacy](https://github.com/jeffersongoncalves/laravel-rust-privacy) engine (inventory, export, anonymization, retention, audit log, consent ledger, k-anonymity).

Rust port of [jeffersongoncalves/laravel-ccpa](https://github.com/jeffersongoncalves/laravel-ccpa).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.
>
> This crate gives you tooling. It does not make you compliant on its own.

## Installation

```toml
[dependencies]
laravel-rust-ccpa = { git = "https://github.com/jeffersongoncalves/laravel-rust-ccpa" }
```

Register `CcpaServiceProvider` instead of `PrivacyServiceProvider`: it is the same provider (models, purposes, the `privacy_*` migrations and `privacy:*` commands), keyed with `CCPA_HASH_KEY`.

```rust
use laravel_rust_ccpa::{CcpaField, CcpaServiceProvider, DataCategory, Field, ModelSpec, PiCategory, Strategy};

Application::configure()
    .with_providers(|providers| {
        providers.add(
            CcpaServiceProvider::new().model(
                ModelSpec::new("Customer", "customers")
                    .field(
                        Field::new("email")
                            .anonymize(Strategy::Hash)
                            .pi_category(PiCategory::Identifiers)
                            .purpose("billing")
                            .shared(),                       // cross-context behavioral advertising
                    )
                    .field(
                        Field::new("location")
                            .category(DataCategory::Sensitive)
                            .pi_category(PiCategory::Geolocation)
                            .sold(),
                    ),
            ),
        );
    })
```

| Env | Default | |
|---|---|---|
| `CCPA_HASH_KEY` | `PRIVACY_HASH_KEY`, then `APP_KEY` | Key of the `Hash` strategy's HMAC-SHA256 |

## Usage

The category, PI category, purpose and `sold`/`shared` flags land in the inventory (`privacy:inventory`, the starting point of your notice at collection); everything else is the engine's:

```rust
use laravel_rust_ccpa::privacy;

privacy::inventory();                              // one row per column, with category/pi_category/purpose/sold/shared
privacy::export("Customer", 1_i64).await?;         // right to know (§1798.110)
privacy::anonymize("Customer", 1_i64).await?;      // right to delete (§1798.105), tombstoned and audited

PiCategory::parse("internet_activity");            // Some(PiCategory::InternetActivity)
```

Categories: `Personal`, `Sensitive`. PI categories: `Identifiers`, `CustomerRecords`, `ProtectedClassifications`, `Commercial`, `Biometric`, `InternetActivity`, `Geolocation`, `Sensory`, `Professional`, `Education`, `Inferences`. Inventory details are strings (`"true"` for `sold`/`shared`).

Errors come back as `laravel::Result` (unknown model, missing record, no hash key, query errors).

Differences from the PHP package: columns are declared on a `ModelSpec` (no `#[PersonalData]` attribute or model trait), the anonymize strategies are the engine's `Strategy`, and the `Generalize` helpers and k-anonymity are `privacy::Quasi` / `privacy::k_anonymity`.

## Testing

```bash
cargo test
```

On Windows, run the database tests in Docker (`rust:1`); SQLite paths on `D:\` trip the test database.

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).

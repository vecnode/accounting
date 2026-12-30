# 💼 accounting

A private, local-first tax assistant for independent workers in Portugal.

[![License: AGPL-3.0-only](https://img.shields.io/badge/license-AGPL--3.0--only-3fb950.svg)](LICENSE)
[![Rust 1.95+](https://img.shields.io/badge/rust-1.95%2B-dea584.svg?logo=rust&logoColor=white)](#build-from-source)
[![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-4c8dff.svg)](#build-from-source)


`accounting` is a desktop application for people who work independently in Portugal
and issue *recibos verdes* (CIRS category B). It builds the calendar of the year's tax
obligations, calculates VAT, withholding and Social Security contributions from what
you invoice, reads invoice PDFs, and estimates how much you should set aside for IRS.

The interface and the tax rules are in European Portuguese, for the Portuguese
system. This README is in English.

It is not a certified accountant and it never files anything on your behalf.

## What it does

- **A calendar of obligations** — the deadlines for VAT, IRS and Social Security that
  apply to your declared situation, with what is due and what is already done.
- **Estimates from your invoices** — quarterly VAT reports, withholding, Social
  Security contributions and an IRS reserve, all computed from the invoices you record.
- **Invoice PDF import** — reads a *fatura-recibo* PDF and proposes the entry it finds;
  you confirm it before anything is recorded.
- **A local vault** — your profile, invoice ledger, completed obligations, archived
  documents and audit log live in one folder on this computer.
- **Scan** — the top-bar button re-reads the vault and indexes files placed by hand in
  `documents/`, recording their SHA-256 and reporting changed or missing files.

The rules of the Portuguese tax system come from a versioned rule pack shipped with the
application. Every figure is computed by the deterministic core; the window only shows
it.

## Your data

The vault is a plain folder on your computer. By default it is `~/.accounting`
(`%USERPROFILE%\.accounting` on Windows); it is created the first time the application
starts. You can point the application at another folder with:

```powershell
.\target\release\accounting.exe --vault "D:\accounting-vault"
# or
$env:ACCOUNTING_DATA_DIR = "D:\accounting-vault"
```

An existing vault from the previous name (`~/.vn-finance`) is moved to `~/.accounting`
on the first start when that is possible; if the folder cannot be renamed, the old
folder is opened where it is. No record is copied, rewritten or discarded by the move.
The old `VN_FINANCE_*` environment variables are still read as a fallback to the new
`ACCOUNTING_*` spellings.

If no writable folder can be found, or an existing vault refuses a write, the window
says so and changes nothing. This is also what happens when the program is launched
from a terminal that is only allowed to write inside a checkout. In that case run the
built executable from Explorer (or from a normal terminal), or pass `--vault` with a
folder that terminal can write to.
The application refuses to keep the vault inside its own repository unless
`ACCOUNTING_ALLOW_IN_REPO=1` is set explicitly for development; such a folder must stay
ignored by git.

The application contains **no network code**, no telemetry and no update check: it
cannot send your data anywhere. Records are append-only JSONL, files replaced atomically,
and the vault is never encrypted at rest — protect it with your operating-system
account, disk encryption and backups. See [`SECURITY.md`](SECURITY.md) for the threat
model and [`docs/PRIVACY-SECURITY.md`](docs/PRIVACY-SECURITY.md) for the full privacy
notes.

## Build from source

Rust 1.95 or newer is required; the toolchain file pins the version. The repository is
a Cargo workspace and the application is its default member:

```bash
cargo run --release              # build and open the window
cargo build --release            # build only -> target/release/accounting(.exe)
```

On Windows:

```powershell
cargo build --release
.\target\release\accounting.exe
```

The application also compiles for Linux and macOS from the same source; the release
workflow does not build binaries at the moment. See below.

### The local gate

Run the project's own checks before proposing a change:

```bash
cargo xtask ci        # formatting check, clippy (warnings denied), tests and audits
cargo xtask fmt-fix   # apply formatting
cargo xtask lint      # clippy over the whole workspace
cargo xtask test      # the test suite
cargo test --workspace
```

`cargo xtask ci` is the full local gate. It also audits the source tree for networking
APIs and `unsafe`, and the lockfile for crates that would add a socket.

## Continuous integration

GitHub Actions is deliberately minimal for now. The CI workflow compiles nothing: on
pull requests, pushes and manual runs it only zips the repository and uploads the zip
as a workflow artifact. The release workflow, on a `v*` tag, also uploads a source zip
to the release instead of building an executable. Run `cargo xtask ci` locally until
the build workflow is restored.

## Repository map

| Path | What lives there |
| --- | --- |
| `crates/core/` | Deterministic domain: money, dates, calendar, rule packs, estimates, flags, NIF, the PDF reader and the *fatura-recibo* parser |
| `crates/store/` | The vault: locations, atomic writes, append-only ledgers, documents, locking and the view model |
| `crates/ui/` | The window: theme, widgets, icons, the pages, the profile form and the receipt flow |
| `apps/accounting/` | The desktop binary |
| `assets/rules/pt/` | Versioned rule packs and the documents that support their citations |
| `assets/logo/` | The application mark and its rendered sizes |
| `docs/` | Domain reference, privacy and port notes, UI rules and the yearly rollover checklist |
| `xtask/` | The local gate (`cargo xtask ci`) and rule-pack helper commands |

Design and developer material lives in [`ARCHITECTURE.md`](ARCHITECTURE.md),
[`docs/`](docs/) and [`AGENTS.md`](AGENTS.md).

## Security and licence

- **AGPL-3.0-only**, Copyright © 2026 vecnode. [`LICENSE`](LICENSE) is the licence text
  and nothing else; [`NOTICE`](NOTICE) carries the copyright line and the "version 3 or
  later" notice. `accounting` is copyleft: you may run, study, change and share it, and
  a version you distribute or serve over a network must carry the source under the same
  licence.
- The "no network" promise is checked in two places: a source audit over the crates
  linked into the binary, and a lockfile audit for crates that would give it a socket.
  Both run in `cargo xtask ci`.
- [`SECURITY.md`](SECURITY.md) covers the threat model, what an attacker would have to
  do, what is deliberately left unprotected, and how to report a vulnerability
  privately.
- The shared foundation (`vn-core`, `vn-platform`, `vn-ui`, `vn-shell`) is pinned by tag
  at **vn-core v0.3.5**. The port record, including the table of what was removed, is in
  [`docs/PORT-NOTES.md`](docs/PORT-NOTES.md).
- [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md) is generated from `cargo metadata`.
  All crates are pure Rust: the one C dependency the earlier JavaScript version had
  (zlib, for PDF streams) was replaced by `miniz_oxide`.

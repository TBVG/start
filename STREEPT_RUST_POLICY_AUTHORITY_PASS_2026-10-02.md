# Streept Rust Policy Authority Pass — 2026-10-02

## Purpose

Harden the Rust-first navigation boundary after backend tests and Docker integration passed.

## Changes

- Rust live navigation decisions are now applied through `NavigationEngine.applyRustPolicy()`.
- Once a valid Rust decision arrives, TypeScript observation refreshes no longer overwrite Rust spatial intelligence, spatial guidance, or driver-facing policy.
- TypeScript policy remains available only as a resilience fallback while the Rust session is unavailable.
- Rust session startup is awaited by `step()` and `updateContext()` so the first live observation cannot race session creation.
- Added a frontend regression test proving Rust policy remains authoritative across local observation refreshes.
- Added a fallback test proving local policy resumes when Rust authority is explicitly disabled.

## Verification limitation

The current execution environment did not have frontend dependencies installed. `npm install --no-audit --no-fund` timed out, so a local frontend build/test result is not claimed here. The repository is packaged for GitHub Actions/Docker verification.

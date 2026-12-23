# SigmaOS-activemq

This repository is currently a minimal no_std component identity scaffold. Its library exposes a Component named SigmaOS-activemq.

## Overview

`SigmaOS-activemq` — This repository is currently a minimal no_std component identity scaffold. Its library exposes a Component named SigmaOS-activemq. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-activemq` provides messaging broker functionality used by Debian-track integration flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-activemq`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] activemq interoperates with Debian `activemq` messaging stack on trixie.

## Maintenance & R&D (Debian-like stability)

- Track Debian `activemq` stable releases and backport safe messaging semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every activemq command vs. Debian reference behavior, with exit-code fidelity notes.
- Regression watch: run activemq tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible messaging-fixture output for deterministic integration testing.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry

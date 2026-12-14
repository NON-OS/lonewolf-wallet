# Security policy

## Reporting a vulnerability

Report privately through GitHub: the **Security** tab of this repository, then **Report a
vulnerability**. Do not open a public issue for a vulnerability.

A useful report names the commit, the command, what happened and what should have happened. A
report that moves funds, leaks a key or a note, sends a request outside Tor or Nym, or makes
the wallet sign a call that was not asked for is treated first.

## Scope

In scope:

- this repository: the wallet, its checks, its network layer, its vault;
- the vendored wallet core under `vendor/`, which is reported here and fixed in
  NON-OS/microkernel;
- the pool contracts and the proof system, best reported at NON-OS/shielded-pool and
  NON-OS/STARKs.

Out of scope: a compromised machine, operating system or terminal; the anonymity of Tor or Nym
themselves; the privacy limits set out in [docs/privacy.md](docs/privacy.md).

## Status

No external audit firm has reviewed LØNEWOLF or the pool. The adversarial review of December
2026, its 23 findings and what was done about each, is in [docs/review.md](docs/review.md).
[docs/security.md](docs/security.md) gives the threat model and what each defence rests on.

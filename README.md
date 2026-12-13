# LØNEWOLF

**The NØNOS shielded pool from a terminal.** Deposit, pay privately and withdraw on Ethereum
mainnet. Every proof is made on your own machine, every request leaves through Tor, and nobody
stands between you and the chain.

```
lonewolf init                      a new wallet: 24 words, a backup check, a sealed vault
lonewolf deposit 0.1 eth           a public balance becomes a private note
lonewolf send 0.05 eth nox1...     a private payment inside the pool
lonewolf withdraw 0.05 eth 0x...   out of the pool, to any Ethereum account
lonewolf explore                   a block explorer for your own account and the pool
```

There is no server, relayer or operator, and no account to open anywhere. LØNEWOLF talks to
Ethereum nodes and to nothing else, and only through Tor.

- [Why it is different](#why-it-is-different)
- [The pool](#the-pool)
- [Tokens](#tokens)
- [Install](#install)
- [First private payment](#first-private-payment)
- [What LØNEWOLF guarantees](#what-lønewolf-guarantees)
- [What the chain sees](#what-the-chain-sees)
- [Measured](#measured)
- [Proved](#proved)
- [Status](#status)
- [Docs](#docs)

## Why it is different

Most private payment systems on Ethereum ask you to trust something: a setup ceremony whose
secret must have been destroyed, a team that can upgrade or pause the contract, a relayer that
sends your withdrawal, a server that builds your proof, or a security level that rests on a
conjecture. This system removes each of them.

| | A typical shielded pool | The NØNOS pool and LØNEWOLF |
|---|---|---|
| Proof system | pairing-based SNARK | transparent STARK, hashes only |
| Trusted setup | a ceremony; a leaked secret forges proofs | none |
| Security level | stated, often resting on a conjecture or a curve estimate | **141.4 bits, proven** from published bounds, arithmetic checked in Lean |
| Hash width | 256-bit, which caps any STARK near 128 bits | 280 bits, so the proof is not capped there |
| On chain | often a STARK wrapped in a SNARK, or a rollup | the STARK itself, verified on Ethereum in one transaction |
| Control | owner, upgrade or pause keys are common | no owner, admin, pause, upgrade, proxy or fee, in any contract |
| Withdrawal | often through a relayer | sent by your own settle account; no relayer, no operator |
| Note encryption | elliptic curves | X-Wing: ML-KEM-768 with X25519, post-quantum |
| Proving | sometimes a server | on your own CPU, 3.6 s on 4 threads |
| Network | your IP address reaches the node | Tor only, a circuit per node, no DNS lookup on your machine |
| Node trust | one node is believed | pool code and note tree checked against a second node |

The left column describes common designs, not any one project. Every number on the right is
measured or proved, with its command in [NON-OS/STARKs](https://github.com/NON-OS/STARKs) or below.

The same wallet core runs inside an operating system: NØNOS 0.9.4 ships it in its Shield screen,
byte for byte.

## The pool

| | |
|---|---|
| Address | `0x5a9f8258047e7A328A11B324f7B8f990FC6249DF` on Ethereum mainnet |
| Source | [NON-OS/shielded-pool](https://github.com/NON-OS/shielded-pool) at `41fa982`, tag `v1.0.0` ([the deployment](https://github.com/NON-OS/shielded-pool/blob/main/docs/mainnet.md)) |
| Runtime code keccak | `0x98dec5f49dbffff52139d9c22261f17bfa91c7b69c701896e317bb61d6098ead` |
| Proofs | transparent STARKs at the T2 set: 141.4 proven bits, checked in Lean, no trusted setup |
| Notes | sealed to X-Wing keys, a post-quantum hybrid |
| Control | no owner, admin, pause, upgrade, proxy or fee |
| Source verified | Etherscan 19 of 19, Sourcify 19 of 19 exact_match (Poseidon2 is raw bytecode, pinned by code hash) |

Before any command reaches the chain, LØNEWOLF holds the code at that address to the hash above.
`lonewolf status` shows the check and stops if it fails. The same pool is built into NØNOS 0.9.4:
the Shield screen of the NØNOS wallet runs the same wallet core, byte for byte
(`ci/vendor_check.sh`).

## Tokens

The pool takes ETH and **any ERC-20**, with no list and no one to approve a token. Each asset has
its own notes, so a payment hides among the notes of the same asset.

- **The unit of a token is fixed on first use.** The pool reads `decimals()` once and stores the
  step: an 18-decimal token counts in steps of 10^-9, USDC in steps of 0.001. The step never
  changes, whatever the token reports later, so a note is always worth what it was paid in.
- **A token that delivers less is refused.** A deposit must raise the balance of the pool by
  exactly the amount, so a fee-on-transfer or rebasing token cannot be credited more than it
  paid. Tokens that return no value from `transferFrom`, such as USDT, are accepted.
- **A payout that a token refuses is never lost.** It is credited to the receiver, who can claim
  it later.
- **A note holds less than 2^61 units.**

LØNEWOLF names three assets today: `eth`, `usdc` and `nox`. Naming any other token by its
address is upcoming; the pool takes it already.

## Install

From source, with the compiler `rust-toolchain.toml` names (Rust 1.98.1):

```bash
cargo install --locked --path .
```

Tor, for every command that reaches the chain:

| System | Tor |
|---|---|
| macOS | `brew install tor && brew services start tor` |
| Debian, Ubuntu | `sudo apt install tor` |
| Arch | `sudo pacman -S tor && sudo systemctl start tor` |
| Windows | Tor Browser open, then `--tor 127.0.0.1:9150` |
| Android | Termux: `pkg install tor && tor &` |

**Upcoming: the Nym mixnet.** `--nym` sends every request through a local Nym client in SOCKS5
mode (default `127.0.0.1:1080`, another port with `--nym=HOST:PORT`). The route is in the code
and fails closed, but it has not yet been tested against the live Nym network, and unlike Tor the
port is not yet checked to be Nym. Use Tor until it is.

Then run `lonewolf doctor`. It checks the vault and its file rights, the words, the route, the
nodes and the pool code, line by line.

## First private payment

```
lonewolf init                       make the wallet; write the 24 words on paper
lonewolf address                    the ethereum and settle accounts, and your nox1 address
lonewolf deposit 0.1 eth            from the ethereum account into the queue of the pool
lonewolf insert                     the queued note enters the tree
lonewolf send 0.05 eth nox1...      a private payment
lonewolf withdraw 0.04 eth 0x...    out of the pool, to a fresh account
```

The ethereum account only deposits. The settle account pays the gas of every pool transfer, so
the chain never shows the depositing account sending or withdrawing; fund it from a source that
never touched the other.

```mermaid
%%{init: {'theme':'neutral'}}%%
flowchart TB
    W["24 words<br/>made on this machine"]
    W --> E["ethereum account<br/>m/44'/60'/0'/0/0"]
    W --> S["settle account<br/>m/44'/60'/0'/0/1"]
    W --> N["nox1 address<br/>X-Wing keys"]
    E -->|"deposit, public"| Q["queue of the pool"]
    Q -->|"insert"| T["note tree"]
    T -->|"send, private"| T
    T -->|"withdraw, public"| F["a fresh Ethereum account"]
    S -.->|"pays the gas of insert, send, withdraw"| T
    N -.->|"receives private payments"| T
```

The full walk-through, with what each step shows and costs, is in
[docs/guide.md](docs/guide.md).

## What LØNEWOLF guarantees

- **Your words were never anywhere else.** `init` draws them from this machine, shows them once,
  wipes them from the screen and its scrollback, and asks four back. No words or keys are
  imported; `init --restore` takes back only words LØNEWOLF made, which carry a 12-bit tag.
- **A stolen vault file stays closed.** Argon2id at 256 MiB and 3 passes, from a password of 12
  characters or more, then XChaCha20-Poly1305 with the cost, the salt and the account bound as
  associated data. Mode 600 in a folder of mode 700, synced, then linked into place: an
  existing vault is never replaced.
- **Nothing leaves outside Tor.** No clear net mode exists, and no flag makes one.
  LØNEWOLF checks that the Tor port really is Tor, gives every node a circuit of its own, and
  lets names resolve at the exit: the program does no DNS lookup of its own. With Tor not
  running, nothing is sent.
- **The node cannot fake the pool.** The note tree must give the root the contract stores for the
  same count, read from two nodes; the pool code must match its hash; the unit of an asset must
  match the contract; a block past what the clock allows is refused.
- **Nothing is signed blind.** Every call is built, read back against what you asked for, and
  shown with the most it can cost. A call that differs in any byte that matters is refused, and
  nothing is signed until you type `sign`.
- **The process keeps its secrets.** On Linux and macOS the core file limit is zero; on Linux the
  process is not dumpable: no core file, no `ptrace`, no reading of its `/proc` files.

Every command that touches the chain passes the same gates, in this order. A gate that fails
stops the run: nothing is sent and nothing is signed.

```mermaid
%%{init: {'theme':'neutral'}}%%
flowchart TB
    C["a command"] --> R["route: Tor, checked to be Tor"]
    R --> H["pool code hash, equal at two nodes"]
    H --> T["note tree gives the root the pool stores, at two nodes"]
    T --> P["proof made on this CPU"]
    P --> B["call read back against the request"]
    B --> V["review, then you type sign"]
    V --> L["sent to a private relay"]
```

The threat model, the assumptions and what lies out of reach are in
[docs/security.md](docs/security.md).

## What the chain sees

| Step | Public | Hidden |
|---|---|---|
| Deposit | sender, asset, amount | who owns the note it becomes |
| Private payment | that a transfer happened, and its asset | who paid, who was paid, how much |
| Withdrawal | recipient, asset, amount | which deposit it came from |
| Every request | a Tor exit | your IP address |

One private payment, end to end:

```mermaid
%%{init: {'theme':'neutral'}}%%
sequenceDiagram
    participant Y as You
    participant L as LØNEWOLF
    participant O as Tor
    participant N as Nodes A and B
    participant P as Pool on mainnet
    Y->>L: send 0.05 eth nox1...
    L->>O: reads, one circuit per node
    O->>N: logs, root, code hash
    N-->>L: answers, held against each other
    L->>L: prove the transfer on this CPU
    L->>Y: review card, most it can cost
    Y->>L: sign
    L->>O: signed settle, to a private relay
    O->>P: settle(record, proof)
    P->>P: verify the STARK, spend two notes, add three
    P-->>Y: the chain shows a transfer and its asset, nothing more
```

Your privacy is the other users of the pool. Wait between a deposit and a withdrawal, use round
amounts, withdraw to a fresh account. `lonewolf guide` holds the privacy guide offline;
[docs/privacy.md](docs/privacy.md) gives the same guide with the reasons.

## Measured

`ci/fork_e2e.py` on a local anvil fork of Ethereum mainnet, against the deployed pool, on a
4-core Intel Xeon at 2.10 GHz: two wallets, a deposit, an insert, a private payment between them
and two withdrawals, every balance checked to the wei.

| Step | Gas |
|---|---:|
| `deposit 0.01 eth` | 120,850 |
| `insert` | 3,419,798 |
| `send 0.004 eth nox1...` | 3,392,801 |
| `withdraw 0.004 eth 0x...` | 3,424,392 |
| `withdraw 0.006 eth` | 3,375,543 |

```mermaid
%%{init: {'theme':'neutral', 'themeVariables': {'xyChart': {'plotColorPalette': '#555555'}}}}%%
xychart-beta
    title "Gas per step, millions, mainnet fork"
    x-axis ["deposit", "insert", "send", "withdraw", "withdraw again"]
    y-axis "million gas" 0 --> 4
    bar [0.12, 3.42, 3.39, 3.42, 3.38]
```

A deposit is a plain call. Every pool transfer carries one STARK proof of 70,116 bytes, verified
on chain in the same transaction, so insert, send and withdraw cost about the same.

At a fee of 1 gwei a pool transfer costs about 0.0034 ETH.

## Proved

| What | Where | How |
|---|---|---|
| An amount the pool takes is exactly the amount typed | `formal/Lonewolf/Amount.lean` | Lean 4 |
| A shown balance never rounds up | `formal/Lonewolf/Amount.lean` | Lean 4 |
| No signed max fee exceeds the cap, and it covers the block | `formal/Lonewolf/Gas.lean` | Lean 4 |
| The "at most" of a review bounds what any block can charge | `formal/Lonewolf/Gas.lean` | Lean 4 |
| The backup check picks each of the 24 places equally | `formal/Lonewolf/Words.lean` | Lean 4 |
| Making tagged words fails with chance below 2^-350 | `formal/Lonewolf/Words.lean` | Lean 4 |
| Block dates are right for every day of 1970 to 2105 | `formal/Lonewolf/Time.lean` | Lean 4 |
| Signed transactions are byte for byte what Foundry signs | `src/tx/sign_test.rs` | test |
| The wallet core is the one NØNOS ships | `ci/vendor_check.sh` | byte compare |

`ci/lean_axioms.sh` builds the proofs and lists the axioms each theorem rests on: no `sorry`, no
native code. The proofs of the pool, its circuit and its STARK are in
[NON-OS/STARKs](https://github.com/NON-OS/STARKs) and
[NON-OS/shielded-pool](https://github.com/NON-OS/shielded-pool).

## Status

- **Pre-audit.** Neither the pool nor LØNEWOLF has had an external audit. Start with amounts you
  can afford to lose.
- **One step of the soundness bound** (DEEP with δ, NON-OS/STARKs docs/03 section 3.4) has no
  outside review yet.
- **Platforms.** Built and tested on every push: Linux x86_64 and aarch64, macOS on Apple silicon
  and Intel, Windows x86_64. Android aarch64, for Termux, is built on every push.

## Docs

- [Guide](docs/guide.md): install, the first wallet, deposit, insert, send, withdraw, explore,
  and every option.
- [Security](docs/security.md): the threat model, what each layer defends, what it assumes.
- [Privacy](docs/privacy.md): what the chain sees and how to keep the rest apart.
- [Verify](docs/verify.md): check the pool on chain, the build, the vendored core and the proofs
  yourself.
- [SECURITY.md](SECURITY.md): how to report a vulnerability.

The screen is drawn in black and white. `--no-color` or `NO_COLOR` turns colour off,
`LONEWOLF_STILL=1` turns motion off, and `--json` prints one JSON document and nothing else.

AGPL-3.0-or-later. Part of [NØNOS](https://github.com/NON-OS). The wolf of the mark is "Wolf
head" by Lorc, [game-icons.net](https://game-icons.net), under CC BY 3.0; see `art/README.md`.

# LØNEWOLF

![LØNEWOLF at start: the wolf, the NØNOS shielded pool, no owner, no relayer, no trusted setup](docs/media/splash.png)

**The NØNOS shielded pool from a terminal.** Deposit, pay privately and withdraw on Ethereum
mainnet. Every proof is made on your own machine, every request leaves through Tor, and nobody
stands between you and the chain.

```
lonewolf init                      a new wallet: 24 words, a backup check, a sealed vault
lonewolf deposit 0.1 eth           a public balance becomes a private note
lonewolf send 0.05 eth nox1...     a private payment inside the pool
lonewolf notes                     each note and the nullifier that spends it, to watch on chain
lonewolf withdraw 0.05 eth 0x...   out of the pool, to any Ethereum account
lonewolf explore                   a block explorer for your own account and the pool
```

There is no server, relayer or operator, and no account to open anywhere. LØNEWOLF talks to
Ethereum nodes and to nothing else, and only through Tor.

- [Why it is different](#why-it-is-different)
- [On mainnet](#on-mainnet)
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
- [Banners](#banners)

## Why it is different

Most private payment systems on Ethereum ask you to trust something: a setup ceremony whose
secret must have been destroyed, a team that can upgrade or pause the contract, a relayer that
sends your withdrawal, a server that builds your proof, or a security level that rests on a
conjecture. This system removes each of them. It does not hide everything: the account that
sends a transfer is public, and the crowd a note hides in is small today
([What the chain sees](#what-the-chain-sees)).

| | A typical shielded pool | The NØNOS pool and LØNEWOLF |
|---|---|---|
| Proof system | pairing-based SNARK | transparent STARK, hashes only |
| Trusted setup | a ceremony; a leaked secret forges proofs | none |
| Security level | stated, often resting on a conjecture or a curve estimate | **141.4 bits of soundness** from published bounds, arithmetic checked in Lean |
| Hash width | 256-bit, which caps any STARK near 128 bits | 280 bits, so the proof is not capped there |
| On chain | often a STARK wrapped in a SNARK, or a rollup | the STARK itself, verified on Ethereum in one transaction |
| Control | owner, upgrade or pause keys are common | no owner, admin, pause, upgrade, proxy or fee, in any contract |
| Withdrawal | often through a relayer | sent by your own settle account, which sends every transfer of the wallet and so links them; no relayer, no operator |
| Note encryption | elliptic curves | X-Wing: ML-KEM-768 with X25519, post-quantum |
| Proving | sometimes a server | on your own CPU, 3.6 s on 4 threads |
| Network | your IP address reaches the node | Tor only, a circuit per node, no DNS lookup on your machine |
| Node trust | one node is believed | pool code and note tree checked against a second node; a node still sees which accounts it is asked about |

The left column describes common designs, not any one project. Every number on the right is
measured or proved, with its command in [NON-OS/STARKs](https://github.com/NON-OS/STARKs) or below.

The same wallet core runs inside an operating system: NØNOS 0.9.4 ships it in its Shield screen,
byte for byte.

## On mainnet

On 14 December 2026 LØNEWOLF ran one full cycle on Ethereum mainnet, over Tor, typed in a
terminal and filmed in one take: a new wallet for Bob, then Alice deposits ETH and NOX, inserts,
pays Bob privately, and Bob withdraws to a fresh account. Eight transactions, every one status 1,
in 18 minutes from the first deposit to the last withdrawal.

The film, 4 min 56 s with the run sped up where it waits for a block:
[LONEWOLF-mainnet-film.mp4](https://github.com/NON-OS/lonewolf-wallet/releases/download/v1.1.0/LONEWOLF-mainnet-film.mp4).
The whole take: [LONEWOLF-mainnet-run-4K.mp4](https://github.com/NON-OS/lonewolf-wallet/releases/download/v1.1.0/LONEWOLF-mainnet-run-4K.mp4)
(3840x2160, 22 min 53 s), attached to the `v1.1.0` release. The FAIL lines of reads that
a public node refused to a Tor exit (HTTP 403, and the check that then had one node to ask) are
erased from its frames, and the commands typed again after them stay; nothing else is changed.

| Step | Block | Gas | Fee, ETH | |
|---|---:|---:|---:|---|
| deposit 0.005 ETH | 26,628,473 | 120,838 | 0.000011 | [tx](https://etherscan.io/tx/0xfd2291f92115f5071f562f8885008367849b3cb9c5c23bdd9979ad9827d27ea4) |
| NOX approve | 26,628,485 | 51,080 | 0.000005 | [tx](https://etherscan.io/tx/0xfdff9abc467d06b4c9b5812195a9ecf0f603adc9be92656b510f746ce744799d) |
| deposit 1,000 NOX | 26,628,488 | 194,456 | 0.000016 | [tx](https://etherscan.io/tx/0x7df21e899785c0a8662945a96920c0e2aa6aa785395c98138ef69e492e406e9d) |
| insert | 26,628,497 | 3,562,686 | 0.000295 | [tx](https://etherscan.io/tx/0xaabc4c1997f8f13ac348e90bad838bfbad1511d118bafc4358493209ed7aa7a1) |
| private payment, 0.003 ETH | 26,628,514 | 3,523,373 | 0.000280 | [tx](https://etherscan.io/tx/0xb4c6bf4dcfecfc178f38b7430568b2f24a036f65465c06f5421a6a41c2acd4b4) |
| private payment, 400 NOX | 26,628,528 | 3,555,193 | 0.000401 | [tx](https://etherscan.io/tx/0x7a56559630343ca2e822da4dccad402ed20ff55e24e285ac83de71868ea95612) |
| withdraw 0.002 ETH | 26,628,556 | 3,599,631 | 0.000312 | [tx](https://etherscan.io/tx/0xf6d3eff944b3b3f7608fbb61d4432ffb29d25ecaf26396c6e39f02df3ba15c2c) |
| withdraw 150 NOX | 26,628,562 | 3,577,285 | 0.000300 | [tx](https://etherscan.io/tx/0xdab336ed55ac4d7132a7da9785e5b5569e049d46ec5dce6c03b0d4f3a942cbb0) |

Total fees: 0.00162 ETH. The fresh account received exactly 0.002 ETH and 150 NOX. Gas and fees
are read back from the eight receipts. The screens below are from that run; only the 24 words
of the new wallet and the home folder are masked.

`lonewolf doctor` checks the installation from the vault to the pool, line by line, and
`lonewolf status` reads the pool and its code over Tor.

![lonewolf doctor and status: vault, rights, words, Tor route and exit, nodes at head block 26628464 and the pool code passed; the pool 0xaFd32F7b, its code checked, no stake and no admin](docs/media/doctor.png)

Every call is shown before it is signed, with the most it can cost. Nothing is signed until you
type `sign`.

![The review of the deposit of 0.005 ETH: from, to, data, gas, fee per gas, likely and highest fee; then signed, sent and landed in block 26628473 with 120,838 gas](docs/media/deposit.png)

A deposit waits in the queue until a transfer inserts it. The insert carries its own proof.

![The insert: a proof of 70,431 bytes verified here before it is sent, 74,916 bytes of data, landed in block 26628497 with 3,562,686 gas](docs/media/insert.png)

A private payment: the proof is made on this machine and verified here before it is sent.

![The private payment of 0.003 ETH to a nox1 address: a proof of 69,661 bytes, landed in block 26628514 with 3,523,373 gas](docs/media/send.png)

What the chain shows of that payment: a transfer, its fee, and nothing of who or how much.

![lonewolf explore tx 0xb4c6bf4d: succeeded in block 26628514, sent to the NØNOS shielded pool, value 0, event private transfer 1, who and how much stay hidden](docs/media/explore.png)

The receiving wallet, read to block 26628545: what it holds in the open and in the pool.

![The balance of the receiving wallet: 0.003 ETH and 400 NOX private and spendable, one note each](docs/media/balance.png)

It withdraws to a fresh account, from proof to block.

![The withdrawal of 0.002 ETH to the fresh account 0x61e25026: a proof of 71,096 bytes, landed in block 26628556 with 3,599,631 gas](docs/media/withdraw.png)

The paying wallet at the end, read to block 26628562.

![The balance of the paying wallet: 0.002 ETH and 600 NOX private and spendable](docs/media/after.png)

## The pool

| | |
|---|---|
| Address | `0xaFd32F7b0E40844257853473602F8Cb6570E21E2` on Ethereum mainnet |
| Source | [NON-OS/shielded-pool](https://github.com/NON-OS/shielded-pool) at `714ac3c` ([the deployment](https://github.com/NON-OS/shielded-pool/blob/main/docs/mainnet.md)) |
| Runtime code keccak | `0xc02f623fcf36bf36df1e2dc010e27ac8605bbe9242e35564816f2f90d49a4480` |
| Proofs | transparent STARKs at the T2 set: 141.4 bits of soundness, arithmetic checked in Lean, no trusted setup |
| Notes | sealed to X-Wing keys, a post-quantum hybrid |
| Control | no owner, admin, pause, upgrade, proxy or fee |
| Source verified | Etherscan 19 of 19, Sourcify 19 of 19 (entry and ShieldedPool match but for the metadata section); Poseidon2 is raw bytecode, pinned by code hash |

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

From the signed tag, with the compiler `rust-toolchain.toml` names (Rust 1.98.1):

```bash
git clone https://github.com/NON-OS/lonewolf-wallet && cd lonewolf-wallet
ssh-keygen -lf allowed_signers
git -c gpg.ssh.allowedSignersFile=allowed_signers verify-tag v1.1.0
git rev-parse 'v1.1.0^{}'
git checkout v1.1.0
cargo install --locked --path .
```

`allowed_signers` holds the release key, fingerprint
`SHA256:s7gVWa+ML5+3sX1HPrdcfvTsQEiIDmADjeRYdBp/4yA`; check that fingerprint against one from
another place. `verify-tag` must print `Good "git" signature for ekisanon@proton.me`, and
`git rev-parse` must print the commit published for the release in
[docs/verify.md](docs/verify.md#0-the-source-you-build). `v1.0.0` is for the pool before this one; use
`v1.1.0` or later.
[docs/verify.md](docs/verify.md) has the rest.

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
lonewolf insert                     the oldest queued notes enter the tree
lonewolf send 0.05 eth nox1...      a private payment
lonewolf withdraw 0.04 eth 0x...    out of the pool, to a fresh account you name
```

The ethereum account only deposits. The settle account sends every pool transfer and pays its
gas, so the chain never shows the depositing account sending or withdrawing; fund it from a
source that never touched the other. Every insert, payment and withdrawal of the wallet comes
from that one settle account, so they are linked to each other in public, and a payee sees it.
Never type the 24 words into another wallet: the two accounts sit at common paths, and another
wallet would ask a node about both together.

A withdrawal to a contract that refuses 2,300 gas of ETH waits in the pool as a credit;
`lonewolf claim 0x... eth` pays it out.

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
    S -.->|"sends insert, send, withdraw, and pays their gas"| T
    N -.->|"receives private payments"| T
```

The full walk-through, with what each step shows and costs, is in
[docs/guide.md](docs/guide.md).

## What LØNEWOLF guarantees

- **Your words were never anywhere else.** `init` draws them from this machine, shows them once,
  wipes them from the screen and its scrollback, and asks eight back. No words or keys are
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
| Insert | the settle account that sent it, which queued notes entered | who owns those notes |
| Private payment | the settle account that sent it, that a transfer happened, its asset | who was paid, how much |
| Withdrawal | the settle account that sent it, recipient, asset, amount | which deposit it came from |
| Every request | a Tor exit; the node also sees which accounts are asked about | your IP address |

The pool hides amounts and receivers inside it, not the sender of a transfer. All transfers of
one wallet come from its settle account and are linked to each other, and the payee of a
private payment sees the settle account of the payer. If you insert a note soon after paying
it, the chain links the payment to its sender: the wallet inserts the oldest waiting notes,
whoever they belong to, so let other transfers insert yours, or wait. Anyone who knows a nox1
address can pay it a small note, and that note is public in the queue.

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
    P-->>Y: the chain shows the settle account, a transfer and its asset
```

Your privacy is the other users of the pool, and today they are few: the pool on mainnet has
seen one public run, the filmed cycle above. Wait between a deposit and a withdrawal, use round amounts, withdraw
to a fresh account. `lonewolf guide` holds the privacy guide offline;
[docs/privacy.md](docs/privacy.md) gives the same guide with the reasons.

## Measured

On mainnet, from the eight receipts above:

| Step | Gas |
|---|---:|
| deposit, ETH | 120,838 |
| deposit, a token (after its approve, 51,080) | 194,456 |
| insert | 3,562,686 |
| private payment | 3,523,373 to 3,555,193 |
| withdrawal | 3,577,285 to 3,599,631 |

```mermaid
%%{init: {'theme':'neutral', 'themeVariables': {'xyChart': {'plotColorPalette': '#555555'}}}}%%
xychart-beta
    title "Gas per step, millions, Ethereum mainnet"
    x-axis ["deposit ETH", "deposit NOX", "insert", "send ETH", "send NOX", "withdraw ETH", "withdraw NOX"]
    y-axis "million gas" 0 --> 4
    bar [0.12, 0.19, 3.56, 3.52, 3.56, 3.60, 3.58]
```

A deposit is a plain call. Every pool transfer carries one STARK proof, 69,626 to 71,096 bytes
in these five as the wallet printed them, and 74,052 to 75,524 bytes of calldata in all,
verified on chain in the same transaction, so insert, send and withdraw cost
about the same: at a fee of 1 gwei, about 0.0036 ETH.

`ci/fork_e2e.py` runs the same cycle on a local anvil fork of mainnet against the deployed pool,
with two wallets and every balance checked to the wei ([docs/verify.md](docs/verify.md)).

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
| The wallet core is the one NØNOS ships | `ci/vendor_check.sh` | git tree compare |

`ci/lean_axioms.sh` builds the proofs and lists the axioms each theorem rests on: no `sorry`, no
native code. The proofs of the pool, its circuit and its STARK are in
[NON-OS/STARKs](https://github.com/NON-OS/STARKs) and
[NON-OS/shielded-pool](https://github.com/NON-OS/shielded-pool).

## Status

- **Reviewed, not audited by a firm.** The proof system, the pool and LØNEWOLF had an
  adversarial review in December 2026: 23 findings, each fixed or stated, none that let anyone
  take funds from the live pool. See [docs/review.md](docs/review.md). No external audit firm
  has reviewed them. Start with amounts you can afford to lose.
- **Take it if you can.** The pool holds a note of 8,000,000 NOX for whoever breaks the pool
  or its proof: [the 8,000,000 NOX challenge](https://github.com/NON-OS/shielded-pool/blob/main/CHALLENGE.md).
- **Tokens.** A note is worth what its token contract lets the pool move. USDC can be frozen by
  its issuer. NOX cannot: its upgrades, roles and pause are ended for good on chain. ETH carries
  no such risk.
- **A small crowd.** The pool on mainnet has seen one public run, the filmed cycle. Until many people use it,
  a deposit and a withdrawal are easy to pair.
- **Platforms.** Built and tested on every push and pull request: Linux x86_64 and aarch64, macOS on Apple silicon
  and Intel, Windows x86_64. Android aarch64, for Termux, is built on every push and pull
  request. `ci/release_build.sh` builds a binary that holds no path of the machine it was built
  on and writes its SHA256SUMS; the `release` job of CI builds it twice, in two folders with two
  homes, and requires the same SHA-256.

## Docs

- [Black paper](docs/LONEWOLF-blackpaper.pdf): LØNEWOLF in nineteen pages: the design, the threat model, a guide,
  the mainnet pool, its first cycle with the screens of the run, and its sources.
- [Guide](docs/guide.md): install, the first wallet, deposit, insert, send, withdraw, explore,
  and every option.
- [Security](docs/security.md): the threat model, what each layer defends, what it assumes.
- [Privacy](docs/privacy.md): what the chain sees and how to keep the rest apart.
- [Verify](docs/verify.md): check the pool on chain, the build, the vendored core and the proofs
  yourself.
- [SECURITY.md](SECURITY.md): how to report a vulnerability.

The screen is drawn in black and white. `--no-color` or `NO_COLOR` turns colour off,
`LONEWOLF_STILL=1` turns motion off, and `--json` prints one JSON document on stdout.

## Banners

Drawn for the launch, in black and cyan; every number on them comes from this repository,
[NON-OS/STARKs](https://github.com/NON-OS/STARKs) or
[NON-OS/shielded-pool](https://github.com/NON-OS/shielded-pool).

| | |
|---|---|
| ![Private payments on Ethereum, proved by hashes alone](docs/media/banners/00-hook.jpg) | ![Every payment on Ethereum is public](docs/media/banners/01-public.jpg) |
| ![What the chain sees](docs/media/banners/02-chain-sees.jpg) | ![No owner](docs/media/banners/03-no-owner.jpg) |
| ![141.4 bits of soundness](docs/media/banners/04-bits.jpg) | ![Every forgery refused](docs/media/banners/05-forgeries.jpg) |
| ![What it costs](docs/media/banners/06-cost.jpg) | ![Check it yourself](docs/media/banners/07-verify.jpg) |
| ![Break it](docs/media/banners/08-break-it.jpg) | |

AGPL-3.0-or-later. Part of [NØNOS](https://github.com/NON-OS). The wolf of the mark is "Wolf
head" by Lorc, [game-icons.net](https://game-icons.net), under CC BY 3.0; see `art/README.md`.

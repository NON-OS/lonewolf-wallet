# Security

What LØNEWOLF defends against, how, and what it rests on. Each defence names the file that
holds it.

## Threat model

| Adversary | Can | LØNEWOLF answer |
|---|---|---|
| An Ethereum node | lie about state, hide or invent logs, link requests to an IP address | two nodes for the tree root, the pool logs and the pool code; Tor for every request; a circuit per node |
| The network | watch traffic, run a fake proxy, poison DNS | Tor only; the Tor port checked to be Tor; no DNS lookup on this machine |
| A thief of the vault file | try passwords offline | Argon2id at 256 MiB and 3 passes; a vault naming less than 64 MiB or 3 passes is refused |
| Another program as the same user | read memory or a core dump | no core file; on Linux not dumpable, so no `ptrace` and no `/proc` reading |
| A wrong or tampered call | pay the wrong account or more than asked | every call read back against the request, reviewed, then signed only on `sign` |
| A chain observer | read deposits, withdrawals and gas payers; link every transfer of one settle account | the pool hides amounts and payees; two accounts keep deposits apart from transfers; the settle account is public (see [privacy.md](privacy.md)) |
| A hostile terminal string | inject escape sequences through chain data | outside text is cleaned before it reaches the screen |

## Keys

- **Origin.** The 24 words come from the randomness of this machine (`src/keys/words.rs`). They
  carry a 12-bit tag: the first 12 bits of HMAC-SHA512 under a fixed key are fixed, so a restore
  refuses a phrase from another wallet, which passes the tag with chance 1 in 4,096. Drawing
  tagged words fails with chance below 2^-350 (`formal/Lonewolf/Words.lean`).
- **Derivation.** Two secp256k1 accounts, `m/44'/60'/0'/0/0` (ethereum, deposits only) and
  `m/44'/60'/0'/0/1` (settle, every pool transfer), and the X-Wing keys of the notes, a hybrid of
  ML-KEM-768 and X25519. These are common paths: another wallet given the words would find
  both accounts and ask one node about them together. Never type the words into another wallet.
- **At rest.** `src/keys/vault.rs` and `src/keys/seal.rs`: Argon2id (256 MiB, 3 passes) from a
  password of 12 characters or more, XChaCha20-Poly1305 with the cost, the salt and the account
  as associated data. A vault naming more than 4 GiB or 64 passes is refused too, so a file
  cannot hang the machine that opens it. Written to a new file of mode 600 in a folder of mode
  700, synced, then linked into place; a hard link never replaces a file, so an existing vault
  is never overwritten.
- **In memory.** Secrets live in zeroing wrappers (`zeroize`) and are dropped after use.

## Network

`src/net/route.rs`, `src/net/probe.rs`, `src/net/agent.rs`:

- Every request goes through Tor (SOCKS5, default 127.0.0.1:9050). Without it, nothing is sent;
  no option sends in the clear. `--nym`, upcoming, sends through a local Nym client instead; it
  fails closed, but it is not yet tested against the live Nym network and its port is not yet
  checked to be Nym.
- The Tor port is asked an extension of SOCKS that only Tor answers, so an SSH tunnel or another
  proxy is never taken for Tor. `lonewolf doctor` asks check.torproject.org, through Tor, whether
  requests leave by a Tor exit.
- Each node gets its own circuit, so two nodes cannot join requests by their exit.
- Hostnames resolve at the exit. The program has no DNS lookup of its own and refuses one rather
  than ask the local resolver.
- A node sees which accounts it is asked about. The ethereum account and the settle account are
  asked about on separate circuits, and the whole waiting queue of the pool is read, not only
  the notes of this wallet.
- Reads go to the public nodes in `src/net/hosts.rs`, today `ethereum-rpc.publicnode.com` and
  `rpc.mevblocker.io`, the two that answered every read over four fresh Tor circuits in a test
  of nineteen. A public node is many servers behind one name, and one a block behind may refuse a
  block it does not hold yet; a refused read is asked again after 0.5, 1, 2 and 4 seconds before
  the refusal stops the command (`src/net/patient.rs`).
- `--rpc` sends every read to one node of yours; a node on this machine is asked directly.
- Transactions go to a private relay (Flashbots Protect, then MEV Blocker), not the public
  mempool, with `--rpc` too.

## Chain data

- **Pool code.** Before any command reaches the chain, the code at the pool address is hashed and
  held to `CODEHASH` in `src/pool/mod.rs`, at one node and at a second (`src/cmd/status.rs`). A
  mismatch stops the run with nothing done.
- **Note tree.** The tree LØNEWOLF builds from the logs must give the root the pool stores for the
  same count, read from two nodes (`src/pool/anchor.rs`). A node that hides or invents a note is
  refused. The root, the count and the oldest 64 waiting payments are read in one `eth_call`
  of Multicall3 per node, at one block, and every word is held to what the wallet built.
- **Logs.** A node can rewrite what the root, count and queue do not cover: a nullifier or a
  sealed note in a transfer, or a payment past the 64 checked. So every page of pool logs the
  wallet reads is asked of a second node too, the same pages for every wallet, and a Keccak-256
  digest of the logs in chain order must match (`src/net/agree.rs`); the counts of transfers
  and payments must match as well. A second node a block or two behind is waited for, up to
  half a minute: a page is asked of it again once its head holds the last block of the page, a
  count once more after each wait. A difference that remains stops the read before anything is
  shown or signed.
- **Units.** The unit of an asset must match the rule of the pool (`src/pool/unit.rs`).
- **Time.** A head block past what the clock allows is refused (`src/net/number.rs`).
- **One node.** With `--rpc`, there is no second node to ask: the two-node checks above fall back
  to the one node named.

## Signing

`src/pool/check.rs` and `src/tx/`:

- A deposit must pay the pool exactly the amount, and approve exactly the amount.
- A private payment must bring nothing in and pay nothing out.
- A withdrawal must pay exactly the amount asked, in the asset asked, to the named account.
  The receiver must be named; there is no default.
- No transfer pays a relayer: both fee fields must be zero, and the settle account pays the gas.
- The review shows from, to, value, data, gas limit, fee and the most it can cost; Lean proves
  that "most" bounds what any block can charge and that no signed fee exceeds the cap
  (`formal/Lonewolf/Gas.lean`).
- Signed transactions equal those Foundry signs, byte for byte (`src/tx/sign_test.rs`).
- Before a signed transaction leaves, its hash is printed and a marker is written whole to the
  wallet folder, synced and renamed into place (`src/tx/pending.rs`). Until its nonce is mined
  the wallet signs nothing else for the account, and `--replace` takes the same nonce. A marker
  that cannot be read stops the wallet as a marker does. There is no signal handler: a run
  stopped by Ctrl-C or killed at any step leaves either nothing signed or a marker naming every
  transaction a node may hold, as `src/tx/kill_test.rs` checks for both signals.
- A transaction is called replaced or dropped, and its marker removed, only when a second node
  also holds no receipt and counts the nonce past it; otherwise the marker stays.

## What it rests on

- **The pool and its proof.** The soundness of the transfer proof, 141.4 bits at the
  Johnson radius (BCIKS20, Fiat-Shamir with Keccak as a random oracle), with the arithmetic in
  Lean. The contracts are in NON-OS/shielded-pool.
- **The tokens.** USDC can be frozen by its issuer, which would freeze USDC notes in the pool.
  NOX cannot be frozen, paused or upgraded ([review.md](review.md), NS-22). ETH notes carry no
  such risk.
- **Two nodes.** Every check that holds a node to another needs two. With `--rpc` the wallet
  reads one node, says so before each command and marks the balance unverified.
- **Cryptography.** Keccak-256, Poseidon2 over Goldilocks, secp256k1, X-Wing, Argon2id and
  XChaCha20-Poly1305, as their published analyses state.
- **This machine.** A compromised operating system or a keylogger defeats any wallet, LØNEWOLF
  included.
- **Tor and Nym.** Their anonymity, as their designs state. An observer of the whole network can
  correlate Tor traffic by timing; the Nym route, upcoming, is meant for that adversary.

## Out of reach

- The chain shows every deposit and withdrawal with its account and amount. Privacy between them
  comes from the other users of the pool, and today they are few: one public run on mainnet,
  the filmed cycle. See [privacy.md](privacy.md).
- Every insert, payment and withdrawal of a wallet is sent by its one settle account, so they
  are linked to each other in public, and a payee sees the settle account of the payer.
- Anyone who knows a nox1 address can pay it a small note, which is public in the queue.
- No external audit firm has reviewed LØNEWOLF or the pool. The adversarial review of December
  2026 and what was done about each finding are in [review.md](review.md). Start with amounts you
  can afford to lose.

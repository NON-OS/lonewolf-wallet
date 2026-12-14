# Changelog

LØNEWOLF, the terminal wallet of the NØNOS shielded pool. Each entry says what changed and why.
Git holds the detail; each entry names its commit.

## Unreleased

What the adversarial review of December 2026 found in LØNEWOLF, and what was done; all 23
findings are in [docs/review.md](docs/review.md).

- **Every reply in one strict shape (NS-02, NS-16).** A node could hide a field or a log that
  one parser read and the other did not, and show a fake 1000 ETH payment as pending. Each
  reply is now written again before the core reads it: a numeric id equal to the request,
  `result` last, and each log with only its own fields, each of its exact type.
- **The two accounts of `balance` go first to two different nodes (NS-03).** Why: one node
  asked both could pair them.
- **One node is said to be one node (NS-18).** With `--rpc`, each command warns that nothing
  is checked against a second node, and `balance` marks itself unverified.
- **A stale proof says what to do (NS-19).** When another transfer moved the pool first, the
  gas estimate names it and says to run the same command again; nothing was signed.
- **`lonewolf notes`.** Each note in the tree with its leaf and the nullifier that spends it,
  the key of `spent(bytes32)` on the pool. Why: a note published by its nullifier can be
  watched on chain by anyone, as the notes of the challenge are.
- **Argon2 wipes its memory (NS-15).** Its `zeroize` feature is on.
- **Docs.** The review, and the freeze risk of USDC (NOX has none).

## v1.1.0, 2026-12-14

The release for the pool at `0xaFd32F7b0E40844257853473602F8Cb6570E21E2`. `v1.0.0` names the
pool before it, which no wallet uses now: install `v1.1.0`.

### The pool

- **The new mainnet pool.** `POOL`, `FROM_BLOCK` 26,627,829 and `CODEHASH` `c02f623f...` name
  the pool deployed from NON-OS/shielded-pool `714ac3c`. Why: in the pool before it, a gasless
  withdrawal copied out of the mempool could send its relay to an address no one holds, and a
  token whose balance shrinks inside the pool was not counted. Both are fixed in the pool
  ([its changelog](https://github.com/NON-OS/shielded-pool/blob/main/CHANGELOG.md)). (`576a88b`)
- **A settle names its sender**, so the relay of a transfer is paid only to the account that
  sends it. (`576a88b`)
- **The wallet core** moves to shielded-pool `cbbec04`. The vendored wallet crates come from
  NON-OS/microkernel `5b0fb461f`, the core NØNOS 0.9.4 ships, byte for byte
  (`ci/vendor_check.sh`).

### Money

- **A withdrawal names its receiver**, and LØNEWOLF refuses an account of this wallet, a
  contract, an EIP-7702 account or an address with a hidden character unless the matching flag
  is given. An address in one letter case has its last six characters typed back. Why: these
  are the receivers that lose money or privacy by mistake. (`7013754`)
- **One signing run at a time.** A run locks the wallet folder and writes a marker before it
  sends, so a second run cannot reuse the nonce; `--replace` raises the fee on the same nonce.
  A dropped or reverted transaction says what was paid. Kill tests at each step of a send, by
  SIGINT and SIGKILL, pass. (`7013754`, `33f79bc`)
- **`claim`** pays out a withdrawal that a contract receiver refused and the pool holds as its
  credit. (`7013754`)
- **The backup check asks eight words**, not four. (`7013754`)

### What a node cannot fake

- **Every page of pool logs is held to a second node**, as a Keccak-256 digest of the logs in
  chain order, with the transfer and payment counts. Why: the root and the count do not cover a
  nullifier or a sealed note inside a log, so one node could rewrite them unseen. (`33f79bc`)
- **The oldest 64 waiting payments** of everyone are checked against the pool in one Multicall3
  call per node. (`7013754`, `33f79bc`)
- **A transaction counts as dropped only when a second node agrees.** (`33f79bc`)

### Tor

- **Reads go to the nodes that answer over Tor**: `ethereum-rpc.publicnode.com` and
  `rpc.mevblocker.io`. Why: in a test of 19 public nodes over four fresh Tor circuits each,
  only these two answered every read; the others refused Tor exits or failed. (`ac02589`)
- **A refused read is asked again**, after 0.5, 1, 2 and 4 seconds: on the node a read is
  pinned to, on the second node, and on a round of every node. Why: a public node is many
  servers behind one name, and a server one block behind answers "header not found". In the
  filmed mainnet run that stopped a command before anything was signed, and the command had to
  be typed again. (`8ebc831`)
- **The pool is read up to the newest block**, and its counts at the same block as its logs.
  Why: an interim build read three blocks under the head, which hid a wallet its own fresh
  deposit; the mainnet fork run caught it before release. (`8ebc831`, microkernel `5b0fb461f`)

### Explorer

- **A contract shows the contracts it created**, not "sent": the nonce of a contract counts
  creations. (`182ca4f`)
- `explore` keeps at most 16 MiB of logs. (`33f79bc`)

### Build

- **A reproducible release binary.** `ci/release_build.sh` builds a binary that names no path
  of the machine and writes `SHA256SUMS`; the `release` job of CI builds twice, in two folders
  with two homes, and requires the same SHA-256. (`33f79bc`)
- The version is 1.1.0, and the start screen prints it.
- CI checks out by SHA-256 object id, and runs macOS on Apple silicon and Intel. (`438e447`,
  `e36a3b1`)

### Docs

- **The black paper**, `docs/LONEWOLF-blackpaper.pdf`, nineteen pages: the design, the gates,
  the threat model, a guide, the mainnet pool and its first cycle, the screens of that run, and
  what is not done yet.
- **The film of the mainnet run**, 4 min 56 s, and the whole take, 3840x2160, 22 min 53 s, are
  attached to this release, with the FAIL lines of refused reads erased from their frames.
- The README records the first full cycle on mainnet, with its eight transactions, and its
  screens are new, cut from the film. The guide
  gives gas measured on mainnet. The Nym route is marked upcoming everywhere. (`7aca54f`,
  `d17832b`)

### Measured

On 14 December 2026, on Ethereum mainnet, over Tor, filmed in one take: two deposits, an
insert, two private payments and two withdrawals, eight transactions with an approve, every
receipt status 1, 0.00162 ETH in fees. An insert took 3,562,686 gas, a private payment 3,523,373
to 3,555,193, a withdrawal 3,577,285 to 3,599,631; each proof was 69,626 to 71,096 bytes, in
74,052 to 75,524 bytes of calldata. Every transaction is linked in the [README](README.md#on-mainnet).

`ci/fork_e2e.py` passes at this release on a local anvil fork of mainnet: two wallets, deposit,
insert, private payment and two withdrawals, every balance exact.

### Known limits

- No external audit yet of LØNEWOLF or the pool. Start with amounts you can afford to lose.
- The crowd is small: one public cycle on this pool so far.
- Reads over Tor rest on two public nodes. A light client is next.
- The Nym route fails closed but is not yet tested against the live Nym network.

## v1.0.0, 2026-12-13

The first release, for the pool at `0x5a9f8258047e7A328A11B324f7B8f990FC6249DF`, which no
wallet uses now. (`11a7180`)

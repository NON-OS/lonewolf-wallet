# Adversarial review, December 2026

In December 2026 the proof system, the pool and LØNEWOLF were reviewed as an attacker would
review them. The review was read-only: it sent no transaction to any public chain, and it
worked against the live contracts, local builds, anvil on 127.0.0.1 and a read-only fork of
mainnet. It is not an external audit by a firm. It found 23 issues, NS-01 to NS-23. This page
lists every one, says which repository it belongs to and gives its status. For each issue fixed
in LØNEWOLF it names the test that fails on the old code and passes on the new.

No issue let anyone take funds from the live pool. The one critical issue, NS-01, is in the
verifier, and the live pool refuses it with its own check (`transfer.vy:80`). The pool did not
need a redeploy.

## All findings

| ID | What | Where | Severity | Status |
|---|---|---|---|---|
| NS-01 | The verifier accepts a proof that spends one note twice | STARKs | Critical | Blocked by the live pool; the verifiers built from STARKs now refuse it |
| NS-02 | A JSON parser differential defeats the two-node check | LØNEWOLF | High | Fixed, below |
| NS-03 | `balance` asks both accounts of a wallet at the same node first | LØNEWOLF | High | Fixed, below |
| NS-04 | The published mainnet cycle is linkable on chain | Operations | Medium | Stated: the film run is a public demo, not a private one |
| NS-05 | A changelog line said the AIR refuses equal nullifiers | STARKs | Medium | Corrected |
| NS-06 | The documented mainnet self-check aborted on the live pool | Pool | Low | Fixed; measured against mainnet |
| NS-07 | With the hash terms the bound is 139.5 to 139.6 bits, not 140.2 | STARKs | Info | Corrected; proved in Lean |
| NS-08 | The one-bit-flip count is 564,288, not 560,928 | STARKs | Info | Corrected |
| NS-09 | Verification gas differs by Foundry version | STARKs | Info | Both measurements stated |
| NS-10 | The out-of-domain degree is 16,438, not 16,384 | STARKs | Info | Corrected in Lean |
| NS-11 | The superseded pool still holds funds | Operations | Info | Stated; never use it |
| NS-12 | 111 DEEP coefficients, not 110 | STARKs | Info | Corrected |
| NS-13 | A README listed the superseded deployment as live | STARKs | Info | Corrected |
| NS-14 | Soundness prose said m = 6; the code uses m = 5 | STARKs | Info | Corrected |
| NS-15 | Wallet hardening: memory, Tor probe, commit signatures | LØNEWOLF | Info | Partly fixed, below |
| NS-16 | The log parser reads past the result array | LØNEWOLF | Info | Closed by NS-02, below |
| NS-17 | Receipt, fee and nonce reads have no second opinion | LØNEWOLF | Info | Answered, below |
| NS-18 | Single-node mode turns off the integrity checks | LØNEWOLF | Info | Fixed, below |
| NS-19 | Anyone can keep pending transfers stale for gas alone | Pool | Low | Stated; the wallet now says what to do |
| NS-20 | An operation naming a queue slot can be front-run | Pool | Info | Liveness only; nothing is lost |
| NS-21 | Fixed 4,000,000 verifier gas; 1.80 times headroom | Pool | Info | Stated; watched at each fork |
| NS-22 | Token issuers can freeze the pool balance of their token | Pool | Info | Stated, below |
| NS-23 | The note binding floor is about 128 bits | STARKs | Info | Stated |

The STARKs and pool issues are set out in NON-OS/STARKs `docs/11-review.md` and
NON-OS/shielded-pool `docs/review.md`.

## LØNEWOLF findings

### NS-02 · A JSON parser differential defeated the two-node check

The wallet reads chain data with two parsers: serde_json in the network layer, and a byte
scanner in the wallet core. A node could hide a field inside a log that serde_json ignores and
the scanner reads, or put a log in a key after the result array. The two-node comparison and
the core then saw two different answers, and a fake payment of 1000 ETH could be shown as
pending.

Fix: `src/net/strict.rs`. Before the core sees a reply, the wallet writes it again in one
strict shape. The id must be a number equal to the id of the request. Only `jsonrpc`, `id` and
`result` (or an error with its code and message) are kept, and `result` comes last. A log keeps
only its address, block hash, block number, data, log index, transaction hash, transaction
index, topics and removed flag, each of its exact type. Anything else is dropped or refused.

Held by: `a_payment_hidden_inside_a_log_is_not_shown`,
`a_payment_hidden_by_a_removed_flag_and_an_id_is_refused`,
`a_spend_hidden_inside_a_log_still_spends` and the six tests of `src/net/strict_test.rs`. The
first three fail on the old code. Of the four attacks the review wrote, three worked on the old
code and none works on the new.

### NS-03 · `balance` linked the two accounts of a wallet

`balance` read the main account and the settle account through circuits of their own, but both
went first to the same node, which could pair them. They now go first to two different nodes
(`Rpc::apart_by`). Held by `the_account_and_the_settle_account_go_first_to_two_nodes`.

### NS-15 · Wallet hardening

- Argon2 is now built with its `zeroize` feature, so its working memory is wiped when the key
  is derived.
- Memory is not locked. Locking all pages would also lock the prover, which needs gigabytes,
  and fail under the default memory lock limit. On a machine with swap, use encrypted swap.
  Core files are off and the process is not dumpable (`src/keys/guard.rs`).
- Tor is found by probing its SOCKS port. A process of the same user can pretend to be Tor.
  Such a process can already read the files of the user, so the probe guards against a missing
  Tor, not against a hostile local process.
- Commits are signed with the release key; tags are signed and checked.

### NS-16 · The log parser read past the result array

The parser in the wallet core scans from `"result":[` to the end of the reply. After NS-02,
nothing follows the result array in any reply the core receives, so there is nothing for it to
read. Held by `nothing_follows_the_result_and_other_keys_are_dropped`.

### NS-17 · Receipt, fee and nonce reads

- The nonce is asked of a second node before anything is signed, and a disagreement stops the
  send (`src/tx/send.rs`, `nonce_of`).
- A receipt counts only when a second node holds the same hash, block and status
  (`src/tx/receipt.rs`, `confirmed`). A transaction is called dropped only when a second node
  also holds no receipt and counts the nonce past it.
- The fee is asked of two nodes: the wallet takes the higher base fee and the lower tip
  (`src/tx/fees.rs`), and never more than the cap the person set (`--max-fee-gwei`). A node
  that lies can only make the transaction wait. The full transaction is shown before it is
  confirmed.

### NS-18 · Single-node mode

With `--rpc`, the wallet reads only the node named, so nothing can be held against a second
node. Every command now says so before it runs. `balance` shows the row `checked by: one node
only: unverified`, and its JSON carries `"one_node": true`. A node that lies can show a false
or stale balance. A spend built on it fails on chain, because the pool checks the proof against
its own state, and costs only its gas. Held by
`a_named_node_alone_is_known_as_alone_and_the_default_route_is_not`.

### NS-19 · Stale transfers

Each transfer is proved against one state of the pool. If another transfer lands first, the
pool refuses the proof with `stale` and nothing moves. The wallet now names this case at the
gas estimate, before anything is signed, and says to run the same command again.

### NS-22 · Issuer freeze

A note is worth what its token contract lets the pool move. ETH notes carry no such risk.

- USDC: its issuer can freeze any address. If it froze the pool, every USDC note would become
  unspendable. On the day of the review `isBlacklisted(pool)` was false.
- NOX: the token at `0x0a26c80be4e060e688d7c23addb92cbb5d2c9eca` is a proxy whose last
  implementation, `0x961df76e76c4455fb7580a5e0330f03e4c07d409` (`NOXTokenFinal`, source
  verified on Sourcify), ended every power over it: `_authorizeUpgrade` always reverts,
  `grantRole` and `revokeRole` always revert, and it has no pause, blacklist or freeze. Its
  event history shows the admin, upgrader, governor and emergency roles revoked at block
  26,574,147; no account holds them. The one role left, `TAX_ROLE`, may only lower the tax on
  trades through its trading pair, and a pool deposit or withdrawal is no such trade. At block
  26,630,434 `paused()` was false. Read with `eth_getCode`, `eth_getLogs` and `eth_call`; no
  transaction was sent.

The pool has no such switch either: nothing can pause or change it.

## The second review

A second review in December 2026 tried nine targets against the live contracts on a local fork
of mainnet, by `eth_call` only: calldata and ABI differentials, the binding of every value the
pool reads, the Poseidon2 bytecode against the reference (205,120 cases, 0 mismatches), the
ERC-4337 path, accounting with hostile tokens, exhaustion, the transcript of the deployed
verifier, the spec against the code, and the wallet and its supply chain. Its verdict: the funds
in the pool cannot be taken, minted or frozen, and the pool accepts no false statement, on the
soundness of the verifier. It found five new issues, none of them a loss for a holder of ETH,
NOX or any well behaved token:

| ID | What | Where | Severity | Status |
|---|---|---|---|---|
| P2-01 | The verifier ignores bytes after the proof | STARKs | Info | By design; the entry and the pool bind the exact size |
| P2-02 | The raw Poseidon2 `commit` hashes a note of value 0 | STARKs | Info | The pool refuses value 0 before the call |
| P2-03 | Gasless withdrawals proved at one count cannot share a bundle | pool | Low | Liveness only; the face of NS-19 in ERC-4337 |
| P2-04 | A token that moves value yet returns false is paid twice | pool | Low | Only holders of that one hostile token |
| P2-05 | The exit reserve is finite | pool | Low | About 2^20 valid proofs and 3,700 ETH of gas to reach |

None of the five is in LØNEWOLF. Against the wallet the second review found no path to a loss:
a hostile node that swapped the receiver, raised the amount or added a relay was stopped before
signing in 6 of 6 attempts; a fee of 1000 gwei against a cap of 50 stopped before signing; every
secret came from the operating system generator (502 draws, all fresh); the vendored crates
match their pinned tree; and the release build was the same byte for byte across two runs.

## How to check

```bash
cargo test --locked
```

```bash
cargo clippy --locked --all-targets -- -D warnings
```

```bash
bash ci/line_ratchet.sh
```

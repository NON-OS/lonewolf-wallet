# Verify

Nothing here asks you to trust this repository. Each check below runs from a clean clone and
sends no transaction.

## 1. The pool on chain

LØNEWOLF holds the pool to one code hash, `CODEHASH` in `src/pool/mod.rs`:

```
pool       0x5a9f8258047e7A328A11B324f7B8f990FC6249DF
code hash  0x98dec5f49dbffff52139d9c22261f17bfa91c7b69c701896e317bb61d6098ead
```

`lonewolf status` hashes the code at that address, at one node and at a second, and stops on
any difference. To check without the wallet, with Foundry:

```
cast keccak $(cast code 0x5a9f8258047e7A328A11B324f7B8f990FC6249DF --rpc-url <mainnet rpc>)
```

That proves the code has not changed since the wallet was built. To prove the code is what
NON-OS/shielded-pool builds, rebuild all 20 contracts and check the whole deployment, at tag
`v1.0.0` of that repository:

```
git clone --branch v1.0.0 https://github.com/NON-OS/shielded-pool
cd shielded-pool
python3 contracts/verifier/yul/build.py --check
python3 contracts/deploy/hashes.py
python3 contracts/deploy/deploy.py --rpc <mainnet rpc> --state contracts/deploy/mainnet.json --verify --no-stake
```

The last command plans the deployment again from the deployer and its nonce, checks that every
address holds exactly the planned code, and that the deployed verifier accepts the pinned
proof and refuses it with one public word changed. It prints `DEPLOYED AND CHECKED`. On main,
`contracts/deploy/mainnet.json` holds the deployer and the first nonce; at the tag, write the
file as [the deployment record](https://github.com/NON-OS/shielded-pool/blob/main/docs/mainnet.md)
shows it.

Etherscan and Sourcify also match 19 of the 19 source contracts exactly; the twentieth,
Poseidon2, is raw bytecode, held to its code hash by the same command.

## 2. The vendored wallet core

The proving and note code of LØNEWOLF is the wallet core of NØNOS, copied under `vendor/`. The
copy must equal, byte for byte, the crates of NON-OS/microkernel at the commit in `vendor/PIN`:

```
bash ci/vendor_check.sh
```

Those crates pin NON-OS/shielded-pool and NON-OS/STARKs by git revision in `Cargo.lock`, so
the prover in this wallet is the prover those repositories test.

## 3. The build and the tests

```
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
bash ci/line_ratchet.sh
cargo test --locked --release
cargo build --locked --release
```

`--locked` builds from the exact `Cargo.lock` of this commit. The line ratchet holds every Rust
file to 125 lines or fewer, so every file can be read in one sitting.

## 4. The proofs

The bounds on fees, amounts, dates and recovery words are proved in Lean 4 under `formal/`.
The check builds them and lists the axioms each theorem rests on; anything beyond the three
axioms of Lean itself fails it, `sorry` and native code included:

```
bash ci/lean_axioms.sh
```

| File | What it proves |
|---|---|
| `Gas.lean` | the price never exceeds the cap; the review shows a cost no block can exceed |
| `Amount.lean` | an amount converts to pool units exactly or is refused; what is shown never exceeds what is held |
| `Time.lean` | the calendar used for dates, checked across every leap cycle from 1970 |
| `Words.lean` | the backup quiz picks each word evenly; drawing tagged words fails with chance below 2^-350 |

The soundness of the transfer proof itself, 141.4 bits, has its arithmetic checked in Lean in
NON-OS/STARKs; one step, DEEP with its extra challenge, has no outside review yet.

## 5. Against a fork of mainnet

`ci/fork_e2e.py` runs the whole wallet against a local fork of mainnet: deposit, insert, send
and withdraw, through the real pool and its real verifier, with nothing sent to a public chain.

```
anvil --fork-url <mainnet rpc> --hardfork osaka --chain-id 1 --port 8599
python3 ci/fork_e2e.py --bin target/release/lonewolf --rpc http://127.0.0.1:8599
```

It checks that the deposit account sent only the deposit, and that every pool transfer came
from the settle account.

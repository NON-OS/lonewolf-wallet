# Verify

Nothing here asks you to trust this repository. Each check below runs from a clean clone and
sends no transaction.

## 0. The source you build

Releases are tags signed with one SSH key. Its public key is in `allowed_signers` at the root
of this repository, with the fingerprint
`SHA256:s7gVWa+ML5+3sX1HPrdcfvTsQEiIDmADjeRYdBp/4yA`. Compare that fingerprint with one you
got from another place before you trust the file.

```
git clone https://github.com/NON-OS/lonewolf-wallet
cd lonewolf-wallet
ssh-keygen -lf allowed_signers
git -c gpg.ssh.allowedSignersFile=allowed_signers verify-tag v1.1.0
git rev-parse 'v1.1.0^{}'
git checkout v1.1.0
cargo install --locked --path .
```

`verify-tag` prints `Good "git" signature for ekisanon@proton.me with ED25519 key
SHA256:s7gVWa+ML5+3sX1HPrdcfvTsQEiIDmADjeRYdBp/4yA`. `git rev-parse` prints the commit the tag
names; it must equal the commit published with the release:

```
v1.1.0  9a7beee749fcf5a49d44e7d8361950929178e8928551ed2b20cb4786db3f2a10  the pool 0xaFd32F7b...E21E2
v1.0.0  11a7180f0b223fabe95d0958c126eb5f0d4dccc48e699be4914fa2bcdeeae991  the pool before this one
```

`v1.0.0` names the pool `0x5a9f8258...6249DF`, which no wallet uses now; take `v1.1.0` or later.

`ci/release_build.sh` builds the binary with the compiler of `rust-toolchain.toml`, `--locked`,
the time of the commit as `SOURCE_DATE_EPOCH`, and the paths of the checkout and of the cargo
home replaced. It refuses a binary that still names a path of the machine, and writes
`target/release/SHA256SUMS`. Two builds of one commit give the same hash, wherever they run and
whoever runs them: the `release` job of CI builds twice, in two folders with two homes, and
compares the bytes.

## 1. The pool on chain

LØNEWOLF holds the pool to one code hash, `CODEHASH` in `src/pool/mod.rs`:

```
pool       0xaFd32F7b0E40844257853473602F8Cb6570E21E2
code hash  0xc02f623fcf36bf36df1e2dc010e27ac8605bbe9242e35564816f2f90d49a4480
```

`lonewolf status` hashes the code at that address, at one node and at a second, and stops on
any difference. To check without the wallet, with Foundry:

```
cast keccak $(cast code 0xaFd32F7b0E40844257853473602F8Cb6570E21E2 --rpc-url <mainnet rpc>)
```

That proves the code has not changed since the wallet was built. To prove the code is what
NON-OS/shielded-pool builds, rebuild all 20 contracts and check the whole deployment, at the
revision `Cargo.toml` names:

```
git clone https://github.com/NON-OS/shielded-pool
cd shielded-pool
git checkout cbbec04daee65275134fdd8813657434346b0a62
git rev-parse HEAD
python3 -m venv .venv && . .venv/bin/activate
pip install --require-hashes -r contracts/src/compiler.lock
python3 contracts/verifier/yul/build.py --check
python3 contracts/deploy/hashes.py
python3 contracts/deploy/deploy.py --rpc <mainnet rpc> --state contracts/deploy/mainnet.json --verify --no-stake
```

`git rev-parse` must print `cbbec04daee65275134fdd8813657434346b0a62`, the revision
`Cargo.toml` of LØNEWOLF names for the pool crates. The Vyper compiler and every package it
needs are installed from `contracts/src/compiler.lock`, each held to its SHA-256.

The last command plans the deployment again from the deployer and its nonce, checks that every
address holds exactly the planned code, and that the deployed verifier accepts the pinned
proof and refuses it with one public word changed. It prints `DEPLOYED AND CHECKED`.
`contracts/deploy/mainnet.json` holds the deployer and the first nonce, 44, as
[the deployment record](https://github.com/NON-OS/shielded-pool/blob/main/docs/mainnet.md) shows.

Etherscan and Sourcify also verify the 19 source contracts; the twentieth,
Poseidon2, is raw bytecode, held to its code hash by the same command.

## 2. The vendored wallet core

The proving and note code of LØNEWOLF is the wallet core of NØNOS, copied under `vendor/`. The
copy must equal, path for path, byte for byte and mode for mode, the crates of
NON-OS/microkernel at the commit in `vendor/PIN`, and that commit must be on microkernel main:

```
bash ci/vendor_check.sh
```

The check compares git tree ids, refuses a symbolic link under `vendor/`, and refuses a
`[patch]` or `[replace]` section in `Cargo.toml` or a `.cargo/config` file, so no crate is
swapped at build time.

The pool crates, `shielded-pool-core`, `stark8`, `air8`, `nonos_hd` and `nonos_seal`, come
from NON-OS/shielded-pool at one git revision, `cbbec04daee65275134fdd8813657434346b0a62`, named
in `Cargo.toml` and held in `Cargo.lock`. The STARK prover reaches this wallet only as source
vendored inside that repository (`vendor/README.md` there names its NON-OS/STARKs commit and
the hash of its archive); LØNEWOLF does not fetch NON-OS/STARKs itself. `ml-kem` is held in `Cargo.lock` at
0.3.4, the version NON-OS/shielded-pool tests with.

With [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) installed, `deny.toml` allows
crates from crates.io and from NON-OS/shielded-pool only:

```
cargo deny check advisories sources bans
```

## 3. The build and the tests

```
cargo fmt --check
cargo clippy --locked --release --all-targets -- -D warnings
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

# Guide

From a fresh install to a private payment and back out, with what each step does on chain.

- [Before the first run](#before-the-first-run)
- [A new wallet](#a-new-wallet)
- [Two accounts and one address](#two-accounts-and-one-address)
- [Deposit](#deposit)
- [Insert](#insert)
- [Send privately](#send-privately)
- [Withdraw](#withdraw)
- [Read the chain](#read-the-chain)
- [Gas](#gas)
- [Every option](#every-option)
- [Restore](#restore)

## Before the first run

Install LØNEWOLF and Tor as the [README](../README.md#install) shows, then:

```
lonewolf doctor
```

Each line says what it found: the vault and its file rights, the words, the route (Tor),
the Tor exit as check.torproject.org sees it through Tor, the nodes and the code at the pool
address. The run fails if any line fails.

## A new wallet

```
lonewolf init
```

1. LØNEWOLF draws 24 words from the randomness of this machine and shows them once.
2. Write them on paper. Press Enter: the words are wiped from the screen and its scrollback.
3. Type back the four words it asks for. The places are drawn so that each of the 24 is equally
   likely (`formal/Lonewolf/Words.lean`).
4. Choose a password of 12 characters or more. The vault is written to `~/.lonewolf/vault.json`
   (another folder with `--home`), sealed with Argon2id and XChaCha20-Poly1305, mode 600.

The words are the wallet: the vault is only a sealed copy of them. Words or keys from another
wallet are never imported, since a phrase that has lived elsewhere may have been seen.

## Two accounts and one address

```
lonewolf address
```

| Name | Path | What it does |
|---|---|---|
| ethereum | `m/44'/60'/0'/0/0` | sends deposits, and only deposits |
| settle | `m/44'/60'/0'/0/1` | pays the gas of every pool transfer: insert, send, withdraw |
| nox1 | X-Wing keys | your private address; give it to anyone who pays you inside the pool |

Fund the two Ethereum accounts from sources that never meet. If one source funded both, the
chain would link the account that deposited to the account that later moves notes.
`lonewolf address --full` prints the whole nox1 address rather than its fingerprint.

## Deposit

```
lonewolf deposit 0.1 eth
lonewolf deposit 500 usdc
lonewolf deposit 1000 nox
```

The ethereum account calls `pay` on the pool with exactly the amount; a token deposit approves
exactly the amount first, and no more. The pool queues a commitment to a note only your keys can
open. A deposit is public: its sender, asset and amount are on chain. Measured on a mainnet fork:
120,850 gas for ETH.

## Insert

```
lonewolf insert
lonewolf insert eth
```

A queued note becomes spendable when a transfer names it and it enters the note tree. `insert`
makes that transfer from the settle account, with a proof made on this machine. Run it in a
separate sitting from the payment that spends the note: timing links what amounts do not.
Measured: 3,419,798 gas.

## Send privately

```
lonewolf send 0.05 eth nox1...
```

LØNEWOLF scans the pool for your notes, checks the tree against the root the contract stores
(read from two nodes), picks up to two notes, proves the transfer at the T2 set (141.4 bits of
soundness) and shows the call for review. On chain the transfer shows two nullifiers, one proof and
three new commitments: not who paid, not who was paid, not how much. Change stays inside the
pool as a new note. Measured: 3,392,801 gas.

## Withdraw

```
lonewolf withdraw 0.05 eth 0x...
```

The pool pays the amount to the named account, which you choose. Without an account the amount
goes to your own ethereum account, which links the withdrawal to your deposits: name a fresh
account instead. A withdrawal is public: its recipient, asset and amount are on chain. Measured:
3,424,392 gas.

## Read the chain

```
lonewolf balance                 what this wallet holds, public and private
lonewolf status                  the pool: its code checked, its count, queue and stake
lonewolf explore                 your account: balances, transfers, delegation
lonewolf explore tx 0x...        a transaction, its fee and every event, named
lonewolf explore address 0x...   any account
lonewolf explore block [N]       a block
lonewolf explore pool            the pool and its latest events
```

The vault header names your account, so `explore` needs no password.

## Gas

Before anything is signed, a box shows from, to, value, data, the gas limit, the fee and the
most the transaction can cost. Type `sign` to sign; anything else signs nothing.

```
--max-fee-gwei 2      nothing is signed above this fee per gas (default 2)
--speed fast          slow, normal or fast: the share of recent tips to pay
--wait-for-gwei 0.5   wait, up to two hours, for the base fee to fall first
```

The fee is twice the base fee plus the tip, held to the cap. If the base fee already exceeds the
cap less the tip, nothing is signed. A transaction goes to a private relay (Flashbots Protect,
then MEV Blocker), not to the public mempool. At 1 gwei a pool transfer costs about 0.0034 ETH.

## Every option

| Option | What it does |
|---|---|
| `--rpc URL` | your own node, used alone: https or an .onion through Tor, or http on this machine |
| `--tor HOST:PORT` | the SOCKS port of Tor, when not 127.0.0.1:9050 (Tor Browser: 127.0.0.1:9150) |
| `--nym[=HOST:PORT]` | upcoming: the Nym mixnet through a local Nym client (default 127.0.0.1:1080); not yet tested on the live network |
| `--home DIR` | the folder of the vault (default `~/.lonewolf`) |
| `--max-fee-gwei G` | the most one unit of gas may cost |
| `--speed S` | slow, normal or fast |
| `--wait-for-gwei G` | wait for the base fee to fall to G before signing |
| `--yes` | sign without the typed confirmation, for scripts only |
| `--json` | one JSON document on stdout and nothing else |
| `--no-color` | no colour; `NO_COLOR` does the same, `LONEWOLF_STILL=1` stops motion |

`lonewolf guide [topic]` opens the privacy guide offline: pool, tor, timing, amounts,
addresses, gas, keys.

## Restore

```
lonewolf init --restore
```

Type the 24 words. Only words LØNEWOLF made are taken back: they carry a 12-bit tag, and a phrase
from another wallet is refused. The notes are found again by scanning the pool from its first
block.

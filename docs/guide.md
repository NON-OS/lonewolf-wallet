# Guide

From a fresh install to a private payment and back out, with what each step does on chain.

- [Before the first run](#before-the-first-run)
- [A new wallet](#a-new-wallet)
- [Two accounts and one address](#two-accounts-and-one-address)
- [Deposit](#deposit)
- [Insert](#insert)
- [Send privately](#send-privately)
- [Withdraw](#withdraw)
- [Claim](#claim)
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
3. Type back the eight words it asks for. The places are drawn so that each of the 24 is equally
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

The settle account sends every insert, payment and withdrawal of this wallet, so all of them are
linked to each other in public, and anyone you pay sees it. Never type the 24 words into another
wallet: the two accounts sit at common paths, and another wallet would ask a node about both
together.
`lonewolf address --full` prints the whole nox1 address rather than its fingerprint.

## Deposit

```
lonewolf deposit 0.1 eth
lonewolf deposit 500 usdc
lonewolf deposit 1000 nox
```

The ethereum account calls `pay` on the pool with exactly the amount; a token deposit approves
exactly the amount first, and no more. The pool queues a commitment to a note only your keys can
open. A deposit is public: its sender, asset and amount are on chain. Measured on mainnet:
120,838 gas for ETH, 194,456 for a token after its approve of 51,080.

## Insert

```
lonewolf insert
```

A queued note becomes spendable when a transfer names it and it enters the note tree. `insert`
makes that transfer from the settle account, with a proof made on this machine. It inserts the
oldest waiting notes, whoever they belong to: every wallet makes the same choice, so an insert
says nothing about whose notes it moves. Measured on mainnet: 3,562,686 gas.

Do not insert a note you just paid. The chain would show your settle account inserting the note
it just made, which links the payment to its sender. Let the transfers of other users insert it,
or wait.

## Send privately

```
lonewolf send 0.05 eth nox1...
```

LØNEWOLF scans the pool for your notes, checks the tree against the root the contract stores
(read from two nodes), picks up to two notes, proves the transfer at the T2 set (141.4 bits of
soundness) and shows the call for review. On chain the transfer shows the settle account that
sent it, two nullifiers, one proof and three new commitments: not who was paid, not how much.
Change stays inside the pool as a new note. Measured on mainnet: 3,523,373 to 3,555,193 gas.

The payee sees the transaction that made the payment, and with it your settle account. Pay only
people who may know it. Anyone who knows a nox1 address can also pay it a small note; that note
is public in the queue.

## Withdraw

```
lonewolf withdraw 0.05 eth 0x...
```

The pool pays the amount to the named account, which you choose. The account must be named;
there is no default. Name a fresh account, never the one that deposited. A withdrawal is public:
its settle account, recipient, asset and amount are on chain. Measured on mainnet: 3,577,285 to 3,599,631 gas.

Before the password is asked, the receiver is checked. An account of this wallet is refused
unless `--to-self` is given, a contract or an EIP-7702 account unless `--to-contract` is given,
and an address with a space or an invisible character always. An address in one letter case has
no checksum: its last six characters are typed back, or `--no-checksum` skips that.

If a transaction waits too long, `--replace` signs again with the same nonce and a fee higher by
one eighth, within `--max-fee-gwei`. A second signing run on one wallet waits for the first.

## Claim

The pool pays ETH with 2,300 gas, enough for a plain account. A contract receiver that needs more,
or refuses the payment, does not lose it: the payout waits in the pool as a credit to that
receiver. Anyone can pay it out with `claim(to, asset)`, which pays the credited receiver with
all the gas the call carries. `lonewolf claim 0x... eth` sends that call. A claim is public and names the
receiver.

## Read the chain

```
lonewolf balance                 what this wallet holds, public and private
lonewolf status                  the pool: its code checked, its count, queue and stake
lonewolf notes                   each note in the tree and the nullifier that spends it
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
then MEV Blocker), not to the public mempool, with `--rpc` too. At 1 gwei a pool transfer costs about 0.0036 ETH.

## Every option

| Option | What it does |
|---|---|
| `--rpc URL` | your own node, used alone for reads: https or an .onion through Tor, or http on this machine; transactions still go to the private relays |
| `--tor HOST:PORT` | the SOCKS port of Tor, when not 127.0.0.1:9050 (Tor Browser: 127.0.0.1:9150) |
| `--nym[=HOST:PORT]` | upcoming: the Nym mixnet through a local Nym client (default 127.0.0.1:1080); not yet tested on the live network |
| `--home DIR` | the folder of the vault (default `~/.lonewolf`) |
| `--max-fee-gwei G` | the most one unit of gas may cost |
| `--speed S` | slow, normal or fast |
| `--wait-for-gwei G` | wait for the base fee to fall to G before signing |
| `--yes` | sign without the typed confirmation, for scripts only; refused in a terminal unless `LONEWOLF_SCRIPT=1` |
| `--json` | one JSON document on stdout; without `--yes` the review and the `sign` prompt go to stderr |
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

# Privacy

The pool hides who paid whom and how much. It cannot hide what happens at its edges, and it
cannot hide a pattern you make yourself. This page says what the chain sees, what the network
sees, and how to keep the rest apart. `lonewolf guide` prints the same advice in the terminal.

## What the chain sees

| Step | Visible on chain | Hidden |
|---|---|---|
| Deposit | the sending account, the asset, the amount | the note it becomes |
| Private payment | that a transfer happened, its asset, nullifiers, new commitments, sealed notes | the payer, the payee, the amount |
| Withdrawal | the receiving account, the asset, the amount | which deposit it came from |

A note hides among every note of the same asset in the pool. The more people use the pool, and
the longer notes stay in it, the larger that crowd.

## What the network sees

Every read and every send goes through Tor. A node sees a Tor exit, never your IP address. Each
node gets a circuit of its own and each run new circuits, so two nodes cannot join your requests
by their exit, and two runs do not share one. Names resolve at the exit; this machine makes no
DNS lookup. With Tor not running, nothing is sent: there is no clear net mode.

Tor protects against a node and against a local observer. An adversary who watches both your
connection and the node can correlate traffic by timing. The Nym mixnet, an upcoming route
(`--nym`, not yet tested on the live network), adds delay and cover traffic against that
adversary, at the cost of speed.

A node of your own (`--rpc http://127.0.0.1:8545`) is asked directly. Run that node over Tor
too, or it fetches state in the clear.

## Timing

A deposit followed by a withdrawal minutes later is easy to pair, whatever the pool hides.

- Let time pass between deposit and withdrawal: days, not minutes.
- Do not withdraw at a fixed hour, or right after each deposit.
- Insert pending notes in a separate run from the payment that spends them.

## Amounts

An odd amount is a fingerprint. Depositing 1.2345 ETH and withdrawing 1.2345 ETH links the two,
whatever happens between.

- Deposit round amounts.
- Withdraw different round amounts, in more than one step.
- Leave change inside the pool; it is private there.

## Accounts

LØNEWOLF keeps two Ethereum accounts so the public side of the wallet does not touch the
private side.

| Account | Path | Used for |
|---|---|---|
| ethereum | `m/44'/60'/0'/0/0` | deposits only |
| settle | `m/44'/60'/0'/0/1` | the gas of every pool transfer |
| nox1 | X-Wing keys | receiving private payments |

- Give your nox1 address for private payments: it reveals nothing on chain.
- Withdraw to a fresh Ethereum account, never to the one that deposited. `withdraw` sends to
  your ethereum account when no receiver is named, so name one.
- Fund the settle account from a source that never touched the deposit account. A settle
  account funded by the deposit account links every transfer to that deposit.

## Keys

The 24 words open both Ethereum accounts and the private notes. LØNEWOLF never imports keys,
because a phrase made elsewhere may have been seen; it restores only words it made itself. The
notes are sealed to X-Wing keys, a hybrid of ML-KEM-768 and X25519, so a sealed note recorded
today stays sealed against a future quantum computer as long as either half holds. The Ethereum
accounts are secp256k1, as Ethereum requires.

## Relays

Signed transactions go to a private relay, Flashbots Protect, then MEV Blocker, and not to the
public mempool. The relay sees the transaction before the chain does; it does not see your IP
address.

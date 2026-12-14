# Privacy

The pool hides the amount and the receiver of a payment inside it. It does not hide which
account sent a transfer, it cannot hide what happens at its edges, and it cannot hide a pattern
you make yourself. This page says what the chain sees, what the network sees, and how to keep
the rest apart. `lonewolf guide` prints the same advice in the terminal.

## The crowd is small today

A note hides among the notes of the same asset in the pool, and among the accounts that use it.
Today that crowd is small: the pool on mainnet has seen one public run, the filmed cycle in
the README. Until many people use it, timing and amounts can link a deposit to a withdrawal with
little effort. Read the rest of this page as what the design gives once the pool is busy, not
as what it gives today.

## What the chain sees

| Step | Visible on chain | Hidden |
|---|---|---|
| Deposit | the sending account, the asset, the amount, the queued note | who can spend the note |
| Insert | the settle account that sent it, which queued notes entered the tree | who owns those notes |
| Private payment | the settle account that sent it, its asset, nullifiers, new commitments, sealed notes | the payee, the amount, which notes were spent |
| Withdrawal | the settle account that sent it, the receiving account, the asset, the amount | which deposit it came from |

**One settle account sends every transfer of a wallet.** Every insert, private payment and
withdrawal of one wallet comes from its settle account, which pays the gas. Anyone can list
them all and see that they belong together.

**The payee sees the payer.** A payee finds the payment in the transaction that made it, and
that transaction names the settle account that sent it. A private payment hides the amount and
the receiver from the chain, but it does not hide the payer from the payee. Pay only people who
may know your settle account.

## Inserting your own note

A payment does not enter the note tree at once: it waits in the queue until a transfer inserts
it. If you pay a note and then insert it yourself soon after, the chain shows your settle
account inserting the note it just made, and links the payment to its sender.

The wallet inserts the oldest waiting notes, whoever they belong to, so every wallet makes the
same choice and an insert says nothing about whose notes it moves. Better still, let the
transfers of other users insert your note, or wait before you insert.

## Notes from strangers

Anyone who knows a nox1 address can pay it a note, however small. That note waits in the public
queue like any other. Spending it next to your own notes ties the two together on your settle
account; a note you did not expect says nothing about you until you spend it.

## What the network sees

Every read and every send goes through Tor. A node sees a Tor exit, never your IP address. Each
node gets a circuit of its own and each run new circuits, so two nodes cannot join your requests
by their exit, and two runs do not share one. Names resolve at the exit; this machine makes no
DNS lookup. With Tor not running, nothing is sent: there is no clear net mode.

A node still sees which accounts it is asked about. LØNEWOLF asks about the ethereum account and
the settle account on separate Tor circuits, so one connection never carries both. It reads the
whole waiting queue of the pool, not only your notes, so a read does not single out a note as
yours.

Tor protects against a node and against a local observer. An adversary who watches both your
connection and the node can correlate traffic by timing. The Nym mixnet, an upcoming route
(`--nym`, not yet tested on the live network), adds delay and cover traffic against that
adversary, at the cost of speed.

A node of your own (`--rpc http://127.0.0.1:8545`) is asked directly. Run that node over Tor
too, or it fetches state in the clear. With `--rpc`, signed transactions still go to the private
relays, not to your node.

## Timing

A deposit followed by a withdrawal minutes later is easy to pair, whatever the pool hides.

- Let time pass between deposit and withdrawal: days, not minutes.
- Do not withdraw at a fixed hour, or right after each deposit.
- Do not insert a note you just paid; let other transfers insert it, or wait.

## Amounts

An odd amount is a fingerprint. Depositing 1.2345 ETH and withdrawing 1.2345 ETH links the two,
whatever happens between.

- Deposit round amounts.
- Withdraw different round amounts, in more than one step.
- Leave change inside the pool; it is private there.

## Accounts

LØNEWOLF keeps two Ethereum accounts so the deposits of a wallet do not sit on the account that
moves its notes.

| Account | Path | Used for |
|---|---|---|
| ethereum | `m/44'/60'/0'/0/0` | deposits only |
| settle | `m/44'/60'/0'/0/1` | sending every pool transfer, and its gas |
| nox1 | X-Wing keys | receiving private payments |

- Give your nox1 address for private payments. It reveals nothing on chain; a payer learns
  nothing of your accounts from it.
- Withdraw to a fresh Ethereum account, never to the one that deposited. `withdraw` needs the
  receiver named; there is no default.
- Fund the settle account from a source that never touched the deposit account. A settle
  account funded by the deposit account links every transfer to that deposit.

## Withdrawal to a contract

The pool pays ETH with 2,300 gas, enough for a plain account. A contract that needs more, or
refuses the payment, does not lose it: the payout waits in the pool as a credit to that
receiver. Anyone can pay a credit out with `claim(to, asset)`: it pays the receiver it was
credited to, with all the gas the call carries. `lonewolf claim` sends that call. The claim is
public and names the receiver.

## Keys

The 24 words open both Ethereum accounts and the private notes. LØNEWOLF never imports keys,
because a phrase made elsewhere may have been seen; it restores only words it made itself. The
notes are sealed to X-Wing keys, a hybrid of ML-KEM-768 and X25519, so a sealed note recorded
today stays sealed against a future quantum computer as long as either half holds. The Ethereum
accounts are secp256k1, as Ethereum requires.

Never type the 24 words into another wallet. The two Ethereum accounts sit at common paths,
`m/44'/60'/0'/0/0` and `m/44'/60'/0'/0/1`, so another wallet finds both and asks one node about
them together, which links the deposit account to the settle account.

## Relays

Signed transactions go to a private relay, Flashbots Protect, then MEV Blocker, and not to the
public mempool. The relay sees the transaction before the chain does; it does not see your IP
address.

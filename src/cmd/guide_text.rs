// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The chapters of the privacy guide. Each says what the pool hides, what
//! it does not, and what to do about the rest.

pub struct Chapter {
    pub topic: &'static str,
    pub title: &'static str,
    pub lines: &'static [&'static str],
}

pub const CHAPTERS: [Chapter; 7] = [
    Chapter { topic: "pool", title: "What the pool hides, and what it shows", lines: &[
        "A private payment shows only that a transfer happened: nullifiers, new commitments and sealed notes.",
        "Who paid whom, and how much, are not on chain. The asset of the transfer is.",
        "A deposit shows its sender and amount. A withdrawal shows its recipient and amount.",
        "Privacy comes from the other users: a note hides among every note of the same asset.",
    ]},
    Chapter { topic: "tor", title: "Tor: the node never learns your IP address", lines: &[
        "Every read and every send goes through Tor by default; without Tor, nothing is sent.",
        "Each run takes its own Tor circuit, so two runs do not share an exit.",
        "Install Tor (macOS: brew install tor; Debian: apt install tor), or keep Tor Browser open and pass --tor 127.0.0.1:9150.",
        "There is no clear net mode. Each node gets a circuit of its own, and no name is looked up on this machine.",
        "A node of your own on this machine (--rpc http://127.0.0.1:8545) is asked directly; run that node over Tor too.",
    ]},
    Chapter { topic: "timing", title: "Timing links what amounts do not", lines: &[
        "A deposit followed by a withdrawal minutes later is easy to pair. Let time pass between them.",
        "Do not withdraw at a fixed hour, or right after each deposit.",
        "Insert pending notes in a separate run from the payment that spends them.",
    ]},
    Chapter { topic: "amounts", title: "Amounts are fingerprints", lines: &[
        "Depositing 1.2345 ETH and withdrawing 1.2345 ETH links the two, whatever happens between.",
        "Deposit round amounts. Withdraw different round amounts, in more than one step.",
        "Leave change inside the pool; it is private there.",
    ]},
    Chapter { topic: "addresses", title: "Addresses: keep the public and the private apart", lines: &[
        "Give your nox1 address for private payments: it reveals nothing on chain.",
        "Withdraw to a fresh Ethereum account, never to the one that deposited.",
        "The settle account pays the gas of pool transfers; fund it from a source that never touched the deposit account.",
    ]},
    Chapter { topic: "gas", title: "Gas: what a transaction costs, and when", lines: &[
        "--max-fee-gwei caps what one unit of gas may cost; nothing is signed above it.",
        "--speed slow, normal or fast picks the share of recent tips to pay.",
        "--wait-for-gwei G waits, up to two hours, for the base fee to fall to G before signing.",
        "A pool transfer takes about 3.4 million gas: at 1 gwei that is 0.0034 ETH.",
    ]},
    Chapter { topic: "keys", title: "Keys: the words are the wallet", lines: &[
        "The 24 words open both Ethereum accounts and the private notes. Keep them on paper.",
        "The vault holds them sealed with XChaCha20-Poly1305 under Argon2id (256 MiB, 3 passes).",
        "LØNEWOLF never imports keys: a phrase made elsewhere may have been seen. It restores only its own words.",
        "Notes are sealed to X-Wing keys, a post-quantum hybrid; the Ethereum accounts are secp256k1, as Ethereum requires.",
    ]},
];

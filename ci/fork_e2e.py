#!/usr/bin/env python3
# LØNEWOLF · the NØNOS shielded pool from a terminal
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The whole wallet against a local anvil fork of Ethereum mainnet.

    anvil --fork-url URL --hardfork osaka --chain-id 1 --port 8599
    python3 ci/fork_e2e.py --bin target/release/lonewolf --rpc http://127.0.0.1:8599

Two wallets are made with init (the backup check answered from the words
on screen), the first is funded by anvil, and the run deposits ETH, inserts,
pays the second wallet privately, and both withdraw. Every step must exit 0
and every balance must move by exactly what was asked. Nothing leaves this
machine but reads of the fork.
"""
import argparse, json, os, re, subprocess, sys, tempfile, urllib.request

PASSWORD = "Lw-9f3k!Qz7#xR2v"


def rpc(url, method, params):
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).encode()
    req = urllib.request.Request(url, body, {"content-type": "application/json"})
    reply = json.load(urllib.request.urlopen(req, timeout=120))
    if "error" in reply:
        sys.exit(f"{method}: {reply['error']}")
    return reply["result"]


def init(binary, home):
    """Makes a wallet, answering the backup check from the words it shows."""
    env = dict(os.environ, LONEWOLF_PASSWORD=PASSWORD)
    p = subprocess.Popen([binary, "--no-color", "--home", home, "init"], stdin=subprocess.PIPE,
                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, env=env, bufsize=0)
    words, seen = {}, ""
    while True:
        ch = p.stdout.read(1)
        if not ch:
            break
        seen += ch
        if seen.endswith("press Enter: "):
            if not words and "RECOVERY WORDS" in seen:
                box = seen.split("RECOVERY WORDS", 1)[1].split("paper only", 1)[0]
                words = {int(n): w for n, w in re.findall(r"(\d+)\s+([a-z]+)", box)}
                assert len(words) == 24, f"saw {len(words)} words"
            p.stdin.write("\n")
        m = re.search(r"word (\d+): $", seen)
        if m:
            p.stdin.write(words[int(m.group(1))] + "\n")
            seen += "\n"
    if p.wait() != 0:
        sys.exit(f"init failed:\n{seen}")
    eth = re.search(r"(?i)ethereum\W+(0x[0-9a-fA-F]{40})", seen).group(1)
    settle = re.search(r"(?i)settle\W+(0x[0-9a-fA-F]{40})", seen).group(1)
    full = subprocess.run([binary, "--no-color", "--home", home, "address", "--full"], capture_output=True, text=True, env=env)
    nox1 = re.search(r"(nox1[a-z0-9]{60,})", full.stdout).group(1)
    return eth, settle, nox1


def run(binary, home, url, *args):
    env = dict(os.environ, LONEWOLF_PASSWORD=PASSWORD)
    cmd = [binary, "--no-color", "--home", home, "--rpc", url, "--yes", *args]
    out = subprocess.run(cmd, capture_output=True, text=True, env=env)
    print(f"$ lonewolf {' '.join(args)}  (exit {out.returncode})")
    print("\n".join("    " + l for l in out.stdout.strip().splitlines()[-14:]))
    if out.returncode != 0:
        sys.exit(f"failed:\n{out.stderr}")
    return out.stdout


def main():
    a = argparse.ArgumentParser()
    a.add_argument("--bin", required=True)
    a.add_argument("--rpc", default="http://127.0.0.1:8599")
    o = a.parse_args()
    root = tempfile.mkdtemp(prefix="lonewolf-e2e-")
    ha, hb = os.path.join(root, "a"), os.path.join(root, "b")
    eth_a, settle_a, _ = init(o.bin, ha)
    eth_b, settle_b, nox_b = init(o.bin, hb)
    print(f"wallet a {eth_a} settle {settle_a}\nwallet b {eth_b} settle {settle_b} {nox_b[:20]}…")
    rpc(o.rpc, "anvil_setBalance", [eth_a, hex(10**18)])
    rpc(o.rpc, "anvil_setBalance", [settle_a, hex(10**17)])
    rpc(o.rpc, "anvil_setBalance", [settle_b, hex(10**17)])
    run(o.bin, ha, o.rpc, "doctor")
    run(o.bin, ha, o.rpc, "status")
    run(o.bin, ha, o.rpc, "deposit", "0.01", "eth")
    run(o.bin, ha, o.rpc, "insert")
    run(o.bin, ha, o.rpc, "balance")
    run(o.bin, ha, o.rpc, "send", "0.004", "eth", nox_b)
    run(o.bin, hb, o.rpc, "balance")
    fresh = "0x5A1e000000000000000000000000000000000fEd"
    before = int(rpc(o.rpc, "eth_getBalance", [fresh, "latest"]), 16)
    run(o.bin, hb, o.rpc, "withdraw", "0.004", "eth", fresh)
    got = int(rpc(o.rpc, "eth_getBalance", [fresh, "latest"]), 16) - before
    assert got == 4 * 10**15, f"the recipient got {got} wei, not 0.004 ETH"
    other = "0x5a1E000000000000000000000000000000001fed"
    before = int(rpc(o.rpc, "eth_getBalance", [other, "latest"]), 16)
    run(o.bin, ha, o.rpc, "withdraw", "0.006", "eth", other)
    got = int(rpc(o.rpc, "eth_getBalance", [other, "latest"]), 16) - before
    assert got == 6 * 10**15, f"the recipient got {got} wei, not 0.006 ETH"
    run(o.bin, ha, o.rpc, "balance")
    run(o.bin, ha, o.rpc, "explore", "pool")
    sent = {who: int(rpc(o.rpc, "eth_getTransactionCount", [who, "latest"]), 16)
            for who in (eth_a, settle_a, eth_b, settle_b)}
    assert sent == {eth_a: 1, settle_a: 3, eth_b: 0, settle_b: 1}, f"senders on chain: {sent}"
    print("the deposit accounts sent only the deposit; every pool transfer came from a settle account")
    print("FORK E2E PASSED: init twice, deposit, insert, private send, two withdrawals, settle accounts apart")


main()

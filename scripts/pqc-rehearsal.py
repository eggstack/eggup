"""Staging-only real adapter probe; CA roots are installed only on the disposable Linux runner."""
import contextlib
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import time

adapter, binary = map(lambda p: str(Path(p).resolve()), sys.argv[1:])
print("localhost resolution:", socket.getaddrinfo("localhost", 0, type=socket.SOCK_STREAM), flush=True)

@contextlib.contextmanager
def peer(mode, san):
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp)
        logs = root / "peer.log"
        with logs.open("w") as log:
            proc = subprocess.Popen([binary, temp, mode, san], stdout=log, stderr=log)
            try:
                deadline = time.monotonic() + 10
                while not (root / "port").exists():
                    assert proc.poll() is None and time.monotonic() < deadline, logs.read_text()
                    time.sleep(0.05)
                yield root, logs, int((root / "port").read_text())
            except Exception:
                print(logs.read_text(), flush=True)
                raise
            finally:
                proc.terminate()
                proc.wait(timeout=5)

@contextlib.contextmanager
def installed_ca(root, trust):
    if not trust:
        yield
        return
    # Linux EggFetch reads the real system PEM bundle, not SSL_CERT_FILE.
    # Isolated CI runner only; retain full certificate/hostname verification.
    assert os.environ.get("GITHUB_ACTIONS") == "true"
    dest = f"/usr/local/share/ca-certificates/eggup-pqc-{root.name}.crt"
    try:
        subprocess.run(["sudo", "install", "-m", "644", str(root / "ca.pem"), dest], check=True)
        subprocess.run(["sudo", "update-ca-certificates"], check=True)
        yield
    finally:
        subprocess.run(["sudo", "rm", "-f", dest], check=True)
        subprocess.run(["sudo", "update-ca-certificates"], check=True)

for mode, trust, san, success, expected in [
    ("mixed", True, "ip", True, "X25519MLKEM768"),
    ("classical", True, "ip", True, "X25519"),
    ("hybrid", False, "ip", False, None),
    ("hybrid", True, "wrong", False, None),
]:
    with peer(mode, san) as (root, logs, port), installed_ca(root, trust):
        cmd = [adapter, f"https://127.0.0.1:{port}/", str(root / "artifact"), "success" if success else "failure"]
        subprocess.run(cmd, check=True, timeout=20)
        observed = [line for line in logs.read_text().splitlines() if line.startswith("group=")]
        assert observed == ([f"group={expected}"] * 2 if success else []), observed
        print(f"{mode}/{san}/trusted={trust}: {observed or 'no accepted handshake'}", flush=True)

"""Pinned public-repository cross-process matrix. Run from a trusted checkout."""
from pathlib import Path
import json
import subprocess
import tempfile
from verify_abi import verify
import omega_ipc as ipc

ROOT = Path(__file__).resolve().parents[1]
PINS = json.loads((ROOT / "tools/federation_pins.json").read_text())
ALLOWED = {"Orion-Electron-Alternative", "MPP-OM", "PHP-OM"}

def git(args, cwd):
    return subprocess.check_output(["git", *args], cwd=cwd, timeout=90, text=True).strip()

def main():
    if set(PINS) != ALLOWED:
        raise ValueError("unexpected repositories")
    with tempfile.TemporaryDirectory(prefix="omega-federation-") as work:
        probes = {"Runtimes-OM": verify(ROOT)}
        for name, sha in PINS.items():
            if len(sha) != 40 or any(c not in "0123456789abcdef" for c in sha):
                raise ValueError("expected full commit SHA")
            dest = Path(work) / name
            dest.mkdir()
            git(["init", "-q"], dest)
            git(["fetch", "--depth=1", "https://github.com/Pierreg99/" + name + ".git", sha], dest)
            git(["checkout", "--detach", "FETCH_HEAD"], dest)
            if git(["rev-parse", "HEAD"], dest) != sha:
                raise RuntimeError("pin mismatch")
            probes[name] = verify(dest)
        pairs = 0
        for source, producer in probes.items():
            wire = subprocess.check_output([str(producer), "emit"], timeout=5)
            for target, consumer in probes.items():
                if source == target:
                    continue
                good = subprocess.run([str(consumer), "accept"], input=wire, capture_output=True, timeout=5, check=True)
                assert good.stdout == b"OK\n"
                bad = subprocess.run([str(consumer), "accept"], input=wire[:-1], capture_output=True, timeout=5)
                assert bad.returncode != 0 and not bad.stdout
                worker = consumer.parents[3] / "tools" / "omega_ipc.py"
                assert ipc.exchange(consumer, [wire], worker_path=worker) == [b"OK"]
                pairs += 1
                print(f"{source} -> {target}: accepted hello, rejected truncation")
        assert pairs == 12
        print("12 directed peer pairs verified (plain and authenticated)")

if __name__ == "__main__":
    main()

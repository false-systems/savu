"""Read only the archived file's final ranges and run each case in a fresh process."""
import hashlib
import pathlib
import subprocess
import sys
import tempfile

BODY = 2_439_316
HINT = 524_288
SHA256 = "d09066b254b8314eff29929fc373416e62992f11bcfd2f1ee6763bf43d0e23b5"


def replay(binary, source):
    with open(source, "rb") as stream:
        size = stream.seek(0, 2)
        if size not in (14_779_976_446, BODY + 8):
            raise ValueError("expected the hits file or its final 2,439,324 bytes")
        stream.seek(-BODY - 8, 2)
        body, trailer = stream.read(BODY), stream.read(8)
    if hashlib.sha256(body).hexdigest() != SHA256 or trailer != bytes.fromhex("9438250050415231"):
        raise ValueError("footer or trailer differs from the original q0 record")
    with tempfile.TemporaryDirectory() as work:
        tail = pathlib.Path(work) / "tail.bin"
        tail.write_bytes(body + trailer)
        for policy, cap in [("keep", BODY + HINT), ("clear", BODY)]:
            for limit in [cap, cap - 1]:
                result = subprocess.run([binary, tail, policy, str(limit)], text=True,
                                        stdout=subprocess.PIPE, check=True)
                output = result.stdout.strip()
                expected = "refused before body copy" if limit < cap else f"raw_peak={cap} "
                if expected not in output or not output.endswith("final_raw=0"):
                    raise ValueError(output)
                print(output)


if __name__ == "__main__":
    replay(*sys.argv[1:])

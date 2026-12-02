"""Verify the full file and the independently capped saved footer bytes."""

import hashlib
import json
import os
import pathlib
import sys

FILE_BYTES = 14_779_976_446
FOOTER_BYTES = 2_439_316
ETAG = '"6b028bb94eecf0ff4e6cde62a0f8fa48-829"'
FOOTER_SHA256 = "d09066b254b8314eff29929fc373416e62992f11bcfd2f1ee6763bf43d0e23b5"


def digest(file, size):
    checksum = hashlib.sha256()
    remaining = size
    while remaining:
        block = file.read(min(remaining, 65536))
        if not block:
            raise ValueError("short read while validating file identity")
        checksum.update(block)
        remaining -= len(block)
    return checksum.hexdigest()


def verify(path, etag):
    if etag != ETAG:
        raise ValueError("response ETag differs from the saved file")
    with path.open("rb", buffering=0) as file:
        stat = os.fstat(file.fileno())
        if stat.st_size != FILE_BYTES:
            raise ValueError("full file size differs from the saved record")
        file.seek(-8, os.SEEK_END)
        trailer = file.read(8)
        if trailer != FOOTER_BYTES.to_bytes(4, "little") + b"PAR1":
            raise ValueError("footer trailer differs from the saved record")
        file.seek(-8 - FOOTER_BYTES, os.SEEK_END)
        footer = digest(file, FOOTER_BYTES)
        if footer != FOOTER_SHA256:
            raise ValueError("footer bytes differ from the saved record")
        file.seek(0)
        full = digest(file, FILE_BYTES)
        after = os.fstat(file.fileno())
        if file.read(1) or (after.st_dev, after.st_ino, after.st_size, after.st_mtime_ns) != (
            stat.st_dev, stat.st_ino, stat.st_size, stat.st_mtime_ns
        ):
            raise ValueError("file changed while verifying")
        return {
            "bytes": stat.st_size,
            "etag": etag,
            "sha256": full,
            "footer_bytes": FOOTER_BYTES,
            "footer_sha256": footer,
            "trailer_hex": trailer.hex(),
            "device": stat.st_dev,
            "inode": stat.st_ino,
            "mtime_ns": stat.st_mtime_ns,
        }


if __name__ == "__main__":
    print(json.dumps(verify(pathlib.Path(sys.argv[1]), sys.argv[2]), indent=2))

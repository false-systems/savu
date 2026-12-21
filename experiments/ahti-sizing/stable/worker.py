"""Use an independent memory-backed file for the fixed resident charge."""
import os
from pathlib import Path
import runpy
from unittest.mock import patch


def backing(*, dir, buffering):
    return os.fdopen(os.memfd_create("sizing-background"), "w+b", buffering=buffering)


if __name__ == "__main__":
    with patch("tempfile.TemporaryFile", backing):
        runpy.run_path(str(Path(__file__).resolve().parents[1] / "worker.py"), run_name="__main__")

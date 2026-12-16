"""Loopback-only, authenticated Ahti deployment for the Savu experiment."""
from pathlib import Path
import http.client
import json
import os
import secrets
import socket
import subprocess
import sys
import time
import tomllib

TARGET = Path(__file__).resolve().parent / "target"
INSTANCE = TARGET / "instance"
CONFIG = INSTANCE / "ahti.toml"
TRACE = INSTANCE / "memory.csv"
ENABLE = TRACE.with_suffix(".enabled")
UNIT = "savu-ahti-local.service"
MIB = 1 << 20


def config():
    return tomllib.loads(CONFIG.read_text())


def request(sql, slow=False):
    cfg = config()
    conn = http.client.HTTPConnection("127.0.0.1", cfg["http_port"], timeout=75)
    conn.connect()
    if slow:
        conn.sock.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, 32768)
    token = cfg["auth"]["principals"][1]["token"]
    conn.request("POST", "/api/v1/query", json.dumps({"sql": sql}),
                 {"Authorization": f"Bearer {token}", "Content-Type": "application/json"})
    response = conn.getresponse()
    if response.status != 200:
        conn.close()
        raise RuntimeError(f"HTTP SQL status {response.status}")
    return conn, response


def read(pair):
    conn, response = pair
    try:
        return json.loads(response.read())
    finally:
        conn.close()


def scalar(sql):
    data = read(request(sql))
    if data["row_count"] != 1:
        raise ValueError("unexpected row count")
    return int(data["rows"][0]["n"])


def count():
    return scalar("SELECT COUNT(*) AS n FROM occurrence")


def ready():
    conn = http.client.HTTPConnection("127.0.0.1", config()["http_port"], timeout=2)
    try:
        conn.request("GET", "/readyz")
        return conn.getresponse().status == 200
    except OSError:
        return False
    finally:
        conn.close()


def group():
    path = subprocess.check_output(["systemctl", "--user", "show", UNIT, "-p", "ControlGroup", "--value"],
                                   text=True).strip()
    if not path.endswith("/"+UNIT):
        raise RuntimeError("no dedicated unit")
    root = Path("/sys/fs/cgroup") / path.lstrip("/")
    if int((root/"memory.max").read_text()) != 1024*MIB or int((root/"memory.swap.max").read_text()) != 0:
        raise RuntimeError("incorrect cgroup limits")
    return root


def prepare():
    INSTANCE.mkdir(mode=0o700, exist_ok=True)
    if CONFIG.exists():
        return
    if any(INSTANCE.iterdir()):
        raise RuntimeError("expected an empty directory")
    admin, writer = secrets.token_hex(32), secrets.token_hex(32)
    with CONFIG.open("x") as f:
        f.write(f'''bind_address = "127.0.0.1"
data_dir = "./data"
http_port = 18080
flight_port = 18052

[ingest]
grpc_port = 18051

[query]
max_memory_mb = 256
max_spill_mb = 0
max_result_rows = 150000
max_concurrent = 4
timeout_secs = 60

[storage]
record_rollover_target_bytes = 201326592
hot_max_bytes = 268435456

[auth]
enabled = true

[[auth.principals]]
token = "{admin}"
producer_id = "ahti.schema-admin"
authenticated_subject = "urn:principal:ahti.schema-admin"
allowed_namespaces = ["ahti"]
schema_admin = true

[[auth.principals]]
token = "{writer}"
producer_id = "example"
authenticated_subject = "example"
allowed_namespaces = ["example"]
schema_admin = false
''')


def start():
    prepare()
    for port in (18080, 18051, 18052):
        with socket.socket() as test:
            test.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            test.bind(("127.0.0.1", port))
    subprocess.run(["systemd-run", "--user", "--collect", "--unit="+UNIT,
                    "--working-directory="+str(INSTANCE), "-p", "MemoryMax=1G", "-p", "MemorySwapMax=0",
                    "-p", "UMask=0077", "-p", "TimeoutStopSec=90s", "-p", "NoNewPrivileges=yes",
                    "/usr/bin/env", "-i", "PATH=/usr/bin:/bin", "TOKIO_WORKER_THREADS=4",
                    "RUST_LOG=warn", "SAVU_TRACE="+str(TRACE), str(TARGET/"ahti"),
                    "serve", "--config", str(CONFIG)], check=True)
    for _ in range(120):
        if ready():
            group()
            print("Ready on http://127.0.0.1:18080, gRPC 18051, Flight SQL 18052")
            return
        time.sleep(0.25)
    raise RuntimeError("Ahti did not become ready")


def append(first, rows):
    cfg = config()
    admin, writer = cfg["auth"]["principals"]
    env = {"SAVU_WRITER": writer["token"]}
    if first == 0:
        env["SAVU_ADMIN"] = admin["token"]
    accepted = subprocess.check_output([TARGET/"savu_load", str(cfg["ingest"]["grpc_port"]),
                                        str(first), str(rows)], env=env, text=True, timeout=300)
    if int(accepted) != rows:
        raise ValueError("incomplete append")


if __name__ == "__main__":
    os.umask(0o077)
    cmd = sys.argv[1]
    if cmd == "start":
        start()
    elif cmd == "status":
        group()
        print("ready", ready(), "rows", count())
    elif cmd == "seed":
        group()
        if count() != 0:
            raise RuntimeError("seed needs a fresh store")
        append(0, 65536)
        if count() != 65536:
            raise RuntimeError("incorrect seed count")
        print("Seeded 65,536 occurrences")
    elif cmd == "query":
        print(scalar("SELECT COUNT(DISTINCT record_id) AS n FROM occurrence"))
    elif cmd == "stop":
        subprocess.run(["systemctl", "--user", "stop", UNIT], check=True)
    else:
        raise SystemExit("use start, status, seed, query or stop")

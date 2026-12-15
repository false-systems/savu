"""Two clients share a finite host. Predict reservations without choosing a winner."""
from enforce import case
from experiment import cli, forecast


def pair(name, mode, groups=229376, batch=4096, loose=False):
    a = (case(name + "-first", 65536, 2048, "exact", domain=120000) if loose
         else case(name + "-first", groups, batch, "exact"))
    b = case(name, groups, batch, "exact")
    first, second = a["plan"], b["plan"]
    held, reply = first["response_bound"], second["response_bound"]
    payload = 2*a["job"]["input"]["rows"]
    budget = second["total"] + dict(short=held-1, exact=held, early=held,
                                    race=held, payload=payload, floor=-1)[mode]
    before = 0 if mode == "early" else held
    count = 2 if mode == "race" else 1
    assert first["total"] <= budget
    assert count == 1 or budget < before + second["total"] + reply
    winners = int(before + second["total"] <= budget)
    released = winners * reply
    retry = None
    if winners < count:
        retry = "complete" if released + second["total"] <= budget else "refused"
    clients = released + reply * (retry == "complete")
    balances = dict(held=held, before=before, after=before+released, released=released,
                    clients=clients, after_retry_drop=released, final_reserved=0)
    setup = dict(first=a["job"]["input"], release_early=mode == "early", contenders=count)
    job = dict(b["job"], handoff=setup, budget=budget)
    return dict(job=job, grant=dict(budget=budget), first_plan=first, plan=second,
                first_buffers=a["capacities"], buffers=b["capacities"],
                winners=winners, retry=retry, balances=balances)


def schedule(binary):
    cases = [
        pair("one-short", "short"),
        pair("exact", "exact"),
        pair("early", "early"),
        pair("two-for-one", "race"),
        pair("payload-only", "payload", loose=True),
        pair("loose-exact", "exact", loose=True),
        pair("larger-winner", "race", loose=True),
        pair("below-floor", "floor", loose=True),
        pair("small-short", "short", 114688, 2048),
        pair("small-race", "race", 114688, 2048),
        pair("large-race", "race", 458752, 8192),
    ]
    for c in cases:
        for i, p in [(c["job"]["handoff"]["first"], c["first_plan"]),
                     (c["job"]["input"], c["plan"])]:
            if forecast(binary, i) != dict(classification="estimated", plan=p):
                raise ValueError(f"forecast mismatch for {i['id']}")
    return cases


def check(c, out):
    job = c["job"]
    setup = job["handoff"]
    budget = job["budget"]
    if (out["host_limit"] != budget or out["plan"] != c["plan"] or
            out["first_plan"] != c["first_plan"]):
        raise ValueError("forecast or budget changed")
    attempts = out["attempts"]
    if len(attempts) != setup["contenders"]:
        raise ValueError("missing contender")
    failures = []
    for field, charge in c["balances"].items():
        if out[field] != charge or not 0 <= out[field] <= budget:
            failures.append(field)

    def verify(label, record, inputs, plan, buffers, prior):
        if record["outcome"] == "refused":
            if record["steps"] != dict(factory=0, rows=0, executions=0, encodes=0):
                failures.append(label + " constructed after refusal")
            return 0
        if record["outcome"] != "complete":
            raise ValueError("invalid outcome")
        rows = inputs["rows"]
        if record["steps"] != dict(factory=1, rows=rows, executions=1, encodes=1):
            failures.append(label + " execution count")
        charge = prior + plan["total"]
        if charge > budget or any(record[k] != charge
                                  for k in ("at_factory", "at_output", "at_encode")):
            failures.append(label + " reservation")
        expected = dict(buffers, engine_limit=plan["engine_pool"], work_grant=plan["work"],
                        response_grant=plan["response_bound"], response_bytes=2*rows)
        for k, v in expected.items():
            if record[k] != v:
                failures.append(label + " " + k)
        if not 0 < record["work_peak"] <= out["total_peak"]:
            raise ValueError("invalid cumulative allocator peak")
        return 1

    if not verify("first", out["first"], setup["first"], c["first_plan"], c["first_buffers"], 0):
        failures.append("first refused")
    args = job["input"], c["plan"], c["buffers"]
    winners = sum(verify(f"thread-{i}", r, *args, c["balances"]["before"])
                  for i, r in enumerate(attempts))
    if winners != c["winners"]:
        failures.append("winners")
    retry = out["retry"]
    if retry is not None:
        verify("retry", retry, *args, c["balances"]["released"])
        retry = retry["outcome"]
    if retry != c["retry"]:
        failures.append("retry")
    peak = out["isolation"]["peak"]
    if not 0 < out["first_cgroup_peak"] <= out["wave_cgroup_peak"] <= peak:
        raise ValueError("invalid cumulative cgroup peak")
    if out["total_peak"] > budget:
        failures.append("shared allocator peak")
    return dict(id=job["input"]["id"], failures=failures, budget=budget,
                before=out["before"], contenders=len(attempts), winners=winners,
                after_release=out["released"], retry=retry, clients=out["clients"],
                rust_peak=out["total_peak"], cgroup_peak=peak, physical_minus_budget=peak-budget)


if __name__ == "__main__":
    cli(schedule, check)

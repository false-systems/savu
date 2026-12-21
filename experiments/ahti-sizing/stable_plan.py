"""Additional store with fixed resident increments, separate from the cache sweep."""
from sizing import HERE, plan

STABLE = HERE / "stable"
# One complete four-policy block per increment, reusing the original order.
PLAN = tuple((policy, (sizes, target-64, arm)) for policy, (sizes, target, arm) in plan(1)[:12])


def shift(row, offset):
    """Translate only shmem, leaving total charge and file bytes unchanged."""
    row["idle"][4] += offset
    for point in row["trace"]:
        point[4] += offset
    for fill in row["moves"][::2]:
        fill["baseline"][4] += offset
        for seq in fill["observations"]:
            for point in seq:
                point[4] += offset
        for pair in fill["brackets"]:
            for point in pair:
                point[5] += offset

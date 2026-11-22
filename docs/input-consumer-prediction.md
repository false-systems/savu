# Input-consumer predictions: not frozen

Status: blocked before implementation or experimental freeze. No sampled run
is authorized by this file. No checker, schedule or new binary hash exists.

The [source derivation](input-consumer-derivation.md) establishes an incompatibility
between the requested admission split and the retained input construction peak.
It does not supply a complete input-consumer envelope.

| Requested prediction | Source-only status | Run verdict |
|---|---|---|
| a: varying Utf8 16M at 4 GiB | Query charge 3334485068 is exact conditional arithmetic. Input charge is at least 896007748. Combined charge plus 64 MiB margin is at least 4297601680; metadata excluded. This exceeds the limit by at least 2634384. Full input charge remains unknown. | Not attempted |
| b: lowered limit, first refuses and second admits | No such shared limit exists with unchanged input construction and retained peaks: the second variant's lower bound already exceeds the first variant's 4293469751 total-with-margin by 4131929. Required split is contradicted by conditional source arithmetic, not by a run. | Not attempted |
| c: COUNT capacity boundaries | Not frozen. No variant-2 implementation or measured comparison. | Not attempted |
| d: cancellation and two retirements | Not frozen. Input/query lifetime ordering is not validated for an implementation. | Not attempted |
| e: input charge before query registration | Not frozen. Payload grant ordering is known; full input metadata needs coverage. No numerical input step established. | Not attempted |
| f: per-consumer retirement counters | Not frozen. Exact allocator after-drop totals cannot be inferred from named payload bytes alone. | Not attempted |

These source byte counts have no allocator baseline subtraction. They describe
owned data-buffer storage and the ledger's charge. The old report's pre-input
baseline and counter bounds remain historical evidence only. No new baseline,
retirement interval, control capacity freeze or sampled-peak comparison is claimed.

The query's fixed part stays 2097152 bytes. No input fixed part has been chosen.
The impossibility lower bound holds for every nonnegative input fixed part that
covers the overlapping input payload. No tolerances, margin or construction
were tuned to make the requested split fit.

# Fixed slot budgets, exploratory local comparison

Use the IOx PerQueryMemoryPool from influxdata/influxdb at
185688a5a813016c0d26ec10abbad2ca770670ed and the existing paired
DataFusion 55.2.0 SQL fixture. Use two slots, a central GreedyMemoryPool
of total capacity minus twice the slot amount, and an unpartitioned control.
Check central balance against the sum of positive excesses on every change.
Fail on a wrong SQL result, an untyped refusal, a leak, or a hold timeout.

For 14 MiB use 0, 2, 4 and 6 MiB per slot. For 18 and 22 MiB use
0, 4 and 7 MiB per slot. In each case run serial N then D, held N
during D, and both concurrent thread assignments. Keep all race outcomes.
Use the known isolated D peak of 11,567,104 bytes for the prediction.
With a finished peer, D should fit when total minus one slot is at least
that peak. At 18 MiB sweep the slot through 7,307,263, 7,307,264 and
7,307,265 bytes in serial mode. Expect success, success, refusal.
When N holds its full 7,897,088 bytes and both demands exceed their slots,
expect both to fit only at 22 MiB. No time, generality or server claims.

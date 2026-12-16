# Can we forecast the next batch from a live charge reading?

This is a separate follow-up motivated by the completed 108 services.
It cannot rescue the original forecast. Freeze the same binary and a
new schedule. Use three passes with 224, 448 and 896 batches and new
controls two batches below each edge, both worker counts and both
lifetimes. Use the same warm wave and peer coordination. Keep all 72
fresh services, stop on invalid data and do not retry misses.

Before the last large batch the controller knows the peer lifetimes.
Predict the change in cgroup charge as 17 bytes per new table bucket
when the table doubles, zero otherwise. The capacity after k batches
is the next power of two covering ceil(8(1024k+1)/7). Ignore 16 bytes
of table padding at this resolution. This size is fixed before running.
Add that increment to the current reading immediately before the final
batch. Predict the cumulative peak as the larger of that sum and the
peak already observed at the same checkpoint.

Test absolute error within 1 MiB per service for the subsequent current
reading. This tolerance is four times the largest exploratory error,
chosen before these new runs. Also score the cumulative boundary peak
and service peak, counting every underestimate separately. Use the
original trace, overlap and grant checks. No bound or admission claim.

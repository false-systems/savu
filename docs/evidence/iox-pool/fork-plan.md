# Follow-up on the IOx fork

The 64 MiB isolated calibration on DataFusion 52.5.0 recorded 7,897,152
and 11,567,168 bytes. Both peaks are 64 bytes above the archived 55.2.0
fixture. Before running the comparison, move the predicted 18 MiB cutoff
down by 64 to 7,307,200 bytes. Expect the same three outcomes there,
and add a fourth serial row at the original 7,307,264-byte allowance.
Expect refusal on that fourth row. Otherwise keep the original matrix.

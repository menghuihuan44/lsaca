# v3.0.0 same-host A/B evidence

Release: 3.0.0 (commit c12f915). Reference: 2.8.0 built from tag `b1022f2`.

Method: each of the 26 executed workloads was built once with each compiler,
then run alternately for 12 measured samples per compiler; three alternating
fresh-cache cold builds per compiler were also timed. Outputs were compared
between the two builds before timing. The raw data is `paired-ab.json`.

- median runtime ratio (3.0.0 / 2.8.0): 1.0035
- mean runtime ratio: 1.0034
- median cold-compile ratio: 1.0097
- largest cold-compile ratio: 1.1214
- workloads outside the 10% runtime band: string_build, vec_ref_views
- cold-compile workloads above 20%: none

Generated C was byte-identical for all 26 executed workloads except the
runtime format file, whose only change is the initial 8-byte capacity used by
`format!`. The `string_build` ratio of 0.845 is the intended effect of that
change; the `vec_ref_views` first-pass ratio of 1.160 reversed to 0.972 in a
40-run recheck, so it is recorded as host jitter rather than a code regression.

The official matrix for 3.0.0 is in `latest.json` / `latest.md`; its median
lsaca/C ratio is 1.23x, inside the 1.3x target.

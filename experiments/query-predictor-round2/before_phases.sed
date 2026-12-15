# Apply after each study's own baseline substitutions. Keep expected hashes intact.
s@  experiments/query-predictor-round2/\(Cargo\.toml\|Cargo\.lock\)$@  docs/evidence/query-execution-phases/baseline/\1.txt@
s@  experiments/query-predictor-round2/examples/enforce/\(main\|parallel\|sustained\).rs$@  docs/evidence/query-execution-phases/baseline/\1.rs.txt@
s@  sykli\.@  docs/evidence/query-execution-phases/baseline/sykli.@

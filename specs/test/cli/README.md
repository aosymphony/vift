# vmcs — the CLI scenario suite

- `scenarios.tab` is the table: one row per scenario, with its tier (a single command, or a journey).
- `scripts/aoex.sh vmcs test cli all` runs them, one sandbox each, reporting by name; exit 77 from a case means SKIP.
- Scenarios are workflows: `wf/<name>.yaml` is the scenario.
- Every scenario runs in its own `$CASE_TMP` with a scratch AO_HOME and AO_DATA (ao-util's lib.sh); run the suite with both set to a scratch directory, never against the live estate.
- In phase P0 `aoex vmcs` writes nothing but its messages; no scenario touches a platform or a workload.

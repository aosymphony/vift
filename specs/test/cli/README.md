# vift — the CLI scenario suite

- `scenarios.tab` is the table: one row per scenario, with its tier (a single command, or a journey).
- `scripts/aoex.sh vift test cli all` runs them, one sandbox each, reporting by name; exit 77 from a case means SKIP.
- Scenarios are workflows: `wf/<name>.yaml` is the scenario.
- `rights` is a script (`rights.sh`), not a workflow: it proves the access check of a call by its account — a workflow's step is admitted by its run. It needs `aoex` and `aoex usrm` beside `aoex-vift`, else it skips.
- `events` and `rights` run against a stand-in `aoex` (`fixtures/stand-in-aoex.sh`: the inventory's and the members' answers from files); `events-members` asks the real vvft and vcft for their own records of the case's estate.
- Every scenario runs in its own `$CASE_TMP` with a scratch AO_HOME and AO_DATA (ao-util's lib.sh); run the suite with both set to a scratch directory, never against the live estate.
- No scenario touches a platform or a workload.

# actr — the CLI scenario suite

`scenarios.tab` is the table: one row per scenario, with its tier (single
command, or a journey). `scripts/aoex.sh actr test cli all` executes them, one
sandbox each, reporting by name — exit 77 from a case means SKIP.

Scenarios are WORKFLOWS: `wf/<name>.yaml` is the scenario, and the shell
half is a thin launcher. Every scenario runs in its own `$CASE_TMP` with a
scratch AO_HOME and AO_DATA (ao-util's lib.sh). `aoex actr` writes nothing;
`lab check` runs the lab's check command, which the lab-grading scenario
points at a stand-in `aoex` in its own work directory (`--aoex`), so no
installed family is touched. The check of the catalogue against the fleet
is a cargo test (`actr-lib`, the_embedded_catalogue_checks_clean_against_the_fleet),
run where the checkouts sit side by side.

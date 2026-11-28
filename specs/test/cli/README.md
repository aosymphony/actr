# actr — the CLI scenario suite

`scenarios.tab` is the table: one row per scenario, with its tier (single
command, or a journey). `scripts/aoex.sh actr test cli all` executes them, one
sandbox each, reporting by name — exit 77 from a case means SKIP.

Scenarios are WORKFLOWS: `wf/<name>.yaml` is the scenario, and the shell
half is a thin launcher. Every scenario runs in its own `$CASE_TMP` with a
scratch AO_HOME and AO_DATA (ao-util's lib.sh). `aoex actr` writes nothing;
`check lab` runs the lab's check command, which the lab-grading scenario
points at a stand-in `aoex` in its own work directory (`--aoex`), so no
installed family is touched. `check` is shown by the catalogue-check
scenario with a small catalogue (`--catalogue`) and a small fleet of its own
in the work directory — clean against a fleet of checkouts and against an
installation, a broken anchor and a removed parameter named with exit 1;
the shipped catalogue against the whole fleet is a cargo test (`actr-lib`,
the_embedded_catalogue_checks_clean_against_the_fleet), run where the
checkouts sit side by side.

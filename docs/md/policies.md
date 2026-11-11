---
kind: reference
topic: policies
---

# ACTR policies

*The stored, named parameters of AO Academy customer training. ACTR's policies are the fleet's parameter policies (ao-clap `policy-lib`), the same model, store and precedence as in [every family](../../../ao-ao/docs/md/policies.md#parameter-policies-in-every-family); the family has no entry policies and no governance file of its own.*

## Parameter policies

- The commands a policy may be set for: `check`, `curriculum`, `lab`, `video`.
- Only `check` has parameters a policy holds: `--fleet-root`, `--output`, `--workflow`, `--workload`.
- The other commands are subcommand-first verbs; a policy of one holds no parameter, and a parameter given is refused (`unknown key … not a parameter of <command>`).

```sh
aoex actr policy set --command check --name check --output json   # change check's default policy (merged)
aoex actr policy get --command check --name check
```

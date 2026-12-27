---
kind: reference
topic: policies
---

# ACTR policies

*The stored, named parameters of AO Academy customer training. ACTR's policies are the fleet's parameter policies (clap `policy-lib`), the same model, store and precedence as in [every family](../../../ao/docs/md/policies.md#parameter-policies-in-every-family); the family has no entry policies and no governance file of its own.*

## Parameter policies

- A policy may be set for every command of the family except the policy commands themselves; `aoex actr set policy --help` lists them, each with the parameters its policy holds.
- `--command` takes the whole name of the command: `--command "list curricula"`.
- The command's own name is its default policy; a parameter the command does not have is refused.

```sh
aoex actr set policy --command check --name check --output json   # change check's default policy (merged)
aoex actr get policy --command check --name check
```

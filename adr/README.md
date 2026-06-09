# Architecture Decision Records

Use this folder for decisions that should still make sense months from now.

## Naming

Use sequential numbering and a kebab-case slug:

```text
adr/0001-command-execution-boundary.md
adr/0002-config-file-format.md
```

## When to Add an ADR

- The choice affects project structure or user data safety.
- The decision changes how Wine, SteamCMD, prefixes, or game installs are managed.
- Future contributors would otherwise need to rediscover the trade-off.

Copy `adr-template.md` to the next numbered file and fill in every section.

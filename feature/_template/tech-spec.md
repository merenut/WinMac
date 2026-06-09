# Tech Spec - [Unit title]

**AIDLC phase:** Design

## Overview

| Field | Value |
|-------|-------|
| Unit / scope | [One independently implementable slice] |
| Feature | [Link to feature folder and issue/request] |
| Product Spec | [Link to `product-spec.md`] |
| Status | Draft / In review / Approved for build |
| Created | YYYY-MM-DD |
| Last updated | YYYY-MM-DD |

## Context

### Summary

[What we are building in engineering terms.]

### Existing System

- Repo layout:
- Relevant ADRs:
- Similar code or patterns:

### Out of Scope

- [What this unit will not solve]

## Design

### Command Behavior

[CLI syntax, dry-run output, external process invocation, and error handling.]

### Configuration

| Setting | Source | Default | Notes |
|---------|--------|---------|-------|
| [name] | env / flag / file | [value] | [notes] |

### Filesystem Impact

[Paths read, written, created, or intentionally left untouched.]

## Acceptance Criteria

- [ ] [Reviewable condition]
- [ ] [Reviewable condition]

## Testing Approach

| Layer | What We Prove | Notes |
|-------|---------------|-------|
| Unit | [Argument parsing / command construction] | [How] |
| Integration | [Optional external process behavior] | [Use dry-run unless explicit] |
| Manual | [User scenario] | [Command or notes] |

## Rollout and Operations

### Rollout

[How users adopt this safely.]

### Observability

[Logs, command output, or diagnostics.]

### Rollback

[How to undo config, install, or docs changes.]

## Risks and Open Questions

| Risk / Question | Mitigation or Owner |
|-----------------|---------------------|
| [risk] | [mitigation] |

## Change History

| Date | Changes |
|------|---------|
| YYYY-MM-DD | Initial draft |

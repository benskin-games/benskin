---
status: proposed
date: 2026-12-22
decision-makers: Stephane Segning
---

# Keep every generated file out of git

**Decision:** No generated file enters git, lock files and installed skills included. Output
goes to GitHub releases. Exact versions written by hand pin the tools.

## Considered Options

| Option | Good | Bad |
|---|---|---|
| **No generated file at all** | One simple rule; small repositories; every diff is readable | Indirect Rust dependencies can change between two builds |
| Allow lock files only | Builds repeat exactly; a changed dependency shows in a diff | The rule has an exception; lock files make noise in reviews |
| Git LFS for assets | Assets sit beside the code | Quotas; generated files are in git after all |

Chosen because the team wants a rule without exceptions.

## Consequences

* Good: a machine checks the rule in every repository.
* Bad: a new release of an indirect dependency can break or taint a build without a diff.
* Each daily release keeps the `Cargo.lock` it was built with, so an old build can be repeated.
* This overrides the advice of `aa-ssdlc` to commit `skills-lock.json` and installed skills.

## Confirmation

`just guard` runs `check-vcs.mjs` on every pull request.

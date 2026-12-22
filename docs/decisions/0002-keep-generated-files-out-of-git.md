---
status: proposed
date: 2026-12-22
decision-makers: Stephane Segning
---

# Keep build output out of git

**Decision:** No build output enters git, lock files and installed skills included. Builds go to
GitHub releases. Images, 3D models and sounds enter git once a person has chosen them, even when
an AI made them. Exact versions written by hand pin the tools.

## Considered Options

| Option | Good | Bad |
|---|---|---|
| **No build output, chosen media allowed** | One simple rule; the art sits beside its recipe | Indirect Rust dependencies can change between two builds |
| Allow lock files only | Builds repeat exactly; a changed dependency shows in a diff | The rule has an exception; lock files make noise in reviews |
| Media in releases only | Small repositories | Slow to review; agents in the cloud cannot make releases |
| Git LFS for media | Small clones | Quotas; one more tool to install |

Chosen because an AI never makes the same image twice, so its output is source, not build output.

## Consequences

* Good: a machine checks the rule in every repository.
* Bad: git keeps each version of a media file for ever. Only chosen files enter, 10 MB at most.
* Bad: a new release of an indirect dependency can break or taint a build without a diff.
* Each daily release keeps the `Cargo.lock` it was built with, so an old build can be repeated.
* This overrides the advice of `aa-ssdlc` to commit `skills-lock.json` and installed skills.

## Confirmation

`just guard` runs `check-vcs.mjs` on every pull request.

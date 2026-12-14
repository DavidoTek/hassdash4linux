# Project plan

These documents are the shared, version-controlled contract between the humans and the coding agents working on this repository: what we build, how, why, and the evidence that it exists.
They are living documents: every change to the code updates them in the same commit.
Start with [product.md](product.md), then [roadmap.md](roadmap.md).

## Map

- [product.md](product.md): problem, users, goals, non-goals, constraints, assumptions.
- [roadmap.md](roadmap.md): milestones, exit criteria, and the implementation order of features.
- [tech-stack.md](tech-stack.md): each technology we use, what for, and why.
- [architecture/](architecture/README.md): components, folder structure, dependency rules, key flows, cross-cutting concerns, shared helpers; per-component documents where internals are non-obvious.
- [coding-standards.md](coding-standards.md): conventions, when to use a library and when to write code, testing policy.
- [security.md](security.md): security profile, threats, and mandatory controls.
- [glossary.md](glossary.md): domain terms; use them consistently in code, UI and docs.
- [features/](features/README.md): one file per feature with acceptance criteria, evidence, and history.
- [decisions/](decisions/README.md): one file per significant decision with context, options, decision, and consequences. Open questions are decisions with `status: proposed`.

## Where each fact lives

Each fact has one home; everywhere else links to it.

- Build, test and run commands: `AGENTS.md`.
- What a feature does and how we know it works: its feature file.
- Feature status: the feature's front matter, not the index.
- Order of work: `roadmap.md`.
- Why something is the way it is: a decision file, cited by ID.
- Exact dependency versions: the manifest and lockfile; `tech-stack.md` names major versions only.
- User-visible change history: `CHANGELOG.md`. Per-feature history: the feature file. Everything else: `git log`.

## Conventions

### IDs and file names

- Features are `F-xxxx`, decisions `D-xxxx`, where `xxxx` is 4 random characters from `[a-z0-9]`.
  Random IDs let parallel branches add files without colliding, which sequential numbers can't.
- Generate one with `python3 -c "import secrets as s;print(''.join(s.choice('abcdefghijklmnopqrstuvwxyz0123456789') for _ in range(4)))"` (or any random source) and make sure `ls docs/plan/features docs/plan/decisions | grep -- -<id>-` prints nothing.
- Never renumber, reuse, or delete an ID; retired items keep their file with a final status.
- File name: `<ID>-<slug>.md`, where the slug is the kebab-case title at creation time. The slug never changes; references use the ID.
- Refer to features and decisions by ID in prose (`F-7k2m`), so `grep -r F-7k2m` finds every mention.

### Front matter

Feature and decision files start with simple YAML front matter: scalars and inline lists only (`depends_on: [F-7k2m, F-a3c9]`).
The `_template.md` in each folder defines the fields.

- Feature `status`: `planned` → `in-progress` → `done`; `deprecated` when retired.
- Feature `priority`: `must`, `should`, `could`.
- Decision `status`: `proposed` → `accepted` or `rejected`; `accepted` → `superseded`.
- Decision `decided_by`: `human` or `agent`.

### Writing

- Keep it short; link instead of repeating.
- Be concrete: "shall", numbers, names. Mark unconfirmed premises with `Assumption:`.
- One sentence per line, so diffs and merges stay small.
- Ordered lists use `1.` for every item, so inserting a step doesn't renumber the rest.
- Collections (terms, technologies, components, threats) are `###` entries sorted alphabetically; insert new entries in sorted position rather than at the end.
- Avoid tables for content that changes; a changed cell rewrites the whole row.
- Code references are repo-relative paths with an optional symbol, `` `src/booking/service.py::cancel_booking` ``, never line numbers.
- Diagrams are Mermaid code blocks.

### Changing things

- Accepted decisions are immutable. To change course, write a new decision with `supersedes: [D-old]`, then set the old one to `status: superseded` and `superseded_by: [D-new]`.
- Acceptance criteria keep their numbers forever; a removed criterion is struck through with the date and reason.
- `.gitattributes` sets `merge=union` for `CHANGELOG.md` and both index files, so parallel additions merge automatically. After such a merge, check those files for duplicated lines.

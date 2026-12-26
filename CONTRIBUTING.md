# Contributing to Repro

Thank you for helping. This page explains how a change gets from your computer into Repro: the branch, the checks and the pull request.

For a bug fix or a small improvement, open a pull request. For a new kind of failure, a new command or anything that changes the output, open an issue first so we can agree on the approach before you write the code.

## One branch per change

Nobody pushes to `main`, including maintainers. Every change gets its own branch, named after the fix or feature it holds:

```text
<type>/<what-it-does>
```

| Type | For | Example |
| --- | --- | --- |
| `fix` | A bug in Repro | `fix/merge-drops-default-export` |
| `feat` | Something new Repro can do | `feat/pnpm-lockfile` |
| `perf` | The same result, faster | `perf/reuse-tsc-server` |
| `test` | Tests only | `test/vitest-workspace` |
| `refactor` | Code that moves or changes shape, with the same behavior | `refactor/split-oracle-kinds` |
| `docs` | The README, the docs pages or the agent skill | `docs/scan-non-interactive` |
| `site` | The website, apart from its docs pages | `site/why-section` |
| `ci` | Workflows and release scripts | `ci/cache-cargo` |
| `chore` | Dependencies and housekeeping | `chore/update-next` |

Use lowercase letters, digits and hyphens after the slash. When the change closes an issue, you can put its number first: `fix/42-merge-drops-default-export`. A pull request from a branch with another name fails the **Branch name** check.

Keep a branch to one change. Two fixes are two branches and two pull requests, even when they are small.

## The workflow

1. **Get the code.** Fork the repository on GitHub and clone your fork. If you have write access, clone `Mantitup-Org/repro` directly.

   ```sh
   git clone https://github.com/<you>/repro.git
   cd repro
   git remote add upstream https://github.com/Mantitup-Org/repro.git
   ```

2. **Turn on the Git hooks**, once per clone. This needs Node.js. From the top of the repository:

   ```sh
   npm install
   ```

   See [Git hooks](#git-hooks) for what they check.

3. **Start from an up-to-date `main`.**

   ```sh
   git switch main
   git pull upstream main
   git switch -c fix/merge-drops-default-export
   ```

4. **Make the change, with a test.** A bug fix comes with a test that fails without it. Unit tests sit beside the code; tests that run the finished program are in `tests/`.

5. **Run the checks** below until they pass.

6. **Push your branch and open a pull request** against `main`.

   ```sh
   git push -u origin fix/merge-drops-default-export
   ```

7. **Keep it current.** If `main` moves on, update your branch with `git pull --rebase upstream main` and push again with `git push --force-with-lease`. Don't merge `main` into your branch.

## Git hooks

`npm install` at the top of the repository sets up [Husky](https://typicode.github.io/husky/) hooks in `.husky/`. They stop the common mistakes before they reach GitHub:

| When | The hook refuses |
| --- | --- |
| `git commit` | A commit on `main` |
| `git commit` | Files that still contain conflict markers: `<<<<<<<`, `=======` or `>>>>>>>` |
| `git merge` | A merge into `main` |
| `git push` | A push to `main`, including deleting or force-pushing it |
| `git push` | A branch whose name does not follow [One branch per change](#one-branch-per-change) |
| `git push` | A branch that conflicts with the latest `main` |

The last check fetches `main`, from `upstream` when you have one, and tries the merge without touching your files. If it finds conflicts, it lists the files and the commands to fix them: rebase onto `main`, resolve each file, then push with `git push --force-with-lease`. If the branch's pull request was already squash-merged, start a new branch from `main` instead of rebasing the old one.

`npm install` also sets three Git settings for this clone only:

- `pull.ff only`: `git pull` never makes a merge commit. When your branch and the remote have both moved, it stops so you can rebase instead.
- `merge.conflictStyle zdiff3`: conflicts also show the original lines, which makes them easier to resolve.
- `fetch.prune true`: branches deleted on GitHub disappear from your list.

The conflict check needs Git 2.38 or later; with an older Git it is skipped with a warning. The hooks are a convenience on your machine; the rules on GitHub enforce the same things for everyone. `HUSKY=0` turns the hooks off for one command, and `git commit --no-verify` or `git push --no-verify` skips them, but only do that when you have a reason to.

## Checks

Pull requests run these on GitHub, and the same commands work on your machine.

For Repro itself:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

`cargo test` needs Node.js and Python 3.8 or later, but no packages. To also run the real TypeScript compiler, Vitest, Vite, pytest and mypy, install the example projects and a virtual environment once and include the ignored tests:

```sh
npm ci --ignore-scripts --prefix examples/shop
npm ci --ignore-scripts --prefix examples/storefront
npm ci --ignore-scripts --prefix examples/pricing
npm ci --ignore-scripts --prefix examples/gallery
python -m venv .venv
.venv/bin/python -m pip install pytest mypy   # on Windows: .venv\Scripts\python
cargo test -- --include-ignored
```

Run them when you change how Repro checks or shrinks a project.

For the website, from `website/`:

```sh
npm ci
npm run typecheck
npm run build
```

## Commits

Write the subject as a short sentence in the imperative, with a capital letter and no full stop, the way the history already reads:

```text
Keep the default export when files are merged
Add pnpm lockfiles to dependency removal
```

Explain the reason in the body when it is not obvious from the change. Small commits that each build are easier to review than one large one.

## Pull requests

A pull request is ready for review when:

- it holds one change, from a branch named as above
- the checks pass
- a fix includes a test that fails without it
- the description says what changed and why, and links the issue it closes, with `Closes #42`
- the docs say the same as the code. A change to an option, an exit code or the output also updates the README, the page in `website/src/content/docs` and the agent skill in `agents/skills/repro/SKILL.md`

A maintainer reviews it. When it is approved and the checks pass, it is squash-merged into `main`. The branch is kept, so its commits stay available. Don't reuse a merged branch: start follow-up work on a new branch from `main`, because a squash merge leaves the old branch's commits out of `main` and they would show up again in the next pull request.

## Where things are

The [Contributing section of the README](README.md#contributing) lists what each folder does and where the most common changes go. The website has its own [README](website/README.md), which covers its structure, its data and types, and its design rules.

## Reporting a security problem

Do not open a public issue for a security problem, such as a way to make Repro run code or read files it should not. Use **Report a vulnerability** on the repository's Security tab instead, so it can be fixed before it is public.

## License

Repro is licensed under the [GNU Affero General Public License v3.0](LICENSE) (AGPL-3.0-only).

By submitting a contribution, you agree that:

- you wrote it, or you have the right to submit it
- it is licensed under the AGPL-3.0-only, like the rest of Repro
- Mantitup may also license your contribution under other terms, including commercial licenses, so that Repro can be offered to companies that cannot use the AGPL

You keep the copyright in your work.

The name "Repro" and its logo are covered by [TRADEMARKS.md](TRADEMARKS.md), not by the license.

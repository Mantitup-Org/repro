<div align="center">

<img src="website/src/app/icon.svg" alt="" width="72" height="72">

# repro.

**Turn a big bug into a tiny reproduction.**

Repro shrinks a JavaScript, TypeScript or Python project to the few lines that still show your bug,<br>
checks the result in a clean folder and hands you a folder a maintainer can run in seconds.

[![CI](https://github.com/Mantitup-Org/repro/actions/workflows/ci.yml/badge.svg)](https://github.com/Mantitup-Org/repro/actions/workflows/ci.yml)
[![npm](https://img.shields.io/npm/v/@mantitup/repro?color=f5a100)](https://www.npmjs.com/package/@mantitup/repro)
[![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-f5a100)](LICENSE)
[![Written in Rust](https://img.shields.io/badge/written%20in-Rust-17171a)](Cargo.toml)
[![Website](https://img.shields.io/badge/docs-repro.mantitup.tech-f5a100)](https://repro.mantitup.tech)

[**Website**](https://repro.mantitup.tech) · [**Docs**](https://repro.mantitup.tech/docs) · [**Guides**](#guides) · [**Quick start**](#quick-start) · [**How it works**](#how-it-works) · [**Contributing**](CONTRIBUTING.md)

</div>

---

```text
$ repro scan examples/gallery --all
✓ TypeScript · tsconfig.json · 1 error
✓ npm run build · 1 error

2 failures found
   1. [TypeScript]     src/card.ts(1,10): error TS2724: '"./dates"' has no exported member named 'formatDate'.
   2. [npm run build]  [MISSING_EXPORT] "formatDate" is not exported by "src/dates.ts"

◆ Keeping TS2724 in src/card.ts
✓ 4 jobs · compiler kept loaded · each round confirmed by tsc
✓ Searched 30 candidates in 4.4 s
✓ Removed 2 dependencies from package.json
✓ Replayed twice in a clean folder

Before  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━     6 files     59 lines
After   ━─────────────────────────────     2 files      2 lines   -96.6% lines
```

Point Repro at a project and choose one failure: a **compiler error**, an **uncaught error**, **wrong output**, an **API error**, a **failing test** or a **failing build**. While that failure stays exactly the same, Repro removes files, code and dependencies, replaces function bodies with stubs and moves what is left into a single file. You get a new folder that has already been checked in a clean directory. **Your project is never modified.**

## Contents

- [Why Repro](#why-repro)
- [Results](#results)
- [Install](#install)
- [Quick start](#quick-start)
- [Use it on your project](#use-it-on-your-project)
- [Python projects](#python-projects)
- [Free investigation tools](#free-investigation-tools)
- [Guides](#guides)
- [How it works](#how-it-works)
- [Safety and privacy](#safety-and-privacy)
- [Contributing](#contributing)
- [License](#license)

## Why Repro

Many maintainers ask for a [minimal reproducible example](https://repro.mantitup.tech/guides/minimal-reproducible-example) before they look at a bug. A small example only helps if it fails the way your project does. Repro never writes new code: it takes yours away until only the failure is left, and proves it at every step.

| | Written from scratch | Reduced by Repro |
| --- | --- | --- |
| **The code** | New code that looks like your bug | Your own code, minus what the bug does not need |
| **The failure** | May fail differently, or not at all | The same error code, file and message at every step |
| **Checked** | By eye, if at all | Replayed twice in a clean folder |
| **Run it again** | Different every time you ask | The same project gives the same result |
| **Your code** | Often pasted into an online service | Stays on your computer |

Repro is not an AI, and it works well with one: an assistant given 30 lines has far less to guess than one given the whole project.

## Results

Every example in [examples/](examples) has one bug. These are the numbers from running Repro on them, on Windows with Node.js 24.

<table>
  <tr>
    <td align="center"><b>81%</b><br><sub>fewer lines<br>584 → 112 across 5 examples</sub></td>
    <td align="center"><b>38 → 8</b><br><sub>files left<br>most bugs end in one file</sub></td>
    <td align="center"><b>8</b><br><sub>dependencies removed<br>from package.json</sub></td>
    <td align="center"><b>11–100 s</b><br><sub>per bug<br>builds and tests take longest</sub></td>
  </tr>
</table>

| Example | Failure | Before | After | Time |
| --- | --- | --- | --- | --- |
| [storefront](examples/storefront/src) | TypeScript error in a React app | 13 files · 240 lines | **1 file · 30 lines** | ~25 s |
| [shop](examples/shop/src) | TypeScript error | 4 files · 55 lines | **1 file · 18 lines** | ~11 s |
| [orders](examples/orders/src) | Uncaught error in Node.js | 7 files · 97 lines | **1 file · 20 lines** | ~12 s |
| [pricing](examples/pricing) | Failing Vitest test | 7 files · 122 lines | **1 file · 32 lines** | ~75 s |
| [gallery](examples/gallery/src) | Failing Vite build | 7 files · 70 lines | **4 files · 12 lines** | ~100 s |

Times are wall-clock and rounded, for the whole reduction. Repro was also tried on a small Next.js 16.5 app whose page imported a function that did not exist. With `--build "npx next build --webpack"` it went from 5 files and 50 lines to 3 files and 2 lines, and removed React, React DOM and `clsx` from the dependencies. Each Next.js build took about 25 seconds, so the search took about 7 minutes.

## Install

You need **Node.js 18 or later**. Run Repro without installing it:

```sh
npx @mantitup/repro scan .
```

Or install the `repro` command, which the examples below use:

```sh
npm install --global @mantitup/repro
repro --help
```

Python projects also need Python 3.8 or later. There are builds for Windows, macOS and Linux, on x64 and arm64. To work on Repro itself, see [Build from source](#build-from-source).

## Quick start

The example project installs its own TypeScript compiler.

```sh
git clone https://github.com/Mantitup-Org/repro.git
cd repro
npm ci --ignore-scripts --prefix examples/shop
repro reduce examples/shop --diagnostic TS2322 --out ../shop-repro
```

[The example shop](examples/shop/src) has one mistake in `cart.ts`. With TypeScript 5.9.3 on Windows, Repro reduced it from **4 files to 1** and from **55 lines to 18** in about 11 seconds.

The output folder holds the remaining source, the original configuration, the manifest, the lockfile and a short README. That README lists the commands to run, the expected failure, the tool versions and whether the clean check passed.

### Find every failure at once

If you don't know which failure to reduce, let Repro look first.

```sh
repro scan examples/gallery
```

`repro scan` finds the checks the project already has: the TypeScript compiler for `tsconfig.json` and the configurations it references, Vitest or Jest, and the `build` script in `package.json`. In a Python project it finds pytest or unittest, and mypy if the project configures it. It runs each one in a copy of the project and lists every failure with a number. In a terminal, it then asks which ones to reduce. Each one gets its own folder, such as `gallery-repro/1-ts2724` and `gallery-repro/2-build`.

On the gallery example it found two failures, a TypeScript error and the Vite build error, and reduced both in under a minute.

| Option | Purpose |
| --- | --- |
| `--all` | Reduce every failure without asking. |
| `--pick 1,3` | Reduce only these failures. |
| `--out <folder>` | Where the folders go. The default is a folder beside the project, named after it with `-repro` at the end. |
| `--run "<command>"` | Also run this command and look for an uncaught error. Repeat it for more commands. Repro never starts the `start` or `dev` script by itself, because a server keeps running until it is stopped. |
| `--project <file>` | Check only this TypeScript configuration. |

`scan` also accepts the shared options listed below, such as `--install`, `--jobs` and `--env`. It can only find bugs that make something fail. For wrong output and API errors, use [`reduce`](#bugs-without-an-error-message). A broken layout needs a failing test first.

### Try it on a React app

[The storefront](examples/storefront/src) is a small React app made with Vite. It runs in the browser, but a formatted price is passed to a component that expects a number.

```sh
npm ci --ignore-scripts --prefix examples/storefront
npm run dev --prefix examples/storefront
```

Open the address that Vite prints to see the app. Press `Ctrl+C` to stop it, then reduce the error.

```sh
repro reduce examples/storefront --project tsconfig.app.json --diagnostic TS2322 --out ../storefront-repro
```

Repro reduced it from **13 files to 1** and from **240 lines to 30** in about 25 seconds with TypeScript 7.0.2. The hooks, filters, header and product list are gone. `CartSummary.tsx` now holds the cart, an empty price component and the two money helpers, whose bodies are stubs. React, React DOM, Vite and two type packages were removed from `package.json` and the lockfile, because the type error does not need them.

### Other kinds of failure

The orders example needs no packages. For the others, run `npm ci --ignore-scripts --prefix examples/<name>` first.

```sh
repro reduce examples/orders --run "node src/index.js" --out ../orders-repro
repro reduce examples/pricing --test "discount code" --out ../pricing-repro
repro reduce examples/gallery --build "npx vite build" --out ../gallery-repro
```

`typescript` was removed from the pricing example's dependencies, and `nanoid` and `typescript` from the gallery's.

### Bugs without an error message

Some bugs print a wrong line and no error. Name the wrong text with `--wrong`:

```sh
repro reduce examples/invoice --run "node src/index.js" --wrong "NaN" --pick 3 --out ../invoice-repro
```

Repro reduced [the invoice](examples/invoice/src) from **7 files to 1** and from **80 lines to 31** in about 11 seconds. One product is left, the one with the quantity `"1 pallet"`. [More about wrong output](https://repro.mantitup.tech/docs/wrong-output).

Other bugs only show with the answers of an API. `--record` calls the real API once and then uses the same answers offline in every check. If the answer itself is wrong, name the request:

```sh
node examples/receipts-api.mjs   # a stand-in for an API, in another terminal
repro reduce examples/receipts --run "node src/index.js" --record --out ../receipts-repro
repro reduce examples/receipts --run "node src/index.js" --request "POST /receipts" --status 500 --out ../status-repro
repro reduce examples/receipts --run "node src/index.js" --request "GET /orders/5" --empty customer.email --out ../empty-repro
```

Passwords, tokens and cookies are replaced before anything is saved. Other data in the answers is kept, so read `repro-api.json` before you share the folder. [More about API errors](https://repro.mantitup.tech/docs/api-errors).

### Errors in a running app

A server has no command that ends with the bug. Start it with Repro's catcher, and each error is saved with its request and the answers of APIs and the database behind it:

```sh
npm install @mantitup/repro
node --require @mantitup/repro/catch src/server.js
npx @mantitup/repro crash .                         # list what was caught
npx @mantitup/repro crash . <id> --out ../my-repro  # show it again and reduce it
```

For a Python app, save [one file](https://repro.mantitup.tech/pro-static/repro_catch.py) in the project and import it first where the app starts. It needs no packages and works with Flask, Django, FastAPI, aiohttp, Tornado and others:

```python
import repro_catch
```

Repro starts the app, sends the same request with the same answers and keeps only the code that still fails. The [delivery example](examples/delivery/src) went from **86 lines to 37**. Nothing leaves your computer. [More about running apps](https://repro.mantitup.tech/docs/crash).

### Check the answers of your app

Save requests with what their answer should be, and send them all at once:

```sh
repro api add "GET /products"
repro api add "POST /cart" --body '{"product": 5}' --expect total=number
repro api run
repro api reduce 2 --out ../my-repro   # shrink the code behind request 2
```

```text
✓  1  GET    /products  200  12 ms
✗  2  POST   /cart      200  total is null, expected a number
```

Repro starts the app, sends the requests to your own computer only, and exits with code `1` if one fails. Passwords and tokens are never saved. `api reduce` sends one of them again, saves what the app gets from APIs and databases, and keeps only the code that still gives the same wrong answer. It works for Node.js and Python apps. [More about saved requests](https://repro.mantitup.tech/docs/api-requests).

## Use it on your project

Install the project's dependencies first. Repro uses the tools in the project's own `node_modules`.

```text
repro scan <project> [--all | --pick 1,3] [--out <folder>] [options]
repro reduce <project> <failure> --out <folder> [options]
```

With `reduce`, choose exactly one failure:

| Failure | What stays the same |
| --- | --- |
| `--diagnostic TS2322` | A TypeScript error: the same file, code and message. Tested with TypeScript 5.9, 7.0 and 7.1. |
| `--run "<command>"` | An uncaught error from a command, such as `node src/index.js` or `python main.py`: the same error message, thrown by a function with the same name. |
| `--run "<command>" --wrong "<text>"` | Wrong output from a command that does not fail: the same line with the wrong text. Other numbers in the line may change. |
| `--run "<command>" --request "<request>"` | A wrong API answer: the same request, with the same `--status <code>` or an empty `--empty <field>`. |
| `--test "<name>"` | A failing Vitest, Jest, pytest or unittest test whose name contains the text, or the whole line `scan` lists: the same test and the same failure message. |
| `--build "<command>"` | A failing build, such as `npm run build`, `npx next build` or `mypy .`: the same error line. By default this is the first error the build prints. |

Repro shows the matching failures and asks you to choose one with `--pick` when the choice is unclear. Commands run in the system shell (`cmd` on Windows, `sh` elsewhere), from the top of a copy of the project.

<details>
<summary><b>All options</b></summary>

<br>

| Option for `reduce` | Purpose |
| --- | --- |
| `--out <folder>` | A new or empty folder outside the project. |
| `--pick <number>` | Choose one of several matching failures. Repro prints the numbered list. |
| `--project <file>` | The TypeScript configuration file. Vite projects usually need `tsconfig.app.json`. |
| `--record` | With `--run`, record the answers of APIs and PostgreSQL once and use them offline in every check. |

| Option for both | Purpose |
| --- | --- |
| `--install` | Verify with a fresh `npm ci --ignore-scripts`. This uses the network and needs an npm lockfile. For Python, `pip install` in a new virtual environment. |
| `--keep-dependencies` | Leave `package.json` and the lockfile, or the requirements files and `pyproject.toml`, as they are. |
| `--env <name>` | Pass this environment variable to commands and test runners. Repeat it for more. |
| `--time-limit <seconds>` | Stop searching and export the best result so far. The default is 600. |
| `--timeout <seconds>` | The longest a single check may take. The default is 60. Raise it for slow builds. |
| `--jobs <number>` | How many candidates to check at once, each in its own copy of the project. The default is half the processor cores, at most 4. |

</details>

In a terminal, Repro shows its progress on one line and ends with a summary: the size before and after, the failure and the files that remain. Set `NO_COLOR=1` to turn colors off, or `CLICOLOR_FORCE=1` to keep them in a log. Scripts can read the output folder from standard output.

Without `--install`, the clean check reuses the packages already installed in your project. The exported README says which check was used. If the check fails, the folder is still written, its README says **UNVERIFIED** and the command exits with code `1`.

### With an AI agent

Coding agents such as Claude Code, Cursor and Codex can run Repro for you. [agents/](agents) has a skill that tells them when to use it, which commands to run and how to read the result, with steps to install it. The website has [a prompt to copy](https://repro.mantitup.tech/docs/ai-agents).

## Python projects

The same commands work on Python projects:

```sh
repro scan ./my-app --run "python main.py"
repro reduce examples/bookings --run "python main.py" --out ../bookings-repro
repro reduce examples/bookings --test "a_week_is_cheaper" --out ../bookings-test-repro
```

Repro uses the project's own virtual environment, reads the code with that Python's parser, and keeps the same exception from the same function, or the same failing pytest or unittest test. [The bookings example](examples/bookings) crashes when it looks up a voucher. Repro reduced it from **11 files to 1** and from **172 lines to 54** in about 58 seconds. The failing test needs pytest and went to **36 lines** in about 45 seconds.

Unused packages are removed from requirements files and `pyproject.toml`. When Repro moves your code into a test, the README of the reproduction also has the smallest test that works in the project itself. `repro crash` reduces [errors in a running app](#errors-in-a-running-app), and gives a Python app the saved answers of PostgreSQL, MySQL and SQLite. `--record`, `--request` and `repro dependencies` still need Node.js code. [More about Python](https://repro.mantitup.tech/docs/quick-start?lang=python).

## Free investigation tools

All four commands run locally without a Repro account.

### Regression Finder

Run from a trusted Git repository root. Pick a passing commit with `--good` and a failing one with `--bad` (defaults to `HEAD`).

```sh
repro bisect . --good HEAD~20 --run "node src/index.js"
repro bisect . --good v1.2.0 --bad v1.3.0 --test "discount code" --install
```

Repro checks the endpoints and binary-searches the first-parent history. It prints the failing commit hash to stdout and its passing parent to stderr. This assumes one transition from passing to failing. If the bug disappeared and returned, narrow the range. A merge can be the first failing commit on this history.

Repro uses temporary indexes and directories. It checks committed files, leaving staged and unstaged work out of the experiment. By default every revision uses the current top-level installed packages. Use `--install` to run `npm ci --ignore-scripts` with each revision's lockfile instead. This can download packages. Use a complete history without submodules.

### Dependency Detective

Compare the current project with the npm lockfile at a Git commit or in a saved file. The current source stays the same for every trial.

```sh
repro dependencies . --from HEAD~1 --build "npm run build"
repro dependencies . --from ../previous-lock.json --build "npm run build"
```

Repro installs the current lockfile and reproduces the failure in a copy. It then tries the earlier version of each changed direct dependency in a fresh copy and checks the installed version. Passing candidates appear on stdout as `package@version`. A passing rollback is a lead. npm can change transitive packages too.

- Use npm lockfiles v2 or v3, public npm packages or local tarballs in the project. This first version tests individual version changes, excluding additions, removals, peer-only dependencies and combinations.
- Installs use `--ignore-scripts` and default to `--offline`. Add `--install` to allow npm downloads if the cache is incomplete. The checks themselves can still use the network.
- Both investigation commands accept one of `--diagnostic`, `--test`, `--run` and `--build`, and `--wrong` with `--run`. Use `--pick` to disambiguate failures, `--project` for a TypeScript config, `--env` for extra variables and `--timeout` for each process. Checks run twice. A different failure, an absent selected test or disagreeing results make a comparison inconclusive. Incomplete investigations exit with a failure code.

### GitHub issue draft

```sh
repro issue ../orders-repro > issue.md
```

Choose a reproduction folder containing the README generated by Repro. The Markdown includes the replay commands, actual failure, environment and verification status. Fill in the expected behavior and review the draft and any files you attach. This command never posts to GitHub.

### Local MCP server

Configure a stdio client with the installed executable and an absolute path to one trusted project.

```json
{
  "mcpServers": {
    "repro": {
      "command": "repro",
      "args": ["mcp", "/absolute/path/to/project"]
    }
  }
}
```

Call `repro_scan` with no arguments, then `repro_reduce` with `{"pick":1}` in the same session. Repro checks the selection again before exporting to a new `repro-export-*` folder beside the project. If a check cannot finish or the selected number identifies a different failure, scan again. The client cannot supply shell commands, change directories or request an install. Detected checks can run project scripts with your permissions. Check output is returned to the client and can include private details.

## Guides

Each guide takes one bug from its first error to a small project you can share. Most use the projects in [examples/](examples), so you can follow along.

| Guide | What you do |
| --- | --- |
| [Create a minimal reproducible example](https://repro.mantitup.tech/guides/minimal-reproducible-example) | Learn what a maintainer needs, then make one by hand or with Repro |
| [Your first reduction](https://repro.mantitup.tech/guides/first-reduction) | Shrink a TypeScript error from 55 lines to 18 |
| [A type error in a React app](https://repro.mantitup.tech/guides/react-type-error) | Go from 13 files to 1 |
| [A crash in a Node.js script](https://repro.mantitup.tech/guides/node-crash) | Isolate `Cannot read properties of undefined` |
| [An exception in a Python program](https://repro.mantitup.tech/guides/python-crash) | Isolate `'NoneType' object has no attribute` |
| [A failing Vitest test](https://repro.mantitup.tech/guides/vitest-test) | Keep one failing test out of five |
| [A Vite build error](https://repro.mantitup.tech/guides/vite-build) | Find the export that is missing |
| [A Next.js build error](https://repro.mantitup.tech/guides/nextjs-build) | Reduce a build that fails after an upgrade |
| [Share a reproduction](https://repro.mantitup.tech/guides/share-a-reproduction) | Check it for private details and write the issue |

[The case study](https://repro.mantitup.tech/case-study) shows how Repro did on 57 bugs planted in a copy of its own website, and [the paper](https://repro.mantitup.tech/case-study/paper) explains the method.

## How it works

1. **Capture the failure.** The check runs twice on a copy of the project, and both runs must agree. For a test, only the chosen test runs from then on.
2. **Propose a smaller version.** Repro starts with the file where the failure is reported, or the file the command runs, and moves outward through its imports. In each file it tries four kinds of change, in this order:
   - replace a function body with `{ throw 0; }`, or with `raise NotImplementedError` in Python
   - remove a statement, class member or type member
   - remove a JSX child or attribute
   - remove an item from a comma-separated list, such as a parameter, an argument, an object property, a named import or an enum member

   When a file stops importing something, Repro tries removing every file the failure no longer reaches in one step. Then it tries removing each remaining file, and putting the remaining code into one file. It repeats this until nothing changes.
3. **Check the candidate.** The same check runs on the smaller project.

   | Check result | Decision |
   | --- | --- |
   | The same failure. Line numbers and folders may differ. | Keep the change |
   | The failure is gone | Undo the change |
   | A failure appears that the original did not have, such as a missing import | Undo the change. Builds are the exception, because most build tools stop at the first error. |
   | The check crashes, times out or prints too much | Undo the change and report it |
   | Node cannot start | Stop and report the problem |

4. **Remove dependencies.** Once the code is small, Repro tries removing each dependency from `package.json`. Each copy then sees only the installed packages the smaller manifest needs, including what those packages use. An npm lockfile is pruned to match. Projects that use pnpm, Yarn or Bun keep their dependencies, because Repro cannot update those lockfiles yet. The package that runs the check, such as `typescript` or `vitest`, always stays.

If the search finishes in time, no single remaining change of these kinds keeps the failure on its own. A different order might still give a smaller result. Repro does not find the root cause or suggest a fix.

Repro reads code with the TypeScript parser installed in the project. Python files are read with the `ast` module of the project's own Python. Without a parser, it works line by line, and treats each block between brackets as one piece so that a whole `if` or function can go at once. HTML, CSS, Vue and Svelte files are always reduced line by line.

For TypeScript errors, Repro turns off `noUnusedLocals` and `noUnusedParameters` while it works, because every useful deletion leaves something unused. The command in the exported README does the same. Both stay on if the error you chose is about unused code.

<details>
<summary><b>Speed: why most reductions take seconds</b></summary>

<br>

Most of the time goes into checks, so Repro saves them in three ways.

- **Nearest code first.** Code the failure does not depend on is usually removed with its file, before Repro spends any time inside that file. On a generated project of 120 files and 2,397 lines, Repro found the 8 lines behind a TypeScript error in 78 checks and about 9 seconds.
- **Several checks at once.** With `--jobs`, candidates are checked side by side in separate copies. Repro still uses the first one that works, in the order it would have tried them, so the result is the same as with `--jobs 1`.
- **Tools that stay loaded.** Starting `tsc` with TypeScript 5, Vitest or pytest takes about a second. Repro keeps one per copy in memory instead. A loaded TypeScript compiler checks an unchanged library in milliseconds, and a loaded Vitest runs one test again in about a quarter of a second. A loaded tool is used only if its report on the original project matches a fresh run exactly. At the end of each round, a fresh run checks the result. If they ever disagree, Repro goes back to the last confirmed result and continues with fresh runs alone. On the pricing example this cut the time from 3 minutes 11 seconds to 1 minute 13 seconds.

</details>

<details>
<summary><b>Current limits</b></summary>

<br>

- Code is only removed, or replaced with a stub body. Repro does not rename, inline or rewrite expressions.
- Repro knows how your bug fails, not what the right code would do. When a test finds a wrong value, the calls in it keep their arguments, but a whole step can still go if the bug ignores that step. Run a reduced test on your fixed code before you commit it.
- `--record` saves API answers from HTTP requests in Node.js that are the same on every run, and those of a PostgreSQL database. For a Python app, `repro crash` replays APIs, PostgreSQL, MySQL and SQLite. Other databases, WebSockets and HTTP/2 are not supported.
- Uncaught errors are read from the output of Node.js and Python. Errors in a browser can be [reported](https://repro.mantitup.tech/docs/browser-errors), but not reproduced yet.
- Turbopack, which `next build` uses by default since Next.js 16, refuses packages that are linked from outside the project, so it fails in Repro's copies with `Could not find the Next.js package`. Use `npx next build --webpack` instead.
- Jest starts again for every check, so failing Jest tests take longer to reduce than Vitest tests.
- Without a TypeScript parser, regular expressions that contain brackets can make blocks harder to find. The result is still checked, so this costs time, not correctness.
- Dependencies are only removed for projects with an npm lockfile or none. Python projects with a lockfile, such as `uv.lock` or `poetry.lock`, keep theirs.
- Every source file must be inside the project folder. In a workspace with several packages, run Repro on the folder that holds them all, and start in the package: `--run "cd packages/app && node index.js"`. Such a project keeps all its dependencies.
- Windows is the most tested. The automated tests also run on Linux. On macOS, each release is only checked to start.

</details>

<details>
<summary><b>The bundled demo</b></summary>

<br>

`repro demo` shows the algorithm on its own. It reduces [a short JavaScript program](examples/checkout.cjs) from **15 lines to 5** in 64 trials, while Node.js keeps reporting the same `TypeError` from the same function.

```js
const cart = { total: 25, items: ["tea"] };
function formatCoupon(order) {
  const code = order.coupon.code;
}
console.log(formatCoupon(cart));
```

To see the first check at work, add `coupon: { code: "SAVE" }` to the cart in the original and run the demo again. Repro stops before it deletes anything because the error has gone away.

</details>

## Safety and privacy

> [!WARNING]
> **`--run`, `--test` and `--build` run the project's code and scripts with your permissions**, many times. Use them only on code you trust, or inside a separate sandbox. `--diagnostic` only type-checks your code, but it does run the compiler installed in the project.

- A temporary copy separates Repro's edits from your project. Linked packages still point to installed files. Only investigate trusted projects, Git revisions and packages. Historical snapshots include all tracked files, even ones the normal scan would skip.
- During reduction of TypeScript errors, only files the compiler reads are copied, plus configuration, manifests and lockfiles. In the other modes, the whole project is copied except installed packages, build output such as `dist` and `.next`, links and files larger than 4 MiB. The project scanner leaves out files with names such as `.env` or `credentials.json`. Links that lead outside the project are rejected.
- Child processes receive a short list of environment variables. Add more with `--env`. They are stopped, along with anything they started, when a limit is reached.
- Exports stay local unless you share them. The optional Cloud commands require `curl`. Review the code, package names, URLs and messages before confirming `repro share`. Filename filters cannot detect secrets inside ordinary files. By default anyone with the link can read a share for seven days. Use `--only username` to restrict access to a GitHub account.

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) first: every change gets its own branch, named after what it fixes or adds, such as `fix/merge-drops-default-export`, and reaches `main` through a pull request.

### Build from source

You need **Rust 1.89 or later** with Cargo. Repro uses no third-party Rust crates.

```sh
git clone https://github.com/Mantitup-Org/repro.git
cd repro
cargo run --quiet -- --help
```

Use `cargo run --quiet --` in place of `repro` to try your changes. These are the checks they must pass:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test                        # fast tests, need Node.js and Python but no packages
cargo test -- --include-ignored   # also the real compiler, Vitest, Vite, pytest and mypy, see CONTRIBUTING.md
```

<details>
<summary><b>Where things are</b></summary>

<br>

Each folder has one job and its unit tests sit beside the code.

| Path | Responsibility |
| --- | --- |
| [src/reduce.rs](src/reduce.rs) | The deletion algorithm. It takes a list and a check, and knows nothing about any language. |
| [src/oracle/](src/oracle) | Runs one kind of check, turns its output into failures and decides whether a candidate still shows the target. One file each for commands, uncaught errors, test runners and builds. `detect.rs` finds the checks a project has, and `vitest_server.mjs` keeps Vitest loaded. |
| [src/typescript/](src/typescript) | Runs the compiler and parses its errors. `helper.mjs` outlines files with the project's own parser, lists installed packages and serves the compiler that stays loaded. `lines.rs` outlines code without a parser. |
| [src/python/](src/python) | Finds the project's Python and keeps its runs inside the copy. `helper.py` outlines and merges files, `hook.py` hides packages and catches imports from the original project, and `tests.py` runs pytest and unittest. |
| [src/runner/](src/runner) | Runs a program, or keeps one running for requests, with a time limit, an output limit and a small environment. |
| [src/project/](src/project) | Decides which files matter, reads and edits `package.json`, npm lockfiles and Python manifests, and manages the temporary copy. |
| [src/shrink/](src/shrink) | Plans the search: the kinds of change, the import order, merging files, removing dependencies and checking candidates side by side. |
| [src/export/](src/export) | Writes the result, replays it and creates its README. |
| [src/json.rs](src/json.rs) | A small JSON reader and writer that keeps the original layout of manifests and lockfiles. |
| [src/cli/](src/cli) | Reads arguments and connects the parts. Each command has its own file. |
| [src/cli/ui/](src/cli/ui) | Colors, the logo, sections, bars and the progress line. |
| [tests/](tests) | Runs the finished program from the outside. `reduce.rs` covers TypeScript errors, `modes.rs` the other failures, `python.rs` Python projects and `scan.rs` the scan. |
| [website/](website) | The website and docs, in Next.js, Tailwind CSS and MDX. Its [README](website/README.md) explains how to run it and add a page. |
| [agents/](agents) | The skill that teaches AI coding agents to use Repro. |

Some common changes are small. A new package manager needs an entry in [package_manager.rs](src/project/package_manager.rs). A new test runner needs a case in [test_runner.rs](src/oracle/test_runner.rs), and a new kind of check for `scan` a case in [detect.rs](src/oracle/detect.rs). A new kind of failure needs a file in `src/oracle`, a case in its `Kind` and an option in [args.rs](src/cli/args.rs).

</details>

## Background

Automatic reduction has a long history. [Zeller and Hildebrandt's paper on delta debugging](https://www.cs.toronto.edu/~chechik/courses18/csc410/delta-debugging.pdf) describes the underlying approach. [Mozilla's Lithium](https://github.com/MozillaSecurity/lithium) provides line-based reduction with a user-defined test, and [C-Reduce](https://github.com/csmith-project/creduce) reduces C programs. Repro adds the work around the algorithm for JavaScript, TypeScript and Python projects: choosing a failure, shrinking a project with several files and its dependencies, and checking the result in a clean folder.

## License

Repro is licensed under the [GNU Affero General Public License v3.0](LICENSE) (AGPL-3.0-only). You may use, study, change and share it. If you distribute a changed version, or let people use it over a network, you must release that version under the same license with its complete source code, and keep the [NOTICE](NOTICE) file and the copyright notices.

Code published before Repro moved to the AGPL was released under the MIT License or the Apache License 2.0, and stays available under those terms.

The license covers the code, not the name. You are welcome to fork Repro, but a modified version must use another name and logo. [TRADEMARKS.md](TRADEMARKS.md) explains what is allowed.

For a license to use Repro in a closed-source product, open an issue to contact Mantitup.

<div align="center">
<br>
<sub>Made by <a href="https://github.com/Mantitup-Org">Mantitup</a> and the Repro contributors.</sub>
</div>

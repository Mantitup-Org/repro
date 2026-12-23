---
name: repro
description: Shrink a failing JavaScript or TypeScript project to a minimal, verified reproduction with the Repro command-line tool. Use when a bug needs a small example for an issue report, when a project is too large to debug directly, or when asked for a minimal reproduction of a TypeScript error, an uncaught error, a failing Vitest or Jest test, or a failing build.
---

# Repro

Repro is a command-line program that cuts a JavaScript or TypeScript project down to the few files and lines that still show one failure. It never writes new code. It removes and stubs what is already there, keeps a change only when the failure is exactly the same, and replays the result twice in a clean folder.

Use it instead of writing a minimal example yourself. An example you write is new code and can fail differently; a Repro result is the user's own code and fails the same way.

## Before you start

- Check that it is installed: `repro --version`. If it is not, run it with `npx @mantitup/repro` in place of `repro`, or install it with `npm install --global @mantitup/repro`. Both download the package, so ask the user first.
- Node.js must be on the path, and the project's dependencies must be installed, so `node_modules` exists. Repro uses the project's own TypeScript, test runner and build tools.
- Repro never changes the project. It works on a temporary copy and writes its result to a new folder outside the project. The `--out` folder must not exist yet, or be empty.

## Safety

`--run`, `--test`, `--build` and `scan` run the project's code and scripts many times, with the user's permissions. Do this only on code the user trusts, and ask first if you are not sure. `--diagnostic` only runs the project's TypeScript compiler.

## Find the failures

```sh
repro scan <project>
```

This finds the project's checks (TypeScript, Vitest or Jest, the build script), runs them and lists every failure with a number. When it is not run in a terminal it only lists them and exits with 0; it never waits for input. Then reduce the ones you need:

```sh
repro scan <project> --pick 1,3 --out <folder>
repro scan <project> --all --out <folder>
```

`--pick` takes the numbers from the list, separated by commas.

Each reproduction goes into its own folder inside `<folder>`, such as `1-ts2322`.

## Reduce a failure you already know

```sh
repro reduce <project> --diagnostic TS2322 --out <folder>
repro reduce <project> --run "node src/index.js" --out <folder>
repro reduce <project> --test "applies a discount code" --out <folder>
repro reduce <project> --build "npm run build" --out <folder>
```

- `--test` takes the test's name or part of it.
- When several failures match, choose one with `--pick <number>`.
- For a TypeScript project with several configurations, add `--project tsconfig.app.json`.
- Commands see only a short list of environment variables. Pass others the project needs with `--env NAME`, once per variable.

## Read the result

- When standard output is not a terminal, it holds only the path of each reproduction folder, one per line. Progress and summaries go to standard error.
- Exit codes: `0` done and verified, `1` failed or the reproduction is unverified, `2` wrong arguments.
- Each folder holds the remaining source, `package.json` and the lockfile without the dependencies the failure does not need, and a `README.md` with the commands to run, the expected failure, the tool versions and a **Status** line.
- If the README says `UNVERIFIED`, tell the user. Do not present it as verified.

## Time

On the examples in the repository a reduction takes 11 to 100 seconds; tests and builds take longest. By default Repro stops searching after 600 seconds and keeps the best result so far (`--time-limit`), and gives each check up to 60 seconds (`--timeout`).

Give the command a timeout of at least 10 minutes, or run it in the background. Do not stop it early: it cleans up its temporary folders when it ends.

## After the reduction

- Read the README and the remaining files. They are small, so use them to explain or fix the bug in the original project.
- Do not edit the reproduction to tidy it: any change can change the failure. If you must, run the commands in its README again to confirm the failure is still there.
- Before the folder is shared, check it for private code, names and URLs, and ask the user before posting it anywhere.

## When not to use Repro

- The program runs but gives a wrong answer, with no error, failing test or failing build to keep.
- The failure comes and goes. Repro runs the check twice first and stops if the runs disagree.
- The project is not JavaScript or TypeScript.

Full documentation: https://github.com/Mantitup-Org/repro

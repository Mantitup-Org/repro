---
name: repro
description: Shrink a failing JavaScript, TypeScript or Python project to a minimal, verified reproduction with the Repro command-line tool. Use when a bug needs a small example for an issue report, when a project is too large to debug directly, or when asked for a minimal reproduction of a TypeScript error, an uncaught error, wrong output, an API error, a failing Vitest, Jest, pytest or unittest test, or a failing build.
---

# Repro

Repro is a command-line program that cuts a JavaScript, TypeScript or Python project down to the few files and lines that still show one failure. It never writes new code. It removes and stubs what is already there, keeps a change only when the failure is exactly the same, and replays the result twice in a clean folder.

Use it instead of writing a minimal example yourself. An example you write is new code and can fail differently; a Repro result is the user's own code and fails the same way.

## Before you start

- Check that it is installed: `repro --version`. If it is not, run it with `npx @mantitup/repro` in place of `repro`, or install it with `npm install --global @mantitup/repro`. Both download the package, so ask the user first.
- Node.js must be on the path, and the project's dependencies must be installed, so `node_modules` exists. Repro uses the project's own TypeScript, test runner and build tools.
- For a Python project, Python 3.8 or later and the project's packages must be installed, best in a `.venv` in the project. Repro finds that environment by itself. Node.js is only needed to install Repro.
- Repro never changes the project. It works on a temporary copy and writes its result to a new folder outside the project. The `--out` folder must not exist yet, or be empty.

## Safety

`--run`, `--test`, `--build` and `scan` run the project's code and scripts many times, with the user's permissions. Do this only on code the user trusts, and ask first if you are not sure. `--diagnostic` only runs the project's TypeScript compiler.

## Find the failures

```sh
repro scan <project>
```

This finds the project's checks (TypeScript, Vitest or Jest, the build script; for Python pytest or unittest, and mypy if it is configured), runs them and lists every failure with a number. When it is not run in a terminal it only lists them and exits with 0; it never waits for input. Then reduce the ones you need:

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
repro reduce <project> --run "node src/index.js" --wrong "Total: NaN" --out <folder>
repro reduce <project> --run "node src/index.js" --record --out <folder>
repro reduce <project> --run "node src/index.js" --request "GET /orders/5" --status 500 --out <folder>
repro reduce <project> --test "applies a discount code" --out <folder>
repro reduce <project> --build "npm run build" --out <folder>
repro reduce <project> --run "python main.py" --out <folder>
repro reduce <project> --test "test_applies_discount" --out <folder>
repro reduce <project> --build "mypy ." --out <folder>
```

- `--wrong` keeps a wrong line of output from a command that does not fail. Give it as much of the line as you can. Then check that the remaining code still has the user's mistake: Repro keeps the line, not its reason.
- `--record` runs the command once with the real API and then uses the same answers offline. Ask the user before this run, because it can create or change real data.
- `--request` keeps a wrong API answer, with `--status <code>` or `--empty <field>`, such as `--empty customer.email`. It records too.
- The command must end by itself. For a server, use `repro crash`, below.
- `--test` takes the test's name or part of it, or the whole line that `scan` lists, such as `test_chat.py > test_reply`.
- `--record` and `--request` do not work with Python yet. Do not put `PYTHONPATH=` in a command: set it in the shell and add `--env PYTHONPATH`.
- When several failures match, choose one with `--pick <number>`.
- For a TypeScript project with several configurations, add `--project tsconfig.app.json`.
- Commands see only a short list of environment variables. Pass others the project needs with `--env NAME`, once per variable.

## Reduce an error of a running server

```sh
npm install @mantitup/repro
node --require @mantitup/repro/catch src/server.js   # Node.js
curl -o repro_catch.py https://repro.mantitup.tech/pro-static/repro_catch.py   # Python
npx @mantitup/repro crash <project>
npx @mantitup/repro crash <project> <id> --out <folder>
```

- For Python, `import repro_catch` has to be the first line of the file that starts the app. Then start the app as usual.
- With the catcher loaded, send the request that fails. The error, the request and the answers of APIs and the database (PostgreSQL, and for Python also MySQL and SQLite) are saved in `.repro/crashes`. Then `crash` without an id lists the errors, and `crash` with one shows it again and reduces it.
- Ask the user before installing the package, adding the file or restarting their server with the catcher.
- `crash` starts the app many times. Those databases are replaced by the saved answers. If the app uses another one, such as MongoDB or Redis, ask which one it may use, and pass its variables with `--env`.
- If the app runs from a build folder, add `--run "node src/server.js"` or `--run "python -m uvicorn main:app"`. If the route needs a sign-in, add `--header "cookie: <value>"`.

## Check the answers of an app

```sh
npx @mantitup/repro api add "POST /cart" --body @cart.json --status 201 --expect total=number --dir <project>
npx @mantitup/repro api run --dir <project>
npx @mantitup/repro api reduce <number> --dir <project> --out <folder>
```

- `api run` starts the app, sends every saved request and prints one line for each. Exit code `1` means that at least one answer is wrong.
- It runs the app in the project itself, so a `POST` or `DELETE` changes real data of the app. Ask the user before you run or add those.
- `api reduce` sends one saved request once more to the app in the project itself, saves the answers of APIs and databases, and then reduces copies of the app offline. It works for a wrong status, a wrong field, an error and a crash, not for a slow answer.
- `api reduce` cannot use development servers such as `next dev` or `vite`. Give it a command that starts the server directly, with `--run "node src/server.js"`. Variables from `.env` have to be set in the shell and passed with `--env NAME`.
- `--expect <field>` wants a value, `--expect <field>=number` a type (`number`, `text`, `boolean`, `list`, `object`) and `--expect <field>=paid` exactly that value.
- Write passwords and tokens as `{{NAME}}`, and ask the user to set that environment variable.
- If Repro cannot start the app, add `--run "<command>"`, or `--url http://localhost:<port>` for one that is running.

## Read the result

- When standard output is not a terminal, it holds only the path of each reproduction folder, one per line. Progress and summaries go to standard error.
- Exit codes: `0` done and verified, `1` failed or the reproduction is unverified, `2` wrong arguments.
- Each folder holds the remaining source, `package.json` and the lockfile (or `requirements.txt` and `pyproject.toml`) without the dependencies the failure does not need, and a `README.md` with the commands to run, the expected failure, the tool versions and a **Status** line.
- If the README says `UNVERIFIED`, tell the user. Do not present it as verified.

## Time

On the examples in the repository a reduction takes 11 to 100 seconds; tests and builds take longest. By default Repro stops searching after 600 seconds and keeps the best result so far (`--time-limit`), and gives each check up to 60 seconds (`--timeout`).

Give the command a timeout of at least 10 minutes, or run it in the background. Do not stop it early: it cleans up its temporary folders when it ends.

## After the reduction

- Read the README and the remaining files. They are small, so use them to explain or fix the bug in the original project.
- Do not edit the reproduction to tidy it: any change can change the failure. If you must, run the commands in its README again to confirm the failure is still there.
- If a Python test holds code that was moved into it, the README has a second test under "For the original project". Use that one as the regression test: it calls the project's real code and has already failed there in the same way.
- Before the folder is shared, check it for private code, names and URLs, and check `repro-api.json`, which holds real API answers without passwords and tokens, and ask the user before posting it anywhere.

## When not to use Repro

- The bug is only visible in a browser, such as a broken layout, and no test fails because of it.
- The failure comes and goes. Repro runs the check twice first and stops if the runs disagree.
- The project is not JavaScript, TypeScript or Python.

Full documentation: https://github.com/Mantitup-Org/repro

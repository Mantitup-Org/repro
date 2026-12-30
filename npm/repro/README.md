# Repro

**Turn a big bug into a tiny reproduction.**

Repro shrinks a JavaScript, TypeScript or Python project to the few lines that still show your bug, checks the result in a clean folder and hands you a folder a maintainer can run in seconds. Your project is never modified.

## Use it

Run it without installing:

```sh
npx @mantitup/repro scan .
```

Or install the `repro` command:

```sh
npm install --global @mantitup/repro
repro scan .
```

`scan` finds the checks your project already has (TypeScript, Vitest or Jest, the build script, and pytest, unittest or mypy in Python projects), lists every failure and reduces the ones you choose.

To reduce one failure directly:

```sh
repro reduce . --diagnostic TS2322 --out ../my-repro
repro reduce . --run "node src/index.js" --out ../my-repro
repro reduce . --run "node src/index.js" --wrong "Total: NaN" --out ../my-repro
repro reduce . --run "node src/index.js" --record --out ../my-repro
repro reduce . --test "discount code" --out ../my-repro
repro reduce . --build "npm run build" --out ../my-repro
repro reduce . --run "python main.py" --out ../my-repro
```

`--wrong` keeps [wrong output](https://repro.mantitup.tech/docs/wrong-output) from a command that does not fail. `--record` calls your API once and then [replays its answers](https://repro.mantitup.tech/docs/api-errors) offline. Passwords and tokens are not saved.

`scan`, `--run`, `--test` and `--build` run the project's code with your permissions, many times. Use them only on code you trust.

## Errors in a running app

Install the package in your project and start your Node.js server with the catcher:

```sh
node --require @mantitup/repro/catch src/server.js
npx @mantitup/repro crash .                         # list what was caught
npx @mantitup/repro crash . <id> --out ../my-repro  # show it again and reduce it
```

For a Python app, save [repro_catch.py](https://repro.mantitup.tech/pro-static/repro_catch.py) in the project and add `import repro_catch` where the app starts.

Each error is saved in `.repro/crashes` with its request and the answers of APIs and the database behind it: PostgreSQL, and for Python also MySQL and SQLite. Passwords, tokens and cookies are replaced first. [How it works](https://repro.mantitup.tech/docs/crash).

For errors in your visitors' browsers, there is `@mantitup/repro/browser`. [How to use it](https://repro.mantitup.tech/docs/browser-errors).

## Check the answers of your app

```sh
npx @mantitup/repro api add "GET /orders/5" --expect total=number
npx @mantitup/repro api run
npx @mantitup/repro api reduce 1 --out ../my-repro
```

`api run` starts your app, sends the saved requests and lists what is wrong. `api reduce` shrinks the code behind a wrong answer, for Node.js and Python apps. [How it works](https://repro.mantitup.tech/docs/api-requests).

## What you need

- Node.js 18 or later
- The project's own dependencies, already installed
- Python 3.8 or later, for [Python projects](https://repro.mantitup.tech/docs/quick-start?lang=python)

There are builds for Windows, macOS and Linux, on x64 and arm64. npm downloads only the one for your computer, as an optional dependency, so do not install with `--omit=optional`.

## Learn more

- [Quick start](https://repro.mantitup.tech/docs/quick-start)
- [Documentation](https://repro.mantitup.tech/docs)
- [How to create a minimal reproducible example](https://repro.mantitup.tech/guides/minimal-reproducible-example)
- [Guides for TypeScript, React, Node.js, Python, Vitest, Vite and Next.js bugs](https://repro.mantitup.tech/guides)
- [Source code and issues](https://github.com/Mantitup-Org/repro)

Repro is free software under the [GNU AGPL v3.0](https://github.com/Mantitup-Org/repro/blob/main/LICENSE).

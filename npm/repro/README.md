# Repro

**Turn a big bug into a tiny reproduction.**

Repro shrinks a JavaScript or TypeScript project to the few lines that still show your bug, checks the result in a clean folder and hands you a folder a maintainer can run in seconds. Your project is never modified.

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

`scan` finds the checks your project already has (TypeScript, Vitest or Jest, and the build script), lists every failure and reduces the ones you choose.

To reduce one failure directly:

```sh
repro reduce . --diagnostic TS2322 --out ../my-repro
repro reduce . --run "node src/index.js" --out ../my-repro
repro reduce . --run "node src/index.js" --wrong "Total: NaN" --out ../my-repro
repro reduce . --run "node src/index.js" --record --out ../my-repro
repro reduce . --test "discount code" --out ../my-repro
repro reduce . --build "npm run build" --out ../my-repro
```

`--wrong` keeps [wrong output](https://repro.mantitup.tech/docs/wrong-output) from a command that does not fail. `--record` calls your API once and then [replays its answers](https://repro.mantitup.tech/docs/api-errors) offline. Passwords and tokens are not saved.

`scan`, `--run`, `--test` and `--build` run the project's code with your permissions, many times. Use them only on code you trust.

## What you need

- Node.js 18 or later
- The project's own dependencies, already installed

There are builds for Windows, macOS and Linux, on x64 and arm64. npm downloads only the one for your computer, as an optional dependency, so do not install with `--omit=optional`.

## Learn more

- [Quick start](https://repro.mantitup.tech/docs/quick-start)
- [Documentation](https://repro.mantitup.tech/docs)
- [Source code and issues](https://github.com/Mantitup-Org/repro)

Repro is free software under the [GNU AGPL v3.0](https://github.com/Mantitup-Org/repro/blob/main/LICENSE).

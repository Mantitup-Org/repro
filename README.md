# Repro

**Goal** · Give a maintainer a small example they can run to see the same bug you saw.

Point Repro at a TypeScript project and choose one compiler error. It removes files, statements and type members while that error stays the same. You get a new folder that has already been checked in a clean directory. Your project is never modified.

## Quick start

You need Rust with Cargo, and Node.js on your path. Repro uses no third-party Rust crates. The example project installs its own TypeScript compiler.

```powershell
npm ci --ignore-scripts --prefix examples/shop
cargo run --quiet -- reduce examples/shop --diagnostic TS2322 --out ../shop-repro
```

[The example shop](examples/shop/src) has one mistake in `cart.ts`. With TypeScript 5.9.3 on Windows, Repro reduced it from **4 files to 2** and from **55 lines to 34**. That took 61 compiler runs and about 90 seconds.

The output folder holds the remaining source, the original configuration, the manifest, the lockfile and a short README. That README lists the commands to run, the expected error, the tool versions and whether the clean check passed.

### Try it on a React app

[The storefront](examples/storefront/src) is a small React app made with Vite. It runs in the browser, but a formatted price is passed to a component that expects a number.

```powershell
npm ci --ignore-scripts --prefix examples/storefront
npm run dev --prefix examples/storefront
```

Open the address that Vite prints to see the app. Press `Ctrl+C` to stop it, then reduce the error.

```powershell
cargo run --quiet -- reduce examples/storefront --project tsconfig.app.json --diagnostic TS2322 --out ../storefront-repro
```

Repro reduced it from **13 files to 4** and from **240 lines to 63** in about 45 seconds with TypeScript 7.0.2. The hooks, filters, header and product list are gone. The cart, the price component and the types they need remain.

## Use it on your project

Install the project's dependencies first. Repro runs the TypeScript version in the project's own `node_modules`. It has been tested with TypeScript 5.9, 7.0 and 7.1.

```text
repro reduce <project> --diagnostic <code> --out <folder> [options]
```

| Option | Purpose |
| --- | --- |
| `--diagnostic TS2322` | The error to keep. |
| `--out <folder>` | A new or empty folder outside the project. |
| `--pick <number>` | Choose one error when several have the same code. Repro prints the numbered list. |
| `--project <file>` | Use another configuration file. Vite projects usually need `tsconfig.app.json`. |
| `--install` | Verify with a fresh `npm ci --ignore-scripts`. This uses the network and needs an npm lockfile. |
| `--time-limit <seconds>` | Stop searching and export the best result so far. The default is 600. |
| `--timeout <seconds>` | The longest a single compiler run may take. The default is 60. |

In a terminal, Repro shows its progress on one line and ends with a summary: the size before and after, the error and the files that remain. Set `NO_COLOR=1` to turn colors off, or `CLICOLOR_FORCE=1` to keep them in a log. Scripts can read the output folder from standard output.

Without `--install`, the clean check reuses the packages already installed in your project. The exported README says which check was used. If the check fails, the folder is still written, its README says **UNVERIFIED** and the command exits with code `1`.

## How Repro decides what to keep

1. **Capture the failure.** The compiler runs twice on a copy of the project. Both runs must agree.
2. **Propose a deletion.** Repro tries groups of files first, then top-level declarations, then the code inside them. It repeats until nothing more can go.
3. **Check the candidate.** The same compiler runs on the smaller project.

| Compiler result | Decision |
| --- | --- |
| Same file, code and message. The line number may differ. | Keep the deletion |
| The target error is gone | Restore the code |
| An error appears that the original did not have, such as a missing import | Restore the code |
| The compiler crashes, times out or prints too much | Restore the code and report it |
| Node cannot start | Stop and report the problem |

If the search finishes in time, no single remaining file, statement or type member can be removed on its own. A different order of deletions might still give a smaller result. Repro does not find the root cause or suggest a fix.

Repro turns off `noUnusedLocals` and `noUnusedParameters` while it works, because every useful deletion leaves something unused. The command in the exported README does the same. Both stay on if the error you chose is about unused code.

### Current limits

- Code is deleted, never rewritten. A function that must return a value keeps its `return` statement and whatever that needs.
- Dependencies and enum members are not reduced.
- TypeScript must be installed in the project's top-level `node_modules`, and every source file must be inside the project folder.
- Windows is tested. The Linux and macOS code has been compiled but not run.

## Safety and privacy

- Repro works on a temporary copy. Installed packages are linked into it one by one, so compiler caches cannot reach your project.
- Only files the compiler reads are copied, plus configuration, manifests and lockfiles. Files with names such as `.env` or `credentials.json` are left out. Links that lead outside the project are rejected.
- `repro reduce` type-checks your code and does not run it. It does run the compiler installed in the project, with your permissions. Use a separate sandbox for a project you do not trust.
- Child processes receive a short list of environment variables. They are stopped, along with anything they started, when a limit is reached.
- Exports stay on your computer. Review the remaining code, package names, URLs and messages before you share one.

## Contributing

```powershell
cargo test                        # fast tests, no npm packages needed
npm ci --ignore-scripts --prefix examples/shop
npm ci --ignore-scripts --prefix examples/storefront
cargo test -- --include-ignored   # also runs the real compiler
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

Each folder has one job and its unit tests sit beside the code.

| Path | Responsibility |
| --- | --- |
| [src/reduce.rs](src/reduce.rs) | The deletion algorithm. It takes a list and a check, and knows nothing about TypeScript. |
| [src/runner/](src/runner) | Runs a program with a time limit, an output limit and a small environment. |
| [src/typescript/](src/typescript) | Runs the compiler, parses its errors and judges a result. `helper.mjs` finds removable code with the project's own parser. |
| [src/project/](src/project) | Decides which files matter and manages the temporary copy. |
| [src/shrink/](src/shrink) | Proposes candidates and remembers the answers. |
| [src/export/](src/export) | Writes the result, replays it and creates its README. |
| [src/cli/](src/cli) | Reads arguments and connects the parts. Each command has its own file. |
| [src/cli/ui/](src/cli/ui) | Colors, the logo, sections, bars and the progress line. |
| [tests/](tests) | Runs the finished program from the outside. |

Two common changes are small. A new package manager needs an entry in [package_manager.rs](src/project/package_manager.rs). A new command needs a file in `src/cli` and a case in [args.rs](src/cli/args.rs).

### The bundled demo

`cargo run --quiet -- demo` shows the algorithm on its own. It reduces [a short JavaScript program](examples/checkout.cjs) from **15 lines to 5** in 64 trials, while Node.js keeps reporting the same `TypeError` from the same function.

```js
const cart = { total: 25, items: ["tea"] };
function formatCoupon(order) {
  const code = order.coupon.code;
}
console.log(formatCoupon(cart));
```

To see the first check at work, add `coupon: { code: "SAVE" }` to the cart in the original and run the demo again. Repro stops before it deletes anything because the error has gone away.

## Background

Automatic reduction has a long history. [Zeller and Hildebrandt's paper on delta debugging](https://www.cs.toronto.edu/~chechik/courses18/csc410/delta-debugging.pdf) describes the underlying approach. [Mozilla's Lithium](https://github.com/MozillaSecurity/lithium) provides line-based reduction with a user-defined test. Repro adds the work around the algorithm: choosing a TypeScript error, shrinking a project with several files and checking the result in a clean folder.

## License

Repro is available under the [MIT License](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE). You may choose either one.

Unless you state otherwise, any contribution you submit for inclusion in Repro is licensed under both, as defined in the Apache License 2.0, without additional terms or conditions.

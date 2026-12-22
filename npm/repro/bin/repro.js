#!/usr/bin/env node
"use strict";

// Starts the Repro program for this computer with the same arguments,
// terminal and exit code.

const { spawn } = require("node:child_process");

const { findBinary } = require("../lib/binary.js");

const binary = findBinary();
if (binary instanceof Error) {
  console.error(`repro: ${binary.message}`);
  process.exit(1);
}

const child = spawn(binary, process.argv.slice(2), { stdio: "inherit" });

// Ctrl+C reaches Repro by itself, because it shares the terminal. Wait for
// it to clean up its working folders instead of exiting first. Signals sent
// to this process alone are passed on.
process.on("SIGINT", () => {});
for (const signal of ["SIGTERM", "SIGHUP"]) {
  process.on(signal, () => child.kill(signal));
}

child.on("error", (error) => {
  console.error(`repro: could not start ${binary}: ${error.message}`);
  process.exit(1);
});

child.on("exit", (code, signal) => {
  if (signal) {
    // End the same way, so the shell sees the signal.
    process.removeAllListeners(signal);
    process.kill(process.pid, signal);
    return;
  }
  process.exit(code ?? 1);
});

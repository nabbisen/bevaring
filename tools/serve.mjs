// Serves the built Worker on the loopback address with the pinned runtime.
//
// The project's tools start the local server through this file and not
// through the `wrangler dev` command, because the command cannot switch
// off two things that this server must not have:
//
// - the runtime's debugger. It listens on a port of its own and lets every
//   program on the machine, and every page of another local server, into
//   the running Worker without the key of development sign-in;
// - the registry that announces the server to other local servers, which
//   opens one more port.
//
// Wrangler's interface for programs can switch both off, and it is the
// code the command itself runs. Its name says that it may change between
// versions. The version is pinned (tools/versions.toml), and the
// end-to-end gate checks what this file promises: see
// docs/src/design/security.md.
//
// What this file promises:
//
// - The server serves what was built when it started. It watches no file
//   and loads nothing again.
// - It says that it is ready when the Worker has answered a request, and
//   not before. With `--ready-fd N` it writes `ready` to the descriptor N
//   and closes it. The tool that starts the server believes this word and
//   not the port, where any program could answer.
// - When the runtime cannot start, the server says so and ends.
// - It ends when its standard input ends. The tool that starts it holds
//   that input open and never writes to it, so the server does not
//   outlive the tool, whether the tool is interrupted, fails, or is ended
//   by force.
// - Its end does not wait for the runtime without a limit. The runtime
//   ends with the process that started it.
//
// A signal that asks the server to end ends it as well. That is not this
// file's doing alone: at such a signal the runtime's tool ends the process
// by itself, whatever the handler of this file has done by then.
//
// Usage: node tools/serve.mjs --port PORT --env-file FILE
//                             [--persist-to DIRECTORY] [--ready-fd N]

import { closeSync, writeSync } from "node:fs";
import process from "node:process";
import { parseArgs } from "node:util";

import { unstable_startWorker } from "wrangler";

// The only address the server listens on.
const LOOPBACK = "127.0.0.1";

// How long the runtime may take to stop in order, before this process ends
// without waiting for it.
const STOP_DEADLINE_MS = 10_000;

function say(message) {
  process.stdout.write(`serve: ${message}\n`);
}

function complain(message) {
  process.stderr.write(`serve: ${message}\n`);
}

function refuse(message) {
  complain(message);
  process.exit(2);
}

const { values } = parseArgs({
  options: {
    port: { type: "string" },
    "env-file": { type: "string" },
    "persist-to": { type: "string" },
    "ready-fd": { type: "string" },
  },
  strict: true,
  allowPositionals: false,
});

const port = Number(values.port);
if (!Number.isInteger(port) || port < 1 || port > 65535) {
  refuse("--port needs a port number");
}
if (!values["env-file"]) {
  refuse("--env-file needs the file with the variables of development sign-in");
}
const readyDescriptor = values["ready-fd"] === undefined ? undefined : Number(values["ready-fd"]);
if (readyDescriptor !== undefined && (!Number.isInteger(readyDescriptor) || readyDescriptor < 3)) {
  refuse("--ready-fd needs the number of an open descriptor");
}

// The runtime, once its interface has returned it.
let worker;
// Whether the Worker has answered a request.
let ready = false;
let stopping = false;

// Stops the runtime and ends this process.
//
// A runtime that is ready is asked to stop in order, and is given a limit.
// A runtime that is not ready is not asked: its own stop waits for the end
// of its start, and a start that failed has no end. Ending this process
// ends the runtime either way. That is the runtime's own doing, and the
// end-to-end gate looks for processes that are left.
async function stop(reason, status = 0) {
  if (stopping) {
    return;
  }
  stopping = true;
  say(`stopping (${reason})`);
  if (worker === undefined || !ready) {
    process.exit(status);
  }
  const limit = setTimeout(() => {
    complain("the runtime did not stop in time; ending it");
    process.exit(status || 1);
  }, STOP_DEADLINE_MS);
  try {
    await worker.dispose();
  } catch (error) {
    complain(`the runtime did not stop cleanly: ${error}`);
    status = status || 1;
  }
  clearTimeout(limit);
  process.exit(status);
}

// The ways to end are in place before anything is started: a tool that is
// gone while the runtime starts must not leave a server behind either.
for (const name of ["SIGTERM", "SIGINT", "SIGHUP"]) {
  process.on(name, () => stop(name));
}
const lifeline = "the tool that started the server stopped it, or is gone";
process.stdin.on("end", () => stop(lifeline));
process.stdin.on("error", () => stop(lifeline));
process.stdin.resume();

// What the runtime reports about itself. It prints such a report only at
// a level that nobody sees, so without this a start that fails would fail
// without a word.
function reported(event) {
  const reason = event?.reason ?? event?.message ?? "an error without a description";
  if (!ready) {
    // Nothing has been asked of the server yet, so the text of the report
    // holds nothing of a request.
    const cause = event?.cause?.message;
    complain(`the runtime cannot start: ${reason}${cause && cause !== reason ? `: ${cause}` : ""}`);
    void stop("the runtime cannot start", 1);
    return;
  }
  // The text of a later report may name the address of a request, and the
  // address of sign-in carries the key. Only its kind is printed.
  const kind = event?.source ?? event?.name ?? "of an unknown kind";
  complain(`the runtime reported an error (${kind}). The server goes on.`);
}

try {
  worker = await unstable_startWorker({
    config: "wrangler.jsonc",
    envFiles: [values["env-file"]],
    dev: {
      server: { hostname: LOOPBACK, port },
      // No debugger: not on a port of its own, and not behind the
      // application's port either.
      inspector: false,
      // No registry: `registry` stays unset.
      // The server serves what was built when it started.
      watch: false,
      persist: values["persist-to"],
    },
  });
} catch (error) {
  reported(error);
  // `reported` ends the process; nothing below runs without a runtime.
  await new Promise(() => {});
}
worker.raw.on("error", reported);
worker.raw.on("buildFailed", () => {
  if (!ready) {
    // The runtime's tool has printed what is wrong with the code.
    complain("the runtime cannot start: the Worker could not be prepared");
    void stop("the runtime cannot start", 1);
  }
});

// The port is open from here on.
await worker.ready;
const address = await worker.url;
if (address.hostname !== LOOPBACK || address.port !== String(port)) {
  complain(`the runtime listens on ${address.host}, not on ${LOOPBACK}:${port}`);
  await stop("the runtime listens on another address", 1);
}

// An open port is the runtime's front. The Worker behind it may still be
// loading, and a request waits for it. So the Worker is asked for a page,
// as nobody, and the server is ready when the Worker has answered: with a
// page of its own, which carries the headers of a page.
say("asking the Worker for a page, as nobody, to see that it answers");
const answer = await worker.fetch(`http://${LOOPBACK}:${port}/`, { redirect: "manual" });
await answer.arrayBuffer();
if (!answer.headers.has("content-security-policy")) {
  complain(`the Worker did not answer: the runtime answered ${answer.status} by itself`);
  await stop("the Worker does not answer", 1);
}

ready = true;
say(`the Worker answers on http://${LOOPBACK}:${port}/`);
if (readyDescriptor !== undefined) {
  writeSync(readyDescriptor, "ready\n");
  closeSync(readyDescriptor);
}

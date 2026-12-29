# ADR 0013: The tools start the local server through the runtime's interface for programs

**Status.** Accepted
**Date.** 2026-12-30
**Decides.** Architect

## Context

The local server is the platform's development runtime, started by the
project's tools. Until now the tools ran the runtime's own command,
`wrangler dev`.

The design of development sign-in says that **the key is the control**
([ADR 0007](0007-authentication-by-openid-connect.md)). A security audit
before the first release found a way around the key, and a run confirmed
it ([validation record, Run 6](../design/validation.md#run-6--the-security-audit-before-the-first-release-2026-12-30)):

- The command starts a **debugger**. It listens on a port of its own and
  can also be reached through the port of the application. It accepts a
  client from any program of the machine, and from a page of any other
  local server. A client of the debugger is inside the Worker, where the
  key and the database are, without sign-in.
- The command has no option that switches the debugger off. Only the
  runtime's interface for programs has one. This was read in the pinned
  version, and tried.
- The command also opens a port for a registry of local servers, and
  keeps a log file outside the working copy.

Three smaller findings concern the same place: the tools printed a link
with a name, `localhost`, that also stands for an address where the
server does not listen; a tool that was ended by force left its server
running with a valid key; and the tool believed any program that answered
on the port to be its server.

The first version of this decision was read again by an independent
reader before it was pushed. It held against a request without the key.
Around that, it said more than it did: "ready" meant that the port was
open and not that the Worker answered; a start that failed said nothing,
and a tool ended by force at that moment left its server behind; the
runtime asked the platform for a file at its first start; a setting in
the developer's own shell could switch the debugger back on; and the
gate did not hold all it was said to hold. Points 3, 5 and 6 below are
the corrected ones
([validation record, Run 6](../design/validation.md#what-reading-the-corrections-found)).

## Decision

1. **The tools start the local server through `tools/serve.mjs`**, a
   script of the project that calls the interface for programs of the
   pinned Wrangler with exactly what the server may be: the loopback
   address `127.0.0.1` and one port, the debugger off, no registry, no
   watching of files, the file with the variables of the run, and the
   directory of the local database.
2. **There is one command line for everybody.** `tools/dev.py serve` and
   the end-to-end gate take it from the same function, so what is tested
   is what a developer runs.
3. **The server is tied to the tool that started it**, by two pipes:
   - Its standard input is a pipe that the tool holds open and never
     writes to. When the pipe ends, the server stops. The pipe ends with
     the tool: when it returns, when it fails, and when it is ended by
     force, before or after the server is ready. The stop has a limit of
     its own and does not wait for the runtime without one.
   - It says that it is ready on a descriptor of its own, once the Worker
     has answered a request that the server asks it. The tool believes
     that word, and not whatever answers on the port. A server that
     cannot start says why and ends, and the tool ends with a failure.
4. **The sign-in link names the address the server listens on**,
   `127.0.0.1`.
5. **The tools decide what the runtime's tools take from their
   environment, and nothing around the tools does.** They pin: no
   explorer of the local database, no store of captured requests, no log
   file of its own, no request to the platform for a description of the
   client, and the variables of the Worker from the file of the run only.
   They hand on no setting of the runtime's tools or of Node.js that
   stands in the developer's own shell.
6. **The end-to-end gate holds these promises in a run**, and starts
   every server from a shell that sets what point 5 keeps out: the number
   of listeners and their address, that none of them accepts a debugger
   client or serves a page without the key, that the server watches no
   file, that none of the files named in point 5 is written, that the key
   is in no argument and in no environment of a process, and that no
   process is left when the tool was interrupted, asked to end, cut off
   from its terminal or ended by force, before or after the link, or was
   started on a port that is taken. What the gate cannot hold is listed
   with the limits, in the security design.
7. **What the local server protects against is written down, with its
   limits**, in the
   [security design](../design/security.md#the-local-development-server).
   It keeps a page of another website away from the demonstration. It is
   not a boundary between the programs, the servers or the users of one
   machine.

## Consequences

- `tools/` holds one program that is not Python
  ([ADR 0003](0003-platform-and-stack-baseline.md) names Python for the
  tools). It has no dependency of its own: it imports the pinned Wrangler
  and nothing else.
- The interface carries the word "unstable" in its name: it may change
  with any version of Wrangler. Wrangler is pinned exactly and is
  upgraded only together with the rest of the platform unit, in a change
  of its own, and the end-to-end gate fails when the script no longer
  does what it promises. That the gate can fail was shown by planting
  defects, one at a time; the validation record lists which, and which
  checks no planted defect has reached.
- **The local server does not load a change by itself.** After a build,
  it is started again. A developer who expects the runtime's usual
  behaviour is told so in the development guide.
- The gate counts the listeners of the pinned runtime. An upgrade that
  opens or closes one fails the gate, and the security design is read
  again before the number is changed.
- The tools offer no debugger for a running Worker. The request pipeline
  is plain Rust and is debugged natively, in a test. If a debugger in the
  runtime is ever needed, it gets a switch of its own that says what it
  opens. It is not built.
- The file with the key exists while the server starts, under a name of
  that run alone, and is removed when the server is ready. It stays
  behind when a tool is ended by force during the start. Its key then
  opens nothing, because the server ended with the tool; a later start
  removes the file.
- Two things stay that the tools cannot close, and both are stated in the
  security design: when the tool and the server's own main process are
  ended by force together, the runtime below them goes on serving until
  it is ended by hand; and the runtime's tool keeps a file with a random
  identifier of the installation in the developer's home directory.
- **A risk stays, and it is the project owner's to accept.** A browser
  sends the sign-in cookie, and with it the key, to every server on
  `127.0.0.1` that it visits, and a program or another user of the
  machine can read the local database file. This cannot be closed for a
  server that speaks plain HTTP on a loopback address. It is bounded by a
  rule: a local database holds fictional data and nothing else. The rule
  is stated in the security design, and accepting the remaining risk is
  part of authorizing a release.

## Alternatives considered

- **Keep the command, and give the debugger a port that nobody knows.**
  The operating system lists the port to every program, and the port of
  the application leads to the debugger as well.
- **Keep the command, and say that the local server is open to other
  programs.** The earlier text said so. But a page of another local
  server is not "another program" in the sense a developer expects, and a
  second way around the key contradicts a design whose one control is the
  key.
- **Start the runtime below Wrangler directly.** The project would have
  to keep a second description of the Worker in step with the first, and
  would hold more of the runtime's internals in its own hands.
- **Change the pinned Wrangler.** A copy to maintain with every upgrade.

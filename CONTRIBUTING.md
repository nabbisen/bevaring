# Contributing to Bevaring

Thank you for your interest. This page says how changes reach Bevaring.
The details are in the book:
[Process](./docs/src/project/process.md) and the
[development guide](./docs/src/project/development.md).

## How the project works

Bevaring is schedule-first, design-first and RFC-compliant.

- The [roadmap](./ROADMAP.md) decides what is built and in which order.
  The project owner authorizes it.
- Each piece of work is designed in an [RFC](./rfcs/README.md) and split
  into handoffs. The development team implements handoffs.
- A change that is not part of an accepted RFC starts as an issue, not as
  a pull request. Describe the problem first; a design follows if the
  change belongs on the roadmap.

Corrections of documentation and reports of defects are welcome at any
time, as issues or as small pull requests.

## Before you open a pull request

1. Set up and run the project as the
   [development guide](./docs/src/project/development.md) describes.
2. Run the gates that your change touches, and make them pass. The
   development guide says which they are. Continuous integration runs
   all of them on your pull request.

   ```sh
   python3 -B tools/gate.py policy fmt
   ```

3. Keep one purpose per commit and per pull request. Say what changes and
   why.
4. Update the documents your change makes untrue, in the same pull
   request, and add an entry to [CHANGELOG.md](./CHANGELOG.md) when a
   user or an operator would notice the change.
5. Give the evidence the [process](./docs/src/project/process.md#the-review-request)
   asks for.

## This repository is public

Never commit a secret, a private path, the name or address of a real
machine, the e-mail address of a real person, or data of a real customer.
Examples and tests use fictional names and the reserved example domains
and address ranges. A gate checks this, and so should you.

## Security

Do not report a vulnerability in a public issue. See
[SECURITY.md](./SECURITY.md).

## Licence of contributions

Bevaring is licensed under the [Apache License, Version 2.0](./LICENSE).
By submitting a contribution you agree that it is provided under the same
licence, as section 5 of the licence describes.

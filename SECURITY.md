# Security policy

## The state of the project

Bevaring 0.1.0 is a foundation that runs on a developer's machine with
fictional data. It has no sign-in for real users and is **not ready to
hold real customer data**. The
[security design](./docs/src/design/security.md) says which controls
exist and which arrive with which milestone.

## Supported versions

Before 1.0, only the newest released version and the `main` branch
receive security fixes.

## Reporting a vulnerability

Please report a vulnerability **privately**, through GitHub's private
vulnerability reporting for this repository: open the repository's
**Security** tab and choose **Report a vulnerability**.

Do not open a public issue, discussion or pull request for it.

A useful report says:

- what is affected: the version or commit, and the part of the system;
- what an attacker can do, and what they need for it;
- how to reproduce it, as exactly as you can.

Please do not include real personal data or real customer data in a
report.

## What happens next

- The report is acknowledged, and you are told whether it is accepted as
  a vulnerability.
- A fix is prepared privately and released; the changelog names the
  vulnerability after the fix is available.
- You are credited in the advisory if you wish.

No time limits are promised while the project has no release in
production use. Reports are handled as soon as the maintainers can.

## Scope

In scope: the code and configuration of this repository.

Out of scope: the platform Bevaring runs on, and third-party
dependencies. Please report those to their maintainers. A way in which
Bevaring uses a dependency unsafely is in scope.

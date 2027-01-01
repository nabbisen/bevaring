# Quick start

This page takes you from a fresh copy of the repository to the
demonstration in your browser. Everything runs on your own machine, and
no account with any service is needed. The setup and the first build
download tools and libraries from the public package registries. The
running demonstration sends nothing anywhere.

Bevaring 0.1.0 is a foundation: it shows fictional demonstration data and
has no sign-in for real users. **Do not put real customer data into it.**

## 1. Prerequisites

- Rust, installed with `rustup`
- Python 3.11 or later
- Node.js 22.19 or later, with npm
- a C compiler
- Git

## 2. Get the tools and start the demonstration

From the root of the repository:

```sh
python3 -B tools/dev.py setup
python3 -B tools/dev.py demo
```

`setup` installs the pinned tools into the working copy; it needs no
administrator rights and takes a few minutes the first time. `demo` builds
the application, creates a local database, fills it with demonstration
data, and serves it.

When the server is ready, it prints a **sign-in link**:

```text
dev: Bevaring is running in the environment 'local', on this machine only.
dev: Open this link to sign in as the demonstration user 'manager':

    http://127.0.0.1:8787/auth/development?key=…

dev: The link works until this server stops. Stop it with Ctrl+C.
```

Open that link in your browser. The page says as whom you would sign in:
press **Sign in**, and you are on the start page. Use the link as it is
printed: it names the address the server listens on, and a browser that is
signed in at `127.0.0.1` is not signed in at `localhost`.

The link carries a key that is made anew every time the server starts.
Without it, the application shows no page and answers "Sign-in required":
a page of another website that is open in your browser cannot read the
demonstration. Treat the link like a password for as long as the server
runs.

## 3. Look around

You are signed in as Mika Sato, who manages the Customer Success team of
a fictional company, Sorano Systems.

1. The start page lists your organizations. Open **Sorano Systems**.
2. The account list shows six accounts. One of them, **Kita Robotics**,
   has a raised signal: its open high-priority support tickets grew from
   2 to 4 in the 14 days before support data was last received.
3. Open **Kita Robotics**. The page explains the signal: what was
   counted, how the rule decides, every ticket behind the numbers, and
   what the signal does not tell you. Below it is the timeline of the
   account.
4. Switch the language with the links at the top right: **English** and
   **日本語**.

[Reading the pages](./reading-the-pages.md) explains every part.

## 4. See it as somebody else

Stop the server with Ctrl+C and start it as another demonstration user.
Each start prints a new sign-in link; the old one no longer works. Open the
new link and press **Sign in** again.

```sh
python3 -B tools/dev.py serve --as csm
```

To compare two users side by side, start a second server on another port
in a second terminal, and open its link in the same browser:

```sh
python3 -B tools/dev.py serve --as csm --port 8788
```

| `--as` | You are | You see |
|---|---|---|
| `manager` | Mika Sato, team manager at Sorano Systems | Every account of Sorano |
| `csm` | Kenji Mori, Customer Success Manager at Sorano Systems | Only the three accounts assigned to him |
| `viewer` | Aya Ito, read-only member of Sorano Systems | Every account of Sorano |
| `admin` | Ren Abe, organization administrator of Sorano Systems | No customer content: administration is not content access |
| `other` | Noa Kato, team manager at two other companies | **Kumori Analytics**, whose data is nine days old and says so, and **Hoshi Works**, whose data never arrived, so nothing can be evaluated |
| `inactive` | Taro Endo, whose user is inactive | "Sign-in required", with the reason: the user is not an active user |

Try to open an address of an organization you do not belong to, for
example `/t/kumori/accounts` as `manager`. The answer is "Not found", the
same as for an organization that does not exist.

## 5. Start over

The demonstration data is dated relative to the moment it is loaded.
Three days later the results of Sorano Systems carry the warning "Data
may be out of date" too, exactly as they would if a real source had
stopped delivering. The results themselves stay the same. Load the data
again for fresh results, or delete the local database:

```sh
python3 -B tools/dev.py seed     # replace the data with fresh demonstration data
python3 -B tools/dev.py reset    # delete the local database
```

Loading the data again signs everybody out: open the sign-in link of the
running server again and press **Sign in**.

## If something does not work

There is no button to sign out yet; it comes next. A session ends when the
server stops: nothing of one run opens anything in the next.

For everything else, see the troubleshooting table of the
[development guide](../project/development.md#troubleshooting).

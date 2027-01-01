# Handoff 002-04 — Signing out and the anti-forgery token

**RFC.** [RFC 002, Changing state safely](../../accepted/002-changing-state-safely.md).
**Unit.** `002-04`: U4 of the RFC, its last.
**Depends on.** Units 002-01, 002-02 and 002-03. The change `end_session`
of unit 002-02 and everything of unit 002-03 are used here as they are.
**Decided by.**
[ADR 0014](../../../docs/src/adr/0014-sessions-on-the-server.md) and
[ADR 0015](../../../docs/src/adr/0015-a-change-and-its-audit-event-are-one-batch.md).

## Purpose

After this unit a person can sign out, and the pipeline is whole. Every
page of a person who is signed in has a button "Sign out" next to their
name. The button posts a form that carries the anti-forgery token of the
session; the session ends with its audit event in one batch; the cookie
is removed; the browser arrives at a page that says "You are signed out".
Every refusal of a `POST` has a page of its own words, in both
languages, and says whether anything was changed.

The RFC is built when this unit is approved.

## Background

**What a person sees** is in the RFC, under
[What a person sees](../../accepted/002-changing-state-safely.md#what-a-person-sees).
The addresses and their answers are in the table under
[Sessions](../../accepted/002-changing-state-safely.md#sessions), the
order of the checks and the refusals under
[The pipeline](../../accepted/002-changing-state-safely.md#the-pipeline),
the token under
[The anti-forgery token](../../accepted/002-changing-state-safely.md#the-anti-forgery-token).
This handoff does not repeat them. It says how this unit builds them and
decides what they left to a handoff.

**What is there.** Unit 002-03 built checks 0 to 4, 6, 8 and 9 for the
one form that exists. Its refusals of a `POST` use two pages of 0.1.0 in
the place of their own. `end_session` exists as a port, as a change of
the store and in the store in memory, with its contract tests; no
request calls it.

**What this unit adds:**

| | |
|---|---|
| Check 5 | The anti-forgery token, between who is asking and which address |
| Two addresses | `POST /auth/sign-out` and `GET /auth/signed-out` |
| In every page of somebody | The form of sign-out, with the token |
| The pages of the refusals | Their titles and texts in both languages, and the two closing sentences |
| The stylesheet | The rules of a button, and headings that break between phrases in Japanese |
| The documents | Every page of the book read once more against what the four units built |

### What the owner decided, and three readings

An independent reading of this handoff found five places where it did
not follow the letter of the RFC. The project owner decided each, and
the RFC says so with a dated note at its place:

1. **The page of 409 is not built by this unit** (2027-01-01). The row
   "This was changed in the meantime. The page shows its state now."
   needs the record it speaks of, and no address of this RFC can answer
   it: signing out twice is success, and the form of sign-in is the
   stated exception. It is built with the first form that changes a
   record.
2. **The page "You are signed out" names "the development server"**
   where the RFC wrote "the tool" (2027-01-01): the name that the page
   "Sign-in required" uses for the same link.
3. **Signing out ends the session of the cookie's token also when that
   session opens nothing** (2027-01-02). A user who was made inactive is
   nobody, and their session is still a row that lives: it would open
   the pages again if the user were made active within its lifetime. The
   RFC said that signing out as nobody changes nothing on the server.
4. **The button stands in the header, directly after the name, outside
   the navigation of links, and is not printed** (2027-01-02). The RFC
   said "in the navigation region of the header".
5. **An old tab, after the same browser signed in again, is refused**
   with "This form is out of date", as the table of refusals says
   (2027-01-02). The RFC also said that pressing the button in an old
   tab never ends at a refusal; that sentence is narrowed to what it
   meant.

Three decisions the RFC left to this handoff:

1. **The title of "You are signed out" in Japanese** states a condition
   and not an event, as the English does:「サインアウト済みです」.
2. **The answer to a sign-in or a sign-out whose outcome is not known
   names nobody.** "Signed in as …" may be untrue after it. The page of
   sign-in does the same since unit 002-03. This is a rule of these two
   forms and not of every form.
3. **The cookie is removed where the request held a session token**, and
   not where it held none. To remove what is not there is nothing; and a
   form that another site posts holds no cookie, so its answer changes
   nothing in the browser either.

**The address of sign-in is not judged by check 5.** Its form is the one
form without the token, as the RFC says: the key stands in its place.
Without the key the address answers as the owner decided with unit
002-03, for `GET` and for `POST`: 403 for nobody, 404 for somebody, with
the token or without. For every other address check 5 comes before
check 6, as the table of the pipeline orders them: a person who is
signed in and posts a form without the token of their session is told
"This form is out of date", also at an address that is none.

## Requirements served

- Exit criterion 7 of milestone 0.2.0, as far as this RFC reaches: a
  request that changes something is refused without a session, from
  another origin, and without the anti-forgery token of that session; a
  session ends when the person signs out.
- [SEC-AUTH-03](../../../docs/src/requirements/security.md): the
  defence against forgery, and invalidation on the server by the person.
- Invariants 3, 4, 5, 7 and 9 of the RFC.
- The section
  [Accessibility and localization](../../accepted/002-changing-state-safely.md#accessibility-and-localization)
  of the RFC.

## Change scope

- `crates/gateway`: the secret and the field of the anti-forgery token;
  who is asking; the pipeline; the response; the entry point; the
  routes; their tests.
- `crates/ui`: the frame of a page, the form of sign-out, the page "You
  are signed out", the pages of the refusals, the rules that every page
  test calls; their tests.
- `crates/i18n`: the new texts, in both languages.
- `public/assets/app.css`: the rules of part 7 and nothing else.
- `tools/e2e.py`: part 9.
- The documents of part 12 and `README.md`.

## Non-change scope

- The migrations, `tools/seed.py`, the catalogue of statements and its
  readers, the store, the ports, the store in memory, the database
  adapter. `end_session` is called as it is. If it cannot be, stop and
  ask.
- The form of the session token, its digest, its cookie's name and
  attributes, the lifetime, the reader of a form, checks 0 to 3 and
  their order. The module of the session token gets what the secret
  needs; nothing that is there changes its answer.
- `tools/checks/`, `tools/gate.py`, `tools/heavy.py`, `tools/serve.mjs`,
  `tools/versions.toml`, `deny.toml`, the workflows, `wrangler.jsonc`.
  In particular the contrast check is not changed: part 7 needs no new
  pair of colours.
- The decision records, the RFCs, the roadmap, the requirements and the
  validation record. They are the architect's. Report what you find in
  them.
- No dependency is added.

## Required implementation

### Part 1. Three small items of the review of unit 002-03

The first commit, before anything else:

1. **The form signs in at the exact address only, and a test holds it.**
   The test
   `the_address_of_sign_in_without_the_key_is_no_page_for_a_person_who_is_signed_in`
   holds the exact address for `GET` with the key. The same addresses
   (`/auth/development/`, `/auth`, `/auth/development/x`) and
   `/auth/developmentx` are posted to as nobody, with the form that
   holds the key: the store is asked for no change and no cookie is
   set. Plant the defect (`starts_with` in the place of `==`) and see
   the test fail.
2. **`docs/src/guide/reading-the-pages.md`**: the row "Sign-in required"
   names the button. (Part 12 adds the other rows.)
3. **`docs/src/design/security.md`, "Input"**: one sentence that the
   kind of a body is the text before the first `;` of `Content-Type`,
   and that nothing after it is read, also where the runtime joined a
   second field to the first.

### Part 2. The anti-forgery token

```text
secret = HMAC-SHA-256(key:     the key of the run, as the bytes of its text,
                      message: "bevaring.anti-forgery.v1" ‖ 0x00 ‖ the 32 bytes of the session token)
field  = hexadecimal(mask ‖ (mask XOR secret))       mask: 32 bytes
```

The field is 128 characters of `0` to `9` and `a` to `f`. Its name in a
form is `anti_forgery_token`.

**Known answers.** They are tests.

| Key | Session token | Secret |
|---|---|---|
| `0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKL` | The bytes `00` to `1f` | `5cc40458ec96b0ffc02a5210be0264a5052400cb84bb25e31d7632ea463f4b03` |
| 32 times `A` | 32 times `ff` | `97ee48fa4d09eeb789ff71b1e0f5bf03cd9652e05e2f52b9dcdcd22b6a24402f` |

With the mask of the bytes `20` to `3f`, the field of the first row is

```text
202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f
7ce5267bc8b396d8e803783b922f4a8a351532f8b08e13d4254f08d17a02753c
```

and that of the second row

```text
202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f
b7cf6ad9692cc890a1d65b9accd8912cfda760d36a1a648ee4e5e81056197e10
```

each written here on two lines and being one text of 128 characters.

Two answers that a defect gives, for the first row:

| The defect | It gives |
|---|---|
| The message holds the 64 characters of the cookie and not the 32 bytes | `6d6d833faff1a6c64254cbe427c3f70dd81dede0ac480b1b9ecb69ea4c94d150` |
| The message begins with the words of the token digest | `14a541328f144fb66c700acddd8d2d7d2ed2ace2968d8502427baefd52d5b15c`, which is the token digest itself: what the database holds |

**The check.** A text is the token of a session exactly when it is 128
of the 16 characters, and its second half, XOR its first, equals the
secret of that session. Capital letters are no token. The comparison
takes the same time wherever the two differ, as the comparison of the
key does.

**The rules.**

- The secret is computed in one place: where a request was found to hold
  a session that lives (part 3). Nothing computes it from a cookie that
  opened nothing.
- The secret and the field are held in types of their own whose `Debug`
  form shows nothing of them, as the session token is. The field is in a
  rendered page by design, and so in the `Debug` form of a rendered page
  and of a response, which only tests print. It is in no log and in no
  error.
- The mask comes from the random source of the runtime, new for every
  response (part 8). The pipeline takes it as a value, as it takes the
  time.
- If the secret cannot be computed, the request is answered as where the
  digest cannot be: 500, with the reason in the log.

### Part 3. Who is asking

What a request is told about who is asking becomes one value: **the
person and the anti-forgery secret of their session**, or nobody. The
function that finds the session is the only one that makes it.

The frame of a page changes with it. Today it holds the name of the
person. It holds from now on one value that is the name and the field
together, or nothing. So a page that names a person holds the form of
sign-out, a page that names nobody holds none, and no code can build
the one without the other.

The gateway gives the page the field as a text in a type of the
interface crate that does not print, as it gives the key to the page of
sign-in. The interface crate does not know the secret, the mask or the
session token.

### Part 4. The pipeline of a `POST`

Checks 1 to 3 are as unit 002-03 built them. What follows them, in this
order; the first row that holds answers:

| | The request | Answer | Label | Route in the log |
|---|---|---|---|---|
| 4 | At `/auth/development`, with the key in the form, where development sign-in may be used | As built: check 8 for the field `key`, then the sign-in | as built | as built |
| 4 | The directory cannot say who is asking | 503 or 500, as today | `unavailable`, `error` | `unmatched` |
| 4 | Nobody is signed in; the address is `/auth/sign-out`; development sign-in may be used by this request | Part 5 | | `/auth/sign-out` |
| 4 | Nobody is signed in, otherwise | 403 "Sign-in required" | `unauthenticated` | `unmatched` |
| 6 | Somebody is signed in, at `/auth/development` | 404 | `not_found` | `unmatched` |
| 5 | Somebody is signed in, and the field `anti_forgery_token` of the form is not the token of their session: it is missing, empty, no token at all, or the token of another session | 403 "This form is out of date" | `stale_form` | `unmatched` |
| 6 | The address is a page: every address that `GET` answers with a page or a redirect, `/auth/signed-out` among them | 405, `Allow: GET, HEAD` | `method_not_allowed` | the pattern of the page |
| 6 | The address is not `/auth/sign-out` and no page | 404 | `not_found` | `unmatched` |
| 8 | At `/auth/sign-out`: the form holds a field besides `anti_forgery_token` | 400 "The request could not be read" | `bad_request` | `/auth/sign-out` |
| 9 | At `/auth/sign-out` | Part 5 | | `/auth/sign-out` |

"Development sign-in may be used by this request" is what unit 002-03
built: the environment is `local`, development sign-in is configured,
the request was sent to a loopback host. Where it may not, everybody is
nobody, and the fourth row answers `/auth/sign-out` too.

The fifth row is the address of sign-in without the key, which check 5
does not judge (see the background).

For `GET` and `HEAD`, three rows are new:

| The request | Answer | Label | Route |
|---|---|---|---|
| `/auth/signed-out`, nobody is signed in, development sign-in may be used by this request | 200, the page "You are signed out". No cookie is set or removed | `ok` | `/auth/signed-out` |
| `/auth/signed-out`, somebody is signed in | 303 to the start page. No cookie is set or removed | `redirected` | `/auth/signed-out` |
| `/auth/sign-out`, somebody is signed in | 405, `Allow: POST` | `method_not_allowed` | `/auth/sign-out` |

Everything else is as every address: nobody gets 403 "Sign-in required"
at both addresses where development sign-in may not be used, and at
`/auth/sign-out` by `GET`; a directory that cannot answer gives 503.
The body of the 303 to the start page is the page "Signed in" as unit
002-03 renders it, which is true of the person it answers.

The function that answers `GET` and `HEAD` stays bound to the ports that
read.

### Part 5. Signing out

`POST /auth/sign-out` has one rule: **the session of the token that the
request's cookie holds is ended, if it lives; and a session that opens
the pages is ended only with its anti-forgery token.**

| The request | What happens |
|---|---|
| Somebody is signed in | Checks 5 and 8, then the end of the session |
| Nobody is signed in, and the cookie holds a session token | The end of the session of that token. No field is asked for and none is judged: the session opens nothing, whatever becomes of it |
| Nobody is signed in, and the cookie holds no session token | Nothing is asked of the store. 303 to `/auth/signed-out`, and no `Set-Cookie` |

The second row is the session that ended or expired, where the store
finds nothing to end; and the session of a user who is no longer
active, which it ends.

**The end of the session:**

1. `end_session` is called once, with the digest of the token of the
   request's cookie, the instant of the request, a new identifier for
   the event and the reference of the request. The entry point makes
   the identifier, as it makes those of a sign-in. Nothing of the
   directory is read after the change.
2. **Applied, or nothing changed** (the session had ended, or another
   request ended it a moment before): 303 to `/auth/signed-out`, and the
   cookie is removed. The label is `signed_out` in both cases, and for
   the third row of the table too: the log says that the person is
   signed out, and the audit record says whether a session ended.
3. **An error of the port, whichever:** 503, the page "We could not
   confirm whether this was done" with the reference, the label
   `unconfirmed`, the reason in the log. **The cookie is not touched**:
   the answer claims nothing, and the person opens a page to see.

Being signed out is the state that was asked for, so the button pressed
twice, or in a tab whose session has ended, ends at "You are signed
out".

**Removing the cookie** is one field of the answer, with the name of
the cookie of this port:

```text
Set-Cookie: bevaring_session_8787=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0
```

It is sent with a 303 of sign-out exactly where the request held a
session token. The body of that 303 is the page "You are signed out",
as for nobody.

The address of the redirect is made by the server. Nothing of it is
taken from the request.

### Part 6. The pages

**The form of sign-out** stands in the header of every page that names
a person, directly after the name, outside every `nav`:

```html
<form class="sign-out" method="post" action="/auth/sign-out" autocomplete="off"><input type="hidden" name="anti_forgery_token" value="…"><button type="submit">Sign out</button></form>
```

The button says "Sign out", in Japanese「サインアウト」. The form holds
the field and the button and nothing else. It is on the pages of
refusals and errors too, when they name a person.

`autocomplete="off"` is there because a browser may put back what a form
held when its page is loaded again, a field that is not shown among it;
the field of a session that was replaced would then be sent again from
a page that was just read. Nobody has seen a browser do it to these
pages, which are not stored. If you have a second browser engine, try
it and report what you saw.

**The page "You are signed out"**, at `/auth/signed-out`. It names
nobody and holds no form; its main region holds no link, because the
start page would refuse its reader; its language links keep its
address.

| | English | Japanese |
|---|---|---|
| Title and heading | You are signed out | サインアウト済みです |
| Text | To sign in again, open the sign-in link that the development server printed when it started. The link works until that server stops. | もう一度サインインするには、開発サーバーの起動時に表示されたサインイン用リンクを開いてください。このリンクは、そのサーバーが停止するまで使えます。 |

**The refusals of a `POST`.** The pages of unit 002-03 that stood in
their place are replaced:

| Refused because | Status | Title, English | Text, English | Title, Japanese | Text, Japanese |
|---|---|---|---|---|---|
| Check 2 | 403 | This request did not come from a page of Bevaring | Open the page again and use its button. | このリクエストは Bevaring のページから送信されたものではありません | ページを開き直して、そのボタンを使ってください。 |
| The body is no form | 415 | This kind of request is not accepted | — | この種類のリクエストは受け付けていません | — |
| The body is too large, stated or counted | 413 | The request is too large | — | リクエストが大きすぎます | — |
| The body cannot be read to its end, the form cannot be read, its stated length is no number, or it holds a field the address does not know | 400 | The request could not be read | — | リクエストを読み取れませんでした | — |
| Check 5 | 403 | This form is out of date | You signed out or signed in again after this page was opened. Open the page again and repeat what you did. | このフォームは古くなっています | このページを開いたあとで、サインアウトしたか、サインインし直しています。ページを開き直して、もう一度操作してください。 |
| The outcome is not known | 503 | We could not confirm whether this was done | Open the page again to see its state before you repeat it. | 処理が完了したかどうかを確認できませんでした | もう一度操作する前に、ページを開き直して状態を確認してください。 |

The page of 409 is not built here, and its Japanese words are written
by the unit that builds it.

A request whose head cannot be read at all (check 0) keeps the page "Bad
request" of 0.1.0, as the RFC says, and holds the closing when the
runtime names its method `POST`.

**The closing sentence.**

| English | Japanese |
|---|---|
| Nothing was changed. | 何も変更されていません。 |

The rule, and it has no exception:

- **Every answer to a `POST` that is no 303 holds exactly one of the
  two**: the sentence "Nothing was changed.", in a paragraph of its own
  with the class `outcome`, after the text of the page and before the
  reference; or the title "We could not confirm whether this was done".
- **No answer to another method holds either.**
- "Nothing was changed." is said where the pipeline knows it: everywhere
  but after a change that was asked of the store and did not answer
  with an outcome. That includes the pages of 0.1.0 when they answer a
  `POST`: 400, 404, 405, 500 and 503, and the answer of a Worker whose
  configuration cannot be used.

Build it so that a `POST` cannot be answered with a refusal that has no
closing: the choice is an argument that a refusal of a `POST` needs, and
not something a caller may forget.

The page of an outcome that is not known names nobody (see the
background). The
language links of every refusal of a `POST` lead to the start page, as
unit 002-03 built it.

**The rules that every page test calls** (`crates/ui/src/test_support.rs`)
become:

- a page that names nobody holds no form, except the page that offers to
  sign in, whose rule stays;
- a page that names a person holds exactly one form: `post`, to
  `/auth/sign-out`, with one hidden field `anti_forgery_token` and one
  button of the type `submit`, and nothing else;
- no page holds a form that is sent by `get`, and no form holds a field
  that is shown.

The last rule ends with the first form that a person fills in. Say so
where it is written.

### Part 7. The stylesheet

**A button.** One rule for every `button`, for "Sign in" and "Sign out"
alike:

- the typeface and the size of the text around it;
- the text in `--fg` on `--bg`, and a border of one pixel in
  `--border-strong`: the pairs that the contrast check holds already, on
  the page and in the header;
- at least 44 CSS pixels high and 44 wide, at every width of the
  interface design and in both languages;
- the focus indicator that every other element has;
- no rule of its own for forced colours: the browser's colours for a
  button apply there.

No colour is added and the contrast check is not changed. If a rule you
need is refused by it, stop and ask.

**The form of sign-out** gets what it needs to stand beside the name in
the header, and one rule for paper: it is not printed. A printed page
shows who was signed in and no control. The class `outcome` of the
closing sentence may get a weight, and no colour.

**Headings and the notice break between phrases in Japanese**, where a
browser can do that:

```css
word-break: auto-phrase;
```

for `h1`, `h2`, `h3` and the notice of the environment, and not for the
cells and headings of a table, which have a rule of their own. A browser that
does not know the value breaks as today. The architect tried it on the
stylesheet of `5768095` in Chromium 159 at 320 pixels: the headings of
part 6 and「このデモ環境にサインイン」break between phrases, and the
notice no longer breaks inside「デモ」or「データ」. Show it with your
pictures.

Nothing else of the stylesheet changes, and the page must not scroll
sideways at 320 pixels with the name, the button and the language links
in it.

### Part 8. The entry point

The mask is 32 bytes from the random source of the runtime, made once
for every request that is admitted, `GET` and `HEAD` among them, and
handed to the pipeline. If the source fails, the request is answered
with 500 and the reason in the log, as a `POST` is today; for a `POST`
the page says "Nothing was changed."

A `POST` is handed one identifier more than today, or the one that a
sign-in does not use: the identifier of the event of a sign-out. The
names are yours.

A `GET` is handed nothing that a session could be started or ended
with.

### Part 9. The end-to-end gate

The points 1 to 21 of unit 002-03 stay. Where a point meets a refusal of
a `POST`, it also holds the title of part 6 and the closing sentence.
Point 19 is replaced by point 31. New, each as checks of its own:

**The form and its token.**

22. Every page that names a person holds exactly one form of sign-out as
    part 6 writes it, in both languages; the gate reads it out of the
    page and does not build it. A page that names nobody holds none.
23. The field of two readings of one page differs in its first 64
    characters, and both fields, unmasked, are the secret that **the
    gate computes itself** from the key and the cookie by the formula of
    part 2. The field is not the session token, and the secret is not
    the token digest.
24. No field that the gate read, and no secret, is in anything the
    server printed or in any column of any table.

**Signing out.**

25. The form of a page, sent as a browser sends it: 303 to
    `/auth/signed-out`, and the field `Set-Cookie` exactly as part 5
    writes it. The page there: 200, the headers of a page, no
    `Set-Cookie`, the notice, the heading, no name, no form; in both
    languages. The cookie that was held then opens nothing.
26. The database after it, against before: that one session is ended,
    with the reason `signed_out` and the instant of the request; one
    event more, `session.ended`, whose actor is the user, whose target
    is the session, and **whose reference is the reference of the log
    record of that request**. Nothing else differs.
27. The same form sent again, with the cookie it was read with: 303 to
    the same page, the cookie removed, the database unchanged. As nobody
    **without a cookie**, with an empty form and with a form that holds
    other fields: 303 to the same page, **no `Set-Cookie`**, the
    database unchanged.
28. Signing in, signing out and signing in again works, as each
    demonstration user who is active.
28a. **A session that opens nothing is ended.** In a database of its
    own the gate signs in and then makes that user inactive. The pages
    answer 403. The form of sign-out, sent with the cookie and without
    the field: 303, the cookie removed; the session is ended with the
    reason `signed_out` and has its event. The user is made active
    again: the cookie opens nothing.
29. `/auth/signed-out` as somebody: 303 to the start page, and no
    `Set-Cookie`. `/auth/sign-out` by `GET`: 405 with `Allow: POST` as
    somebody, 403 as nobody.
30. At a host that is no loopback, and in the run without development
    sign-in: `POST /auth/sign-out` and `GET /auth/signed-out` answer
    403 "Sign-in required" and send no `Set-Cookie`.

**Refusals.** For each, the status, the label, the title, the closing
sentence, and that **the database is what it was** and **the session
still opens the pages**:

31. As somebody, with the token of their session: `POST` to a page, 405
    with `Allow: GET, HEAD`; to `/auth/signed-out`, the same; to an
    address that is no page and to `/auth/sign-out/`, 404. The same four
    without the field: 403 `stale_form`. To `/auth/development` without
    the key, with a wrong key, and with the key in the address only: 404
    with the field and without it. As nobody: 403 "Sign-in required" for
    all of them.
32. **Each control alone.** The form of sign-out of somebody, with the
    right field and `Sec-Fetch-Site` of `cross-site` and of `same-site`:
    403 `cross_site`. With `same-origin`, and without `Sec-Fetch-Site`,
    and a field that is not the token: missing; empty; 127 and 129
    characters; in capital letters; with one character changed in its
    first half, and in its second; 128 times `0`; the session token
    twice; and **the field of another session that lives**, which a
    second sign-in of the same user without the cookie of the first
    gives: 403 `stale_form`. And the form that another site would make
    the browser send, with `Sec-Fetch-Site` and without: it holds no
    cookie, and its answer holds no `Set-Cookie`.
33. **An old tab.** A page is read in one session; the browser signs in
    again; the form of the old page is sent with the new cookie: 403
    "This form is out of date". The form of a page that is read again
    then signs out.
34. The form of sign-out with a second field: 400 "The request could
    not be read".
35. **An end that fails.** In a database of its own the gate plants what
    refuses the end of a session. Signing in works there. The form of
    sign-out gives 503 with the title "We could not confirm whether this
    was done", the reference, the label `unconfirmed` and no
    `Set-Cookie`; the page names nobody; the audit record holds no
    event of the batch; the cookie still opens the pages.
36. No answer to a `GET`, a `HEAD` or a method that is none of the three
    holds a closing sentence, and every answer to a `POST` that is no
    303 holds exactly one.

**Reading changes nothing.** Point 21 reads `/auth/signed-out` too, as
somebody and as nobody.

The gate reads every page of the scenario of each user for the form of
point 22, as it reads them for the notice. A run that read none proves
nothing, and says so.

### Part 10. The tests of the pipeline

In the gateway, with the store in memory of the backend.

- **The order**: one request for each row of the tables of part 4, with
  its status, its label, its route, the headers of a page and its
  closing; and for each pair of neighbouring checks one request that
  fails both, which is answered by the earlier one. Among them: a form
  from another origin with the right token; a form without the token to
  an address that is none; a form of sign-out without the token and with
  a second field.
- **The token**: the known answers of part 2, both the secrets and the
  fields. **Over generated masks and tokens**: every masked form of a
  secret is accepted; with any one bit of the field changed it is not;
  the field of another token is not; the field of the same token under
  another key is not. Every text that is not 128 of the 16 characters is
  no token. The `Debug` form of the secret, of the field and of the
  frame that holds it.
- **Signing out**: the three rows of the table of part 5, and the three
  outcomes of the end. For the error, **a store that applies the change
  and then fails**: the answer is 503 `unconfirmed`, names nobody, and
  sets and removes no cookie. Nothing of the directory is read after
  the change. A session of a user who is not active is ended, without a
  field. A request without a session token asks the store for no
  change and gets no `Set-Cookie`.
- **The cookie that is removed**, to the letter, with a port and
  without.
- **The two addresses** where development sign-in may not be used, each
  condition taken away.
- **The closing**: every request of these tests is held to the rule of
  part 6, in one place, as the headers of a page are.
- **`GET` changes nothing**, as unit 002-03 holds it, now with the two
  addresses.

In the interface crate: the pages of part 6 in both languages, the three
rules of the page tests, each planted once and seen to fail.

### Part 11. Planted defects

Each is put in once, the checks are seen to fail, and the file is
restored. A defect that the compiler refuses is reported as that.

| | The defect | Must fail |
|---|---|---|
| a | Check 5 is not made | Tests of the pipeline; the gate, points 31 to 33 |
| b | Check 2 is not made | The test with the right token from another origin; the gate, point 32 |
| c | The secret is computed without the key | The known answers; the gate, point 23 |
| d | The message of the secret begins with the words of the token digest | The known answers; the gate, point 23 |
| e | The mask is the same for every response | The gate, point 23 |
| f | The second half of the field is compared with the secret, without the mask | The test that every masked form of a secret is accepted; the gate, point 25 |
| g | Signing out ends the session and does not remove the cookie | Tests; the gate, point 25 |
| h | Signing out removes the cookie and does not end the session | Tests; the gate, point 26 |
| i | Signing out as nobody is refused | Tests; the gate, point 27 |
| j | "Nothing was changed." is said after an end whose outcome is not known | The test with the store that applies and then fails; the gate, point 35 |
| k | The page of an outcome that is not known names the person | A test; the gate, point 35 |
| l | `GET /auth/signed-out` removes the cookie, for nobody and for somebody | A test; the gate, points 25 and 29 |
| m | The form of sign-out is answered at every address below its own | A test; the gate, point 31 |
| n | A refusal of a `GET` holds the closing sentence | The rule of part 10; the gate, point 36 |
| o | The page "You are signed out" is shown where development sign-in may not be used | A test; the gate, point 30 |
| p | The cookie is removed with the answer to an end whose outcome is not known | A test; the gate, point 35 |
| q | Check 8 is not made for the form of sign-out | A test; the gate, point 34 |
| r | The cookie is removed in the answer to a request that held none | A test; the gate, points 27 and 32 |
| s | Signing out as nobody asks the store for nothing | A test; the gate, point 28a |
| t | The address of sign-in is judged by check 5 | A test; the gate, point 31 |

### Part 12. The documents, read once more

The RFC asks that the documents of all four units are read against what
was built. Read `README.md` and every page under `docs/src`, for every
sentence that the four units made untrue, and correct it. The decision
records, the requirements and the validation record are left as they
are: report what you find in them. The review
request lists each sentence that changed. At the least:

| Document | What it says after this unit |
|---|---|
| `design/architecture.md` | Check 5 in the order of the steps; the two addresses; the table of errors with the new pages and labels |
| `design/security.md` | The threat model with both controls; the list of addresses answered without a session, now three; signing out, built; the anti-forgery token: what it is computed from, that it is not stored, the mask and why; the cookie and its removal; what "Input" says is built; the table of what is left for later |
| `design/ui.md` | The two pages; the form in the header; the rules of a button; that a heading and the notice break between phrases in Japanese where the browser can; the closing sentences; that paper leaves out the navigation and the button to sign out |
| `design/testing.md` | What the tests and the gate hold now; what is still owed |
| `design/domain-model.md` | A session is ended by its person |
| `guide/quick-start.md`, `guide/reading-the-pages.md`, the troubleshooting table | How to sign out; a row for each new page, with what to do; every "there is no button to sign out yet" |
| `reference/glossary.md` | Anti-forgery token |
| `project/development.md` | How a form of a signed-in page is added: the field, check 5, check 8, the closing |

## Module boundaries and constraints

- The gateway computes the secret and the field and makes the check. No
  port, no statement and no page type knows the secret.
- The interface crate renders the field it is given and does not
  depend on the gateway.
- The secret is computed after the session is found, and only then.
- The mask, the time, the identifiers and the session token of a
  request are made at the entry point.
- Nothing under "Non-change scope" changes.

## Tests

Parts 9, 10 and 11. The contract tests of `end_session` exist and are
not repeated.

## Documentation updates

Part 12, and items 2 and 3 of part 1.

## Acceptance criteria

1. A person who is signed in signs out with the button of any page, in
   both languages, with the keyboard only, and arrives at "You are
   signed out".
2. The session that was signed out opens nothing, and its end is in the
   audit record with the reference of the request.
3. The secret and the field are those of part 2, for the known answers.
4. A `POST` of somebody without the token of their session changes
   nothing and is answered 403, and so is one that a browser says comes
   from another origin, each while the other control is satisfied.
5. Signing out twice, and as nobody, ends at "You are signed out"; a
   session that lives and opens nothing is ended by it; and a request
   without a session token changes nothing in the browser.
6. Every row of the tables of part 4 is a test, and the order is tested.
7. Every point of part 9 is shown by the gate.
8. Every answer to a `POST` that is no 303 holds exactly one closing,
   and "Nothing was changed." is never said after an outcome that is not
   known.
9. A page that names a person holds the form of sign-out, and no other
   page does, by the type of the frame.
10. Each planted defect failed what the table names.
11. A button is at least 44 by 44 CSS pixels and is read as a button in
    the light and the dark scheme; no page scrolls sideways at the four
    widths.
12. The module is within the budget. The review request says its size
    before and after.
13. The documents say what is built, and the review request lists the
    sentences that changed.
14. Continuous integration passes all eight gates on the commit that is
    handed in.

## Prohibited shortcuts

- Do not store the secret or the field, and do not put either into a
  cookie.
- Do not compute the secret from the session token alone, and not with
  the words of the token digest.
- Do not compare the field before it is unmasked, and do not accept a
  field for being well formed.
- Do not skip check 5 for somebody because "nothing happens there". The
  one form without it is the form of sign-in, and the one request
  without it is the sign-out of a session that opens nothing.
- Do not sign anybody out by `GET`, and do not make the button a link.
- Do not read the session again after the change to learn what
  happened.
- Do not say "Nothing was changed." where the store was asked to change
  something and gave no outcome.
- Do not take the address of a redirect from the request.
- Do not write a field, a secret or a session token into a log, an error
  or a `Debug` form.
- Do not add a colour, and do not change a check so that a rule passes.
- Do not build the page of 409, a form that a person fills in, or the
  answer 422.
- Do not raise the budget, and do not commit a planted defect.

## Risks

| Risk | What to do |
|---|---|
| The random source is asked for every request | Do not make the mask from anything else, and do not keep one for several responses |
| The gate cannot make a user inactive in its own database, for point 28a | Say how far it got. The test of the pipeline holds the rule either way |
| A button of 44 pixels makes the header scroll sideways at 320, or pushes the language links away | Report it with the picture before you change the size. The header may wrap |
| `word-break: auto-phrase` changes a line in a table or in the English pages | It is for the headings and the notice only. Show the pages of 0.1.0 at 320 in both languages, before and after |
| The gate cannot make the end of a session fail without making sign-in fail | Say how far it got. The test with the store that applies and then fails holds the closing either way |
| A browser sends something with the form of sign-out that the reader or check 8 refuses | A finding: ask. Do not loosen the reader |
| A sentence of a decision record, of the RFC or of the roadmap is untrue after this unit | Report it. Do not change it |
| The rule of part 6 for the closing cannot be held by an argument without a large change of the pipeline | Stop and ask, with what it would take |

## What the reading found

This handoff was read once by a reader that did not write it, against
the RFC, the decision records and the code, before it was handed over.
It changed in these places:

| Found | What was changed |
|---|---|
| Five places did not follow the letter of the RFC, and were written as readings | The owner decided each, and the RFC says so. See the background |
| The address of sign-in without the key would have answered "This form is out of date" to somebody without the token, against the owner's decision of unit 002-03 | Check 5 does not judge that address |
| A form that another site posts holds no cookie, was answered as nobody, and its answer removed the cookie: one control stood against a forced sign-out, not two | The cookie is removed only where the request held a session token |
| A session of a user who is no longer active was not ended by signing out | Part 5, by the owner's decision |
| The gate cannot sign in as two persons in one run | Point 32 asks for a second session of the same user |
| Three planted defects named a check that could pass with the defect in, and four rules had none | Part 11, f, l and p to t; point 25 looks for `Set-Cookie` |
| The button would have been printed | Part 7 |
| "The field is nowhere but in a page" cannot hold for the `Debug` form of a rendered page | Part 2 says which values show it |
| The duration of a page cannot show what the mask costs: the clock of the runtime stands still while a request computes | The evidence no longer asks for it |
| Japanese: two sentences were stiff, and one verb stood for "do again" in two forms | Part 6 |

The reader computed the secrets, the fields and the two answers of a
defect of part 2 again and found them equal, and found that the button
rule and `word-break: auto-phrase` pass the contrast check as it is. It
ran nothing in a browser: whether a browser puts back the field of a
form that is loaded again, and the size of the button in the header, are
this unit's to show.

## Evidence for the review request

The form is `rfcs/templates/review-request.md`. It contains:

- the summary lines of the gates that were run before the pushes, with
  the guard's report, and the run of continuous integration on the
  commit that is handed in; the number of tests and of checks of the
  `e2e` gate, before and after;
- the size of the module before and after;
- the list of tests added, and each existing expectation and each check
  of the gate that had to change, with the reason;
- for each planted defect: what was changed, every test and check that
  failed, with the line of the output that says so, and the checksum of
  the file before and after;
- by hand, in a browser that is driven by keys: signing in, reaching the
  button "Sign out" by the tabulator from the top of a page, signing
  out, in both languages; what the browser sent with the form;
- pictures, in both languages, at the widths 320, 640, 1024 and 1280
  pixels, in the light and the dark scheme at 320 and 1280: the start
  page and the account page with the button; "You are signed out"; "This
  form is out of date"; the page of sign-in with its button; and the
  button with the focus on it. With each, the measured width of the
  document against the width of the window, and the measured size of the
  button;
- the pages of 0.1.0 at 320 pixels in Japanese before and after the rule
  for headings;
- for each acceptance criterion, the test, the check or the picture that
  shows it;
- the output of `git diff --stat` over the unit;
- every sentence of the documents that you changed under part 12;
- every name of this handoff that you changed, and every decision it
  left open, with how it was taken.

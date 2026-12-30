# Reading the pages

This page explains what each page of Bevaring 0.1.0 tells you, and what
it deliberately does not tell you.

## What every page has in common

- The line at the **top of every page** says that this is a demonstration
  environment. It comes with 0.2.0; release 0.1.0 does not have it. Signing in here does not protect data as a real service
  would, so do not enter real customer data. It is there for everybody,
  also when nobody is signed in, and it is printed with the page.
- The **header** shows the organization whose data you are looking at.
  If you belong to several organizations, check it first.
- A band below the header says when the data is **demonstration data**.
- The **language** links switch between English and Japanese and keep you
  on the same page. Your choice is remembered.
- **All times are in UTC**, and say so. Time zones of your choice will
  come later.

## The start page

It lists the organizations you belong to, with your role in each. An
organization is a link when your role can open its pages. When it cannot,
the page says so instead of offering a link that would be refused. An
organization administrator, for example, manages members and has no
access to customer content.

## The account list

One row per account that you may see. A Customer Success Manager sees the
accounts assigned to them; the caption of the table says how many
accounts you can see.

**The window.** The signal compares two moments: the start and the end of
a window of 14 days. The window ends **when support data was last
received**, not at the moment you look at the page. The caption names
that moment, for example: "The window is the 14 days up to 29 Dec 2026,
06:00 UTC." Bevaring says nothing about the time after it, because it
knows nothing about it.

| Column | Meaning |
|---|---|
| Account | The customer |
| Signal | The state of the signal for this account |
| Open high-priority tickets, start of window | How many tickets of priority *high* or *urgent* were open at the start of the window |
| Open high-priority tickets, end of window | How many were open at its end |

**The states of the signal**

| You see | It means |
|---|---|
| ▲ Signal raised | The number of open high-priority tickets grew by at least 2 in the window, and at least 3 were open at its end |
| ○ No signal | The rule was evaluated and its conditions are not met. Many open tickets that did not grow in number are **not** a signal of this rule. |
| Cannot be evaluated | Bevaring has received no support data for this organization. No number is shown, because there is none. This does not mean that all is well. |
| ! Data may be out of date | Support data was last received more than 3 days ago. The state next to it is what was true then. What happened since is not known. |

A result changes only when new data arrives. If a source stops
delivering, the same state and the same numbers stay on the page, and the
warning is added after 3 days. A signal does not disappear, and none
appears, merely because time passes.

Above the table, a note tells you how many support tickets are **not
linked to an account**. They are counted for no account, so a number in
the table can be lower than what you know from your support desk.

## The account page

**The signal** comes first, in this order:

1. **The state**, as in the list.
2. **A warning**, if the data is stale. It says how long ago support data
   was last received, and that the result shows the state at that time.
3. **One sentence** that says what was observed, and up to when. For
   example: "Open high-priority tickets rose from 2 to 4 in the 14 days
   up to 29 Dec 2026, 06:00 UTC." When there is no signal, the sentence
   gives both numbers, and a second sentence says that the conditions of
   the signal are not met. On stale data that sentence says that they
   were not met when data was last received, and that this does not mean
   the account is doing well now.
4. **When it was evaluated**, and **when support data was last
   received**. The signal is calculated when you open the page, from the
   data as it was last received. Opening the page later gives another
   result only when new data has arrived.
5. **How this signal is determined**: the conditions of the rule in
   words, with its name and version. When the rule changes, the version
   changes.
6. **Evidence**: every ticket that was counted, with the reason it was
   counted:

   | Counted as | The ticket… | Counts in |
   |---|---|---|
   | Opened in the window, open at its end | was opened in the window and was not resolved at its end | "end of window" |
   | Open before the window, open at its end | was already open at the start of the window and still open at its end | "start of window" and "end of window" |
   | Open before the window, resolved in it | was open at the start of the window and was resolved in it | "start of window" |

   You can check the two numbers of the sentence against this table.
7. **What this signal does not tell you**:
   - It uses the latest priority recorded for a ticket. A ticket that was
     raised to high priority later counts as high-priority from the day
     it was opened.
   - Tickets that are not linked to an account are not counted.
   - It observes demand on your support. It does not measure how
     satisfied the customer is, and it does not predict a renewal.

**The timeline** follows: the touchpoints of the account, newest first,
grouped by day. Each entry says what kind of touchpoint it is, when it
happened, which source reported it, and when Bevaring received it. The
timeline shows the 50 most recent entries, and says so when there are
more.

## Refusals and errors

| You see | It means | What to do |
|---|---|---|
| Not found | The address is not a page, or it belongs to an organization or an account that you cannot see. Bevaring does not say which. | Check the address. If you should have access, ask an administrator of your organization. |
| Sign-in required | Nobody is signed in in this browser | In 0.1.0: open the sign-in link that the development server printed when it started. The page says so. If it says that the development user is not an active user, load the demonstration data or start the server as another user. |
| Access denied | You belong to the organization, and your role does not include the permission the page names | Ask an administrator of your organization for that permission |
| Temporarily unavailable | Bevaring could not read its data | Try again. If it persists, report the reference shown on the page. |
| Something went wrong | A defect | Report the reference shown on the page |
| Method not allowed, Bad request | The request was not one a page accepts, or could not be read. A browser that follows the links of Bevaring does not send such a request. | Go back to the start page |

## What Bevaring 0.1.0 does not do

It does not collect data from your systems, it has no sign-in for real
users, and you cannot record an assessment or an action yet. The
[roadmap](../project/roadmap.md) says which milestone brings each.

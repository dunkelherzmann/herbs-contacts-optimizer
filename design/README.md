# Mockups

Rough mockups of every main window: arrangement and proportions only, neutral greys instead of the Finder
colours, placeholder icons. Each SVG has a PNG beside it. Orange numbers point to the rows of
`references.md` (where each idea comes from); `layout.md` lists each window's parts and the ☰ menu.
`sh design/render.sh` draws everything (`mockups.py`, `icons.py`) and renders the PNGs with headless Microsoft Edge, the mockups at twice the size.
The `-small` pictures are 860 x 468 (the title bar on top of 440).

**Awaiting Herbert (2026-11-30):** the main window (`main-*`, `filters`, `copy-to`, `empty`), the title bar A or B (`titlebar-*`), the icon
(`icons`), and Check Numbers with Telegram (`number-types*`; what he approved without Telegram is in the history).

Settled: Search and Filter at the left of the toolbar, the buttons at the right, Keep on Top and ☰ at its right end (his sketch,
2026-11-30); Copy To / Move To are in both the
ticked-contacts bar and ☰ Edit; the wizard's final preview comes before the summary.

**Approved by Herbert (2026-11-28):** the Toolbox, its steps, the wizard and the editor open in the main area beside
the sidebar instead of as dialogs over a dimmed window (`toolbox`, `toolbox-step`, `wizard-*`, `editor`).

| Mockup | What it borrows, and from where | What differs from the window today |
|---|---|---|
| `main-light.png`, `main-dark.png` | pictures in list rows (GNOME Contacts); the ticked-contacts bar (GNOME's selection bar, Outlook's Move); picture header in details (Thunderbird, macOS Contacts); duplicate count (macOS Contacts, ContactsMate, reference app) | toolbar order of his sketch, Keep on Top and ☰ at the right end; "Find Duplicates (3)"; pictures or initials in rows and details; Copy To / Move To / Edit Ticked / Delete bar; E-mail column ends in "…" instead of being cut; no "Add an account…" |
| `empty.png` | Thunderbird's empty-book placeholder | no "Add an account…"; the line names more formats |
| `filters.png` | Thunderbird keeps search above the list; the filter rows are the app's own (spec 3.2) | "Remove" becomes "−"; Done at the bar's right end; "No contact selected" in the details pane (the one match, Dana Müller, has no e-mail address) |
| `copy-to.png` | reference app's copy targets, Outlook's Move | new (queued request); one even veil over the whole window, details pane included, lighter than today's dim |
| `toolbox.png` | the reference app's toolbox screen; grouped list rows | approved: a list in the main area, one row per tool with its line and "›", instead of a dialog of wide buttons |
| `toolbox-step.png` | ContactsMate (choose the card to keep, compare before merging); GNOME and Thunderbird edit in the pane | approved: in the main area instead of a dialog over a dimmed window; "‹ Toolbox" to go back; Delete in red; pictures on lines |
| `wizard-start.png` | the reference app's wizard step chooser | approved: in the main area; empty progress strip; Cancel and Start at the right |
| `wizard-step.png` | reference app's step-by-step wizard | approved: in the main area; progress strip; one value per line, the one the contacts share; Delete Contacts in red |
| `wizard-preview.png` | reference app's final screen before overwriting | new (queued request), after the last step and before the summary: All · Changed · Deleted, one mark per row, the contact after the run with the details pane's picture-and-name header |
| `wizard-summary.png` | reference app's statistics screen | before, after, modified as three figures; a table per step: Found, Deleted, Merged, Repaired, Added |
| `editor.png` | Thunderbird's edit form (picture beside the name, a group per kind with its own Add); GNOME's Cancel/Done in the pane header | approved: in the details pane instead of a dialog; names in two columns; new groups: Instant Messaging, Organizations (several, each with its address), Relatives; Delete Contact at the end |
| `number-types.png`, `number-types-business.png`, `number-types-empty.png` | libphonenumber's and Twilio's types, Woosender's number-type filter | new (asked 2026-11-30), approved 2026-11-30: types with counts beside the numbers; `toolbox.png` gained the row that opens it |
| `number-types-details.png` | Android keeps label and number apart | approved 2026-11-30: a small grey type on a number's row |
| `number-types-filter.png` | Woosender's number-type filter | approved 2026-11-30: Filter by Number type |
| `number-types-check*.png`, `number-types-telegram.png`, `number-types-filter-telegram.png` | diallers' outcome buttons and keys; WhatsApp's and Telegram's number links | approved and built for WhatsApp; Telegram and the name Check Numbers await him |
| `number-types-filter-whatsapp.png` | Woosender's filter | approved 2026-11-30: Filter by WhatsApp; the answers are also in `number-types.png` and `number-types-details.png` |

The wizard pictures share one worked example (5 before, 3 after, 3 modified), set out in `layout.md`.

Sources and evidence: `.investigation/design-refs.cany` and `.investigation/design-refs/` (untracked).

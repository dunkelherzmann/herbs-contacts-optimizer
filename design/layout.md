# Layout of each window

Rough arrangement only: no final spacing, colours or icons. Numbers point to the rows of `references.md`.
The same layout on macOS, Linux and Windows; only the title bar and its window buttons are each system's own.
Each system keeps its own separate title bar: the toolbar never runs into it (project rule).

## Main window (`main-light.svg`, `main-dark.svg`)

1. Title bar: the system's own, smallest size, "Herb's Contacts Optimizer" only (1).
2. Toolbar (Herbert's picture, 2026-11-30), at the left: Search
   field, Filter (count); at the right, ending at the edge: Open, Save, Export, Find Duplicates (count), Wizard, Toolbox, New
   Contact, then Keep on Top (pin) and ☰ Main Menu at the right end (2-5).
3. Sidebar: ADDRESS BOOKS with count, "(read-only)", unsaved dot; Open a file…; Merge Address Books at the foot (6).
4. Contact list: header (tick-all, Name, Phone, E-mail, sortable), rows with tick box, picture, name, phone,
   e-mail (7, 8); the ticked-contacts bar at its foot while any are ticked (9).
5. Details pane: Edit and Delete at the top right, picture with name and title, then Phones (each ends with "−", with Put Back under them), E-mails,
   Addresses, Other, Note (10).
6. Status line: shown, ticked, unsaved at the left; last message at the right (13).

Other states: no address book (`empty.svg`, 15), filters open (`filters.svg`, 14), Copy To dialog (`copy-to.svg`, 33).

## Work views in the main area (16), approved by Herbert 2026-11-28

Sidebar, toolbar and status line stay; the toolbar rests except Keep on Top and ☰.

- **Toolbox** (`toolbox.svg`): title and one line; the tools in four groups, one row each with its line and
  "›" (34); Close at the right. A row opens its step.
- **Toolbox step** (`toolbox-step.svg`): "‹ Toolbox", title, one line; tick-list header (17); lines (18);
  preview (19); footer with Close and the step's button (20).
- **Merge Contacts, one at a time** (asked by Herbert 2026-11-30): "N SIMILAR CONTACTS", the count ticked and
  Preview; a row per entry: tick box and name, one value, Into, Edit, Delete; Previous, Next Found · Leave, Select.
- **Wizard start** (`wizard-start.svg`): the empty progress strip; title and line; "11 of 11 ticked", Select All,
  Deselect All (17); the 11 steps ticked, each with its line (35); Cancel and Start at the right.
- **Wizard step** (`wizard-step.svg`): progress strip (21), "STEP N OF 11", title, line; tick-list header (17);
  lines with one value each, the one the contacts share (36); footer Cancel Wizard · Skip, step button (22).
- **Wizard final preview** (`wizard-preview.svg`), after the last step and before the summary: All · Changed · Deleted (23); marked list (24); the chosen
  contact after the run (25); footer Undo All · ‹ Back, Keep Changes.
- **Wizard summary** (`wizard-summary.svg`): before, after, modified (26); table per step (27); Undo All · Done.
- **Editor** (`editor.svg`): the list narrows; the pane shows Edit Contact with Cancel and Save Contact (28);
  picture and name fields (29); Phones, E-mails, Instant Messaging (30), Organizations (31), Relatives (32),
  Addresses, Websites, Dates, Groups, Note; Delete Contact at the end. The pane scrolls: the picture shows
  Addresses cut off at the bottom.
  Each organization (31) holds company, department and title on its row; its own address opens under the row.
  Addresses, Websites, Dates (birthday, anniversary), Groups and Note follow the same pattern as the groups drawn.

## Number Types (asked and approved by Herbert 2026-11-30)

Work view, read-only (`number-types.svg`, `number-types-business.svg`, `number-types-empty.svg`), opened from the
Toolbox's OVERVIEW group (43). No wizard step; this view sends nothing anywhere. The toolbar and sidebar rest, as in every step.

Parts, in order:

1. "‹ Toolbox" (16), title, and three lines always shown: "The type is told from the number alone; whether it is on
   WhatsApp is the answer you recorded. Nothing is changed here." "A shop or office on an ordinary mobile or fixed number can't be told apart from a person." (40) and "Not on WhatsApp is no
   proof that a number is dead, least of all in the USA; on WhatsApp doesn't show whose it is." (52).
2. "Numbers without a country code are from" and the country dropdown (38), the same countries as in Country Codes.
   It only says how to read such numbers; putting the code into them stays Country Codes' work.
   At the right end of that row, Check on WhatsApp (46): opens the view below.
3. TYPES (37): the seven types, always in this order, each with its count of distinct numbers; a type with none is
   greyed and can't be chosen. The counts add up to all the numbers (584 in the picture).
   Beside each count, under ON WHATSAPP (47): Yes, No and Not Checked, which add up to it (37 checked in the picture).
4. The chosen type's name as heading, one line saying what it means (44), then one row per distinct number, by name:
   contact, number as written, "on WhatsApp" or "not on WhatsApp" in grey, nothing when not checked,
   "›" (39). Beside the heading, a dropdown (48): Any answer, On WhatsApp, Not on WhatsApp, Not checked. "No numbers with this answer" when
   none is left. Only this list scrolls. A number in several contacts is one row, "Carla Esquivel and 1 other".
5. Footer band: Close (Esc), no main button (20).

It looks at the whole address book shown, whatever the search and the filters hide. Distinct means the same number
once its spacing and, where missing, its country code are put right. Contacts without a name show as they do in the list.

**Going to the contact:** a press on a row (or Enter on it) closes the view and selects the contact, scrolled into
sight, with its details open. A number in several contacts first asks which, in a small menu of their names. A search
or filter that hides the contact stays as it is: the details open, the list just has no highlighted row. Toolbox, Number
Types again comes back to the same type and place in the list.

**Words per type**

| Type | Line under the heading | In the details pane | In the filter | Holds |
|---|---|---|---|---|
| Mobile | Numbers in a range used only for mobile phones. | mobile | a mobile number | mobile |
| Fixed Line | Numbers in a range used only for fixed lines. | fixed line | a fixed line | fixed line |
| Fixed or Mobile | The US, Canada and a few more countries share one range for both, so it can't be told. | fixed or mobile | a fixed or mobile number | shared ranges |
| Business Line | Toll-free, shared-cost, premium-rate and company-wide numbers. | business line | a business line | toll-free, shared cost, premium, company-wide |
| Internet | Numbers in a range used for calls over the internet (VoIP). | internet | an internet number | VoIP |
| Other | Pager, voicemail and personal numbers. | other type | another kind of number | pager, voicemail, personal |
| Unknown | Not a valid number in its country, or no country to read it by. | unknown type | an unknown number | everything else |

**Hover texts**

- ‹ Toolbox: "Back to the Toolbox". Close: "Close Number Types (Esc)".
- Check on WhatsApp: "Open each number in WhatsApp yourself and record the answer".
- Answer dropdown: "Show only the numbers with this answer". Not Checked of Unknown: "5 of these can't be opened".
- Country: "How to read numbers without a country code; 19 here have none. The numbers are not changed." With none:
  greyed, "Every number has a country code."
- A type: "Show the 28 fixed lines"; with none: "No numbers of this type here".
- A number: its exact kind and country ("Toll-free line, Costa Rica"), where it is saved ("Saved in Banco Ejemplo as
  work", one line per contact), "read as Costa Rica (+506)" if it has no code, "Click to go to the contact".
- An unknown number: the reason first: "Too short for Costa Rica", "Too long for …", "No such range in …",
  "No country code, and no country chosen" or "Not a phone number".

**Remembered:** the country, between starts (the details pane and the filter read numbers by it too); it starts as the country code most
numbers have, else the system's own country, else "Choose a country". The type, the answer shown and the place in the list, until the
app quits or another address book is shown; it opens on the first type that has numbers.

**Empty state:** "No phone numbers in this address book"; no country, types or list, only Close.

**Nothing changes:** no contact, label or number is written, the address book isn't marked unsaved, so there is nothing
to undo. Types are worked out when shown and never saved in a file.

The answers on WhatsApp are kept apart (below).

**The smallest window** (860 x 440): the title goes beside the back button, the three lines become one ("Told from the number alone. A No is no
proof that it is dead, a Yes doesn't show whose it is."), and in a narrow list the answer, then the name's end, give way before the number.

**Details pane** (`number-types-details.svg`, 41): the type in small grey type at the right of a number's row, before its "−",
left out where the saved label already says it (mobile on a mobile number). The label stays the file's own. Hover
on the number: exact kind, country and reason, shown for every number, also where the word is left out.
After the type comes the answer (49): "mobile · on WhatsApp", "fixed line · not on WhatsApp", nothing when not checked. Its hover lines:
"Not on WhatsApp, recorded 2026-11-30", "That is no proof that the number is dead"; for a Yes, "This shows it is in use, not whose it is".
In a narrow pane the type gives way first, then the answer, before the number does. The contact list and the editor show no types.

Each number's row ends with a small "−" (63, asked by Herbert, being built): it deletes that number at once, and a line under PHONES says
"Deleted 2663 6768" with Put Back. The type and the answer stand before it.

**Filter bar** (`number-types-filter.svg`, 42): Filter by "Number type", Match Has or Lacks, Value one of the seven.
Has: at least one of the contact's numbers is of that type. Lacks: none is, so a contact without numbers counts too.
"a mobile number" doesn't include fixed or mobile ones. Hover on the value: "The kind of number, told from the number alone".
A second filter (50, `number-types-filter-whatsapp.svg`): Filter by "WhatsApp", Has or Lacks, "a number on WhatsApp", "a number not on
WhatsApp" or "a number not checked". Numbers that can't be opened count as not checked. Filters look at the contact, so a type and an
answer may come from two of its numbers; for one number's type and answer together, use the Number Types view.
The first dropdown is wide enough for "Number type", in every row.

**☰ and commands:** no new menu item (the Toolbox's tools have none of their own) and no command-line command.
**Same on every system:** no words or keys differ.

## Check on WhatsApp (asked and approved by Herbert 2026-11-30)

Work view (`number-types-check.svg`; `-check-country`, `-check-delete`, `-check-done`; in the smallest window `-check-small`,
`-check-small-delete`), from Number Types or the Toolbox (46). The button
at the top left goes back to whichever opened it.

Parts, in order:

1. "‹ Number Types" or "‹ Toolbox" (16); at the right "37 of 584 numbers checked", a bar, "5 can't be opened" (51).
2. Title, and three lines always shown: "You open a number in WhatsApp and record what it shows. The app itself asks WhatsApp nothing.", "No
   is no proof that a number is dead, least of all in the USA, where many people don't use WhatsApp." and "Yes shows that the number is
   in use, not whose it is." (52).
3. The country of numbers without a code (38): the same setting as in Number Types.
4. The contact (53): picture, name, title and company; at the right "5 numbers, 3 checked".
5. A row per number of the contact, all of them, in the file's order; only these rows scroll. Saved label, number as written, type; Open in
   WhatsApp (54); Yes and No (55), neither chosen while not checked; the date recorded in grey; "−" at the right end (56). The type is left out
   where the saved label already says it, as in the details pane. A small second line says "opens +506 8300 0135" when the code comes from
   the country above, or "also in Ana Lizano" when others have it too. The current row is marked.
6. The keys, in one quiet line (58).
7. Footer: Undo (60) at the left; Close, ‹ Previous, Next Unchecked › (61) at the right, all grey: Return opens a number, so none is the main
   button.

**The smallest window** (860 x 440, beside WhatsApp): all the numbers' buttons stay whole and at least two rows stay in sight, four as
drawn, three with the Deleted line. What gives way, in this order. In a low window: the keys line (the hover texts still name the keys), the picture and company, the
first line under the title, the bar and "can't be opened" (both in the progress's hover text); then the title goes beside the back button, the two
limits become one line, "No is no proof that a number is dead, least of all in the USA; Yes doesn't show whose it is.", and the country moves to the
contact's line as "No code:". In a narrow window: the type, then the date (both in the number's hover text), then "opens …" and "also in …" end in "…".
A long name ends in "…" before the count does. The sidebar can't be dragged wider than leaves the rows whole. The title bar is on top of the 440.

**Order:** every contact with a number, in the list's order, whatever the search and filters hide. It opens on the first contact with an
unchecked number that can be opened; with a contact selected, on that one. Next Unchecked goes to the next such contact, starting over
from the top after the last. Previous goes back to the contact before, checked or not.

**Keys:** ↑ ↓ number; O or Return open; Y yes; N no; C take the answer back; ← previous; → next unchecked; ⌘Z (Ctrl+Z) undo; Esc close. They work
while no dropdown or question is open. Recording Yes or No moves to the next unchecked number, and after the contact's last one to the next
contact with one, so checking is O, look, back to this window, Y or N. Pressing the chosen answer again, or C, takes it back; a chosen
answer's own key just leaves it. C and a press with the mouse stay where they are. The app draws the
arrows itself. "−" has no key of its own, so it can't be hit by mistake. Keep on Top keeps this window in sight beside WhatsApp.

**Open in WhatsApp** opens `https://wa.me/` and the full number, digits only, without any text, in the browser, which hands it to WhatsApp or
WhatsApp Web. No message is written or sent. The app makes no request and reads nothing back; the browser and WhatsApp do see the
number, as with any link. Opening records nothing: only Yes or No does. An extension is left out. If no browser opens, the status line says so.

**A number that can't be opened** (57) has the reason in place of its buttons: "No country code: choose a country above to open it", "Too short for
Costa Rica: it can't be opened", "Not a phone number: it can't be opened". No answer can be recorded, since there is no full number to keep it under.
It stays in the 584, is counted as "can't be opened", and Next Unchecked passes over it. Changing the country changes which full
number is meant, so an answer recorded under another country shows no more, and comes back with that country.

**What an answer is worth:** Yes: the number is in use; numbers are given out again, so it may be someone else's. No: no account today; fixed
lines, people without WhatsApp (common in the USA) and dead numbers look the same. The app draws no conclusion, marks nothing as dead,
and neither the wizard nor any tool uses the answers to tick or delete anything.

**Deleting a number** (`-check-delete`): "−" at the row's end, the same as in the details pane: the number goes from this contact at once, without a
question, and a line under the rows, which doesn't scroll with them, says "Deleted +506 2200 0131" with Put Back, which restores its row and label where they were.
One line only, showing the latest deletion of this contact. A second deletion takes the line over; putting that one back shows the first again: last
in, first out, the same list as in the details pane, and like there as long as nothing else changed in the contact (answers don't count). Never
automatic, one number at a time, and the number's answer stays. The address book becomes unsaved; the file changes only when he saves. If it was the
contact's last number, the contact and the line stay in sight until he moves on. "−" is greyed in a read-only address book; recording works there.

**Hover texts:** Open: "Open +506 8300 0135 in WhatsApp (O)". Yes: "WhatsApp has this number (Y): in use, not whose". No: "WhatsApp doesn't have this
number (N): no proof that it is dead". The chosen one: "Press again to take it back (C)". Number: kind, country and reason, date recorded. Date: "Recorded 2026-10-02". "−": "Delete this number
from the contact; Put Back restores it. Not on WhatsApp is no proof that it is dead". Next Unchecked: "The next contact with a number not checked (→)". Previous: "The contact before (←)". Undo: "Take back the
last thing done here (⌘Z): +506 8300 0132, Yes". Can't be opened: "Not valid, or without a country code".

**Where the answers are kept:** in the app's own folder (spec 7), in a file of their own, `number-answers.json`, saved at each press. Keyed
by the full number (+50683000135), not by contact or address book: the same number has the same answer in every contact and file, and
merging, renaming or moving contacts loses nothing. Each holds the service, the answer and its date. Nothing is written into
the contacts file, its copy or an export, and recording doesn't mark the address book unsaved, unless one day he asks for it. They stay when a
number or contact is deleted.

**Backup:** a copy of the file goes to the app's backups folder when the view opens and something has changed since the last, and
before each backup of the contacts; the ten newest are kept. Restore Backup's question gets a tick, "Also the WhatsApp answers", off at
first. A file that can't be read is set aside, never overwritten, and the app says so.

**What Undo does:** one way back. Undo in the footer, ⌘Z (Ctrl+Z), takes back whatever was done last in this view, an answer recorded, changed or
taken back, or a deletion, one at a time back to the view's opening, and goes to the number it changed. An answer returns to what it was, with its
old date; a deleted number returns to its place, exactly as Put Back does. Put Back is the same step for the contact's latest deletion: it
also takes that deletion off Undo's list, so neither does it twice; answers recorded since stay. Leaving the view ends
Undo: then an answer is changed on its row, and a deleted number still has Put Back in the details pane. The wizard's Undo All never touches
the answers.

**States:** no phone numbers: "No phone numbers in this address book", only Close. All checked: "Nothing left to check" with the figures,
Next Unchecked greyed (`-check-done`); Previous still goes back. Undo is greyed with nothing to take back. **Remembered:** the contact, until the app
quits or another address book is shown. **Closing** loses nothing recorded.

**Telegram** (59, `number-types-check-telegram.svg`): a sketch, not decided. It would take a second line in each row with its own Open, answer and
date; nothing else moves. Its No is worth less: people can hide themselves from being found by number.

**☰ and commands:** no menu item and no command-line command, as for the Toolbox's other tools. **Per system:** ⌘Z on the Mac, Ctrl+Z
elsewhere; nothing else differs.

## The worked example in the wizard pictures

`Messy.vcf` holds 5 contacts: ANA GARCÍA, bob stone, Stone Bob, a contact with only info@acme.example, and Broken.
The run: Inner Duplicates repairs bob stone; Merge Contacts merges Stone Bob into it; Invalid Contacts deletes
Broken; Fill In Empty Names names the third "info"; Capitalization fixes ANA GARCÍA and bob stone. So 5 before,
3 after (one merged away, one deleted), 3 modified; the preview shows Changed 3 and Deleted 2 (Stone Bob, Broken).

## ☰ Main Menu

- **File:** Open… (⌘O), Save (⌘S), Export… (⇧⌘E), Merge Address Books, Close Address Book, Restore Backup…
- **Edit:** Undo, Redo (queued), Edit Contact, New Contact (⌘N), Edit Ticked Contacts…, Copy To…, Move To… (also in the ticked-contacts bar),
  Delete (⌫), Select All (⌘A), Deselect All (Esc)
- **View:** Show Filters (⇧⌘F), Clear Filters, Sort By ▸ (Name, Last Name, Phone, E-mail, File Order),
  Appearance ▸ (As the System, Light, Dark), Keep on Top
- **Tools:** Find Duplicates (⌘D), Delete Duplicates…, Optimization Wizard, Toolbox
- **Help:** About Herb's Contacts Optimizer
- **Last:** Quit Herb's Contacts Optimizer (⌘Q) on the Mac, Quit (Ctrl+Q) on Linux, Exit (Ctrl+Q) on Windows

No Accounts menu (accounts removed 2026-11-28).

## Closing the window

Closing or quitting with unsaved changes, or with something typed in an open form, asks first: Cancel (default) goes back,
Quit Without Saving loses it. What was open stays in sight behind the question.

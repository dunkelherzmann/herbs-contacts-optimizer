# Layout of each window

Rough arrangement only: no final spacing, colours or icons. Numbers point to the rows of `references.md`.
The same layout on macOS, Linux and Windows; only the title bar and its window buttons are each system's own.
Title bar: A, chosen by dunkelherzmann 2026-11-30; every picture but `titlebar-b-*` shows A, as built.

## Main window (`main-light.svg`, `main-dark.svg`, `main-small.svg`, `main-menu.svg`, `main-menu-small.svg`): approved by dunkelherzmann 2026-11-30

Approved and built before, unchanged here: the toolbar and its order (his sketch, #37), Keep on Top and ☰ (#37), the numbers' types, answers,
"−" and Put Back in the panel (#39, #40), "Open a file…" (#36), Quit (#36). Everything else below: approved 2026-11-30.

1. Title bar (1): A or B, below.
2. Toolbar, at the left: Search, Filter (count); at the right, ending at the edge: Open, Save, Export, Find Duplicates (count), Wizard,
   Toolbox, New Contact, then Keep on Top (pin) and ☰ Main Menu (2-5). In a narrow window Search shrinks first, to 60 points, then
   Find Duplicates moves its count to its hover text. The smallest window is 860 wide.
3. Sidebar (6): ADDRESS BOOKS (semibold small heading), each with its count, "(read-only)", unsaved dot; the shown one is a row filled
   with the selection colour, white text; "Open a file…" under them; Merge Address Books at the foot, grey until two or more are chosen.
4. Contact list: header (tick-all, Name, Phone, Email, sortable) (7); rows with a tick box that has a clear outline, filled with the accent
   and a white tick when ticked; picture or initials in a circle; name, phone, email (8). The selected row is filled, white text. Columns
   shrink together, a value that doesn't fit ends in "…", and in a narrow list Email goes first, whole.
5. Details pane (10): Edit and Delete (red) at its top right; picture or initials beside name and title; then PHONES, EMAILS, ADDRESSES,
   OTHER DETAILS, NOTE. Every label is right-aligned to one line, every value starts on the next, the "Deleted …" line included; its Put Back
   ends where the "−" do. Every phone row ends with type, answers and "−" (41, 49, 63). With no contact selected: "No contact selected", centred (`filters.svg`).
6. Ticked-contacts bar (9), while any are ticked: "2 ticked", Copy To…, Move To…, Edit Ticked…, Delete (red); Deselect All at the right
   end. It runs under the list and the details pane, so its buttons fit the smallest window too.
7. Status line (13): contacts shown, ticked, "unsaved changes" at the left; the last message at the right.

**Hover texts** (⌘ is Ctrl on Linux and Windows; as built unless marked new)

| Part | Hover text |
|---|---|
| Search | Show only contacts with this text (⌘F) |
| Filter | Show or hide the filters: by text, by data and by group (⇧⌘F) |
| Open | Open a contacts file (⌘O) |
| Save | Save the changes as a copy beside the file, "… - optimized", leaving the file itself as it was (⌘S) |
| Export | Save the ticked contacts, or all when none is ticked, as a vCard file (⇧⌘E) |
| Find Duplicates | Look for identical contacts in this address book (⌘D); new, when the count gives way: "3 found" under it |
| Wizard | Go through the clean-up steps one after another |
| Toolbox | Every clean-up tool on its own: merging, repairs, mass delete |
| New Contact | Add a contact to this address book (⌘N) |
| Keep on Top | Keep this window above other windows, with its shortcut (⌃⌘T; Ctrl+Super+T; Ctrl+Alt+T) |
| ☰ | Main Menu: every command of the app |
| Address book | Its file and contacts; Command-click, Shift-click or drag to select several (Ctrl-click elsewhere) |
| Open a file… | Open a contacts file as an address book |
| Merge Address Books | Put the contacts of the selected address books into one new address book; new, grey: "Select two or more address books first" |
| Header tick box | Tick or untick every contact shown |
| Row's tick box (new) | Tick this contact for Copy To, Move To, Edit Ticked, Delete and Export |
| Name, Phone, Email | Order the list by this column; click again to turn the order around |
| Value ending in "…" (new) | The whole value |
| Copy To… (new) | Copy the ticked contacts to another address book |
| Move To… (new) | Move the ticked contacts to another address book |
| Edit Ticked… (new) | Change the same thing in every ticked contact |
| Delete, in the bar (new) | Delete the ticked contacts, after asking (⌫) |
| Deselect All (new) | Untick every contact (Esc) |
| Edit | Change this contact |
| Delete, in the pane | Delete this contact, after asking (⌫) |
| Number | Kind, country and the answers with their dates; with a Telegram No (new): the person may only hide from being found by number |
| "−" of a number | Delete this number only; Put Back brings it back |
| Put Back | Bring the deleted number back, where it was |
| "−" of a filter | Take this filter away |
| Add Filter | Add another filter; a contact is shown only when it matches every one |
| Clear Filters | Remove every filter and show all contacts again |
| Done | Hide the filters; they keep working (⇧⌘F) |
| Undo, Redo in ☰ Edit (new) | Take back the last change to contacts (⌘Z) / Do again what Undo took back (⇧⌘Z; Ctrl+Y); grey: "Nothing to take back" / "Nothing to do again" |

Other states: no address book (`empty.svg`, 15); the filter bar (`filters.svg`, `filters-small.svg`, 14), each row ending in "−", Add Filter and Clear Filters under
them, Done at the right; Copy To and Move To (`copy-to.svg`, 33).

**Undo and Redo (65), `main-menu.svg`:** ☰ Edit's first two items: Undo ⌘Z, Redo ⇧⌘Z; Ctrl+Z and Ctrl+Y on Linux and Windows. They name what they
take back ("Undo Edit Bob Stone", "Undo Delete 2 Contacts") and are grey with nothing to take back. Covered: every change to contacts: new,
edited, deleted, a deleted number, Edit Ticked, Copy and Move (both address books at once), merged address books, each Toolbox step, and a whole wizard run as
one. Saving doesn't end them; closing the address book does. In a text field ⌘Z is the field's own. Both are grey in a step, the wizard
and the editor; in Check Numbers Undo is that view's own (60) and a number deleted there can still be undone here afterwards; answers
can't. Put Back of a number is the same step as Undo of its deletion: neither does it twice. Redo is lost at the next change.

**Accounts:** nowhere: no menu, dialog, link or word.

## Title bar, A or B (`titlebar-compare.svg`; whole windows: `titlebar-a-*.svg`, `titlebar-b-*.svg`): A, chosen by dunkelherzmann 2026-11-30

- **A**: the system's own title bar with the app's name, the toolbar under it. As built, and as in his sketch of 2026-11-30.
- **B**: the toolbar inside the title bar, one row, each system's window buttons on their own side: the shared rule of 2026-11-27
  (`product.md`). On Linux and Windows ☰ is the toolbar's last button, just left of the window buttons. **The project's note of 2026-11-11 says the
  opposite: "don't run the toolbar up into the Mac's title bar again"**, because the toolbar had to be the same on all three, with ☰ first at the left.
  - Mac: the real window buttons stay; the toolbar starts after them and the row's empty part moves the window.
  - Linux: the app draws its own frame, window buttons, shadow and resize edges, and they don't follow every desktop's theme.
  - Windows: the app draws its own frame and buttons; the snap menu over Maximize has to be built by hand.
  - Linux and Windows: ☰ ends beside the window buttons, against his rule that it doesn't stand beside them.
  - The buttons stand in different places on each system, moved over by its window buttons.
  - All: the name is gone from the window, and the smallest window grows from 860 to about 1000 wide, which hurts Check Numbers beside WhatsApp.

Not tried on the machines: B's costs are from how such windows are made, not from a build.

## App icon (`icons.svg`; each `icon-N.svg`, `icon-N-32.svg`, `icon-N-16.svg`): 3, chosen by dunkelherzmann 2026-11-30

1 Address book (white book, person on it, amber brown, the colour of today's icon); 2 Checked contact (person and tick, teal); 3 Two cards into one
(amber on a dark tile). One flat glyph on one tile, nothing cut by the edge; 32 and 16 px are drawings of their own, on whole pixels (66-68).

## Work views in the main area (16), approved by dunkelherzmann 2026-11-28

Sidebar, toolbar and status line stay; the toolbar rests except Keep on Top and ☰.

- **Toolbox** (`toolbox.svg`): title and one line; the tools in four groups, one row each with its line and
  "›" (34); Close at the right. A row opens its step.
- **Toolbox step** (`toolbox-step.svg`): "‹ Toolbox", title, one line; tick-list header (17); lines (18);
  preview (19); footer with Close and the step's button (20).
- **Merge Contacts, one at a time** (asked by dunkelherzmann 2026-11-30): "N SIMILAR CONTACTS", the count ticked and
  Preview; a row per entry: tick box and name, one value, Into, Edit, Delete; Previous, Next Found · Leave, Select.
- **Wizard start** (`wizard-start.svg`): the empty progress strip; title and line; "11 of 11 ticked", Select All,
  Deselect All (17); the 11 steps ticked, each with its line (35); Cancel and Start at the right.
- **Wizard step** (`wizard-step.svg`): progress strip (21), "STEP N OF 11", title, line; tick-list header (17);
  lines with one value each, the one the contacts share (36); footer Cancel Wizard · Skip, step button (22).
- **Wizard final preview** (`wizard-preview.svg`), after the last step and before the summary: All · Changed · Deleted (23); marked list (24); the chosen
  contact after the run (25); footer Undo All · ‹ Back, Keep Changes.
- **Wizard summary** (`wizard-summary.svg`): before, after, modified (26); table per step (27); Undo All · Done.
- **Editor** (`editor.svg`): the list narrows; the pane shows Edit Contact with Cancel and Save Contact (28);
  picture and name fields (29); Phones, Emails, Instant Messaging (30), Organizations (31), Relatives (32),
  Addresses, Websites, Dates, Groups, Note; Delete Contact at the end. The pane scrolls: the picture shows
  Addresses cut off at the bottom.
  Each organization (31) holds company, department and title on its row; its own address opens under the row.
  Addresses, Websites, Dates (birthday, anniversary), Groups and Note follow the same pattern as the groups drawn.

## Number Types (asked and approved by dunkelherzmann 2026-11-30, its Telegram parts too)

Work view, read-only (`number-types.svg`, `number-types-telegram.svg`, `number-types-business.svg`, `number-types-empty.svg`), opened from the
Toolbox's OVERVIEW group (43). No wizard step; this view sends nothing anywhere. The toolbar and sidebar rest, as in every step.

Parts, in order:

1. "‹ Toolbox" (16), title, and three lines always shown: "The type is told from the number alone; whether it is on WhatsApp is the answer you recorded. Nothing is changed here." "A shop or office on an ordinary mobile or fixed number can't be told apart from a person." (40) and "Not on WhatsApp is no proof that a number is dead, least of all in the USA; on WhatsApp doesn't show whose it is." (52). A fourth, new: "The same for Telegram, where not found may also mean that the person hides from being found by number.".
2. "Numbers without a country code are from" and the country dropdown (38), the same countries as in Country Codes.
   It only says how to read such numbers; putting the code into them stays Country Codes' work.
   At the right end of that row, Check Numbers (46): opens the view below.
3. TYPES (37): the seven types, always in this order, each with its count of distinct numbers; a type with none is
   greyed and can't be chosen. The counts add up to all the numbers (584 in the picture).
   Beside each count, under a dropdown "On WhatsApp" or "On Telegram" (47): Yes, No and Not Checked of that service, which add up to the count (37
   checked on WhatsApp, 12 on Telegram in the pictures). The rows' answers and the dropdown of 4 follow it; it is remembered.
4. The chosen type's name as heading, one line saying what it means (44), then one row per distinct number, by name:
   contact, number as written, "on WhatsApp" or "not on WhatsApp" (the service of 3) in grey, nothing when not checked,
   "›" (39). Beside the heading, a dropdown (48): Any answer, On WhatsApp, Not on WhatsApp, Not checked (On Telegram, Not found on Telegram with Telegram). "No numbers with this answer" when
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
- Check Numbers: "Open each number in WhatsApp or Telegram yourself and record the answer". The service dropdown: "Whose answers to show here".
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
proof that it is dead, a Yes doesn't show whose it is.") with a second, "In Telegram, not found may also mean that the person
hides from being found by number." (`number-types-small.svg`), and in a narrow list the answer, then the name's end, give way before the number.

**Details pane** (`number-types-details.svg`, 41): the type in small grey type at the right of a number's row, before its "−",
left out where the saved label already says it (mobile on a mobile number). The label stays the file's own. Hover
on the number: exact kind, country and reason, shown for every number, also where the word is left out.
After the type comes the answer (49): "mobile · on WhatsApp", "fixed line · not on WhatsApp", nothing when not checked. Its hover lines:
"Not on WhatsApp, recorded 2026-11-30", "That is no proof that the number is dead"; for a Yes, "This shows it is in use, not whose it is".
A Telegram answer stands on a second small line under the first ("on Telegram", "not found on Telegram"), only where one is recorded; the row gets no
taller. Its No adds the hover line "the person may only hide from being found by number".
In a narrow pane the type gives way first, then the answer, before the number does. The contact list and the editor show no types.

Each number's row ends with a small "−" (63, asked by dunkelherzmann, being built): it deletes that number at once, and a line under PHONES says
"Deleted 2663 6768" with Put Back. The type and the answer stand before it.

**Filter bar** (`number-types-filter.svg`, 42): Filter by "Number type", Match Has or Lacks, Value one of the seven.
Has: at least one of the contact's numbers is of that type. Lacks: none is, so a contact without numbers counts too.
"a mobile number" doesn't include fixed or mobile ones. Hover on the value: "The kind of number, told from the number alone".
A second filter (50, `number-types-filter-whatsapp.svg`): Filter by "WhatsApp", Has or Lacks, "a number on WhatsApp", "a number not on
WhatsApp" or "a number not checked". Numbers that can't be opened count as not checked. A third, "Telegram" (`number-types-filter-telegram.svg`), has "a number on Telegram", "a number not found on Telegram" and "a number not checked"; its value dropdown has the hover "The person may only hide from being found by number". Filters look at the contact, so a type and an
answer may come from two of its numbers; for one number's type and answer together, use the Number Types view.
The first dropdown is wide enough for "Number type", in every row.

**☰ and commands:** no new menu item (the Toolbox's tools have none of their own) and no command-line command.
**Same on every system:** no words or keys differ.

## Check Numbers (Check on WhatsApp approved by dunkelherzmann 2026-11-30, with Telegram too)

The approved and built view, renamed to fit both services, with Telegram added ("add telegram check"). What Telegram changes: the name, the second
service in every row (59), its keys (58), progress (51), the line about its No (52), and Next (64). The rest is as approved.

Work view (`number-types-check.svg`; `-check-dark`, `-check-country`, `-check-delete`, `-check-done`; in the smallest window `-check-small`,
`-check-small-delete`), from Number Types or the Toolbox (46). The button
at the top left goes back to whichever opened it.

Parts, in order:

1. "‹ Number Types" or "‹ Toolbox" (16); at the right "WhatsApp 37 of 584" and "Telegram 12 of 584", each with a bar, "5 can't be opened" (51).
2. Title, and the three approved lines, unchanged and always shown: "You open a number in WhatsApp and record what it shows. The app itself asks WhatsApp nothing.", "No
   is no proof that a number is dead, least of all in the USA, where many people don't use WhatsApp." and "Yes shows that the number is
   in use, not whose it is." (52). A fourth: "The same for Telegram, where No may also mean that the person hides from
   being found by number."
3. The country of numbers without a code (38): the same setting as in Number Types.
4. The contact (53): picture, name, title and company; at the right "5 numbers: WhatsApp 3, Telegram 2" (how many are checked).
5. A row per number of the contact, all of them, in the file's order; only these rows scroll. Saved label, number as written, type; two lines of
   buttons, WhatsApp above, Telegram below: Open in WhatsApp (54) or Open in Telegram (59); Yes and No (55), neither chosen while not checked; that
   answer's own date in grey. "−" at the right end of the first line (56). The type is left out
   where the saved label already says it, as in the details pane. A small second line says "opens +506 8300 0135" when the code comes from
   the country above, or "also in Ana Lizano" when others have it too. The current row is marked.
6. The keys, in one quiet line (58).
   At the right end of the contact's line (53): Edit, then Delete Contact (red; "Delete" in a low window), asked by dunkelherzmann 2026-11-30: Edit opens the editor and comes back; Delete asks first; Undo takes both back. A number's label is a small menu, with a field at its foot for a label of your own (asked by dunkelherzmann 2026-11-30).
   As built, in a low window the contact's counts shorten to "5 numbers", and Number Types has one explaining line, Telegram's own when Telegram is chosen. In Merge Contacts' low window
   Preview takes the place of the set's rows. The quit question over Edit Ticked Contacts stands low, so the form's title and values stay in sight.
7. Footer: Undo (60) and "Next:" WhatsApp, Telegram or Both (64) at the left; Close, ‹ Previous, Next Unchecked › (61) at the right, all grey: Return opens a number, so none is the main
   button.

**The smallest window** (860 x 440, beside WhatsApp): all the numbers' buttons stay whole and at least two rows stay in sight; three as drawn,
also with the Deleted line. **It was four without Deleted before Telegram: the second line of buttons costs one row.** What gives way, in this order. In a low window: the keys line (the hover texts still name the keys), the picture and company, the
first line under the title, the bar and "can't be opened" (both in the progress's hover text); then the title goes beside the back button, the
two limits become the approved line, "No is no proof that a number is dead, least of all in the USA; Yes doesn't show whose it is.", with a second,
new one, "In Telegram, No may also mean that the person hides from being found by number."; progress is "WhatsApp 37, Telegram 12 of 584"; and the country moves to the contact's
line as "No code:". In a narrow window: the type, then the dates (both in the number's hover text), then "opens …" and "also in …" end in "…".
A long name ends in "…" before the count does. The sidebar can't be dragged wider than leaves the rows whole. The title bar is on top of the 440.

**Order:** every contact with a number, in the list's order, whatever the search and filters hide. **Next** (64) says what counts as unchecked:
WhatsApp (at first), Telegram, or Both (either answer missing); it is remembered. The view opens on the first contact with such a number that can be
opened; with a contact selected, on that one. Next Unchecked goes to the next such contact, starting over from the top after the last.
Previous goes back to the contact before, checked or not.

**Keys:** ↑ ↓ number; WhatsApp: O or Return open, Y yes, N no, C take the answer back; **the same keys with ⇧ do it for Telegram** (⇧O or ⇧Return, ⇧Y, ⇧N, ⇧C;
Caps Lock doesn't count); ← previous; → next unchecked; ⌘Z (Ctrl+Z) undo; Esc close. They work while no dropdown or question is open.
An answer moves on once nothing that Next looks for is missing on this number, and only if that answer filled it: with WhatsApp Y and N
move on and ⇧Y and ⇧N stay, with Telegram the other way round, with Both the second of the two answers moves on. It moves to the next unchecked number, and after the contact's last one to the next
contact with one, so checking is O, look, back to this window, Y or N. Pressing the chosen answer again, or C, takes it back; a chosen
answer's own key just leaves it. C and a press with the mouse stay where they are. The app draws the
arrows itself. "−" has no key of its own, so it can't be hit by mistake. Keep on Top keeps this window in sight beside WhatsApp.

**Open in WhatsApp** opens `https://wa.me/` and the full number, digits only, without any text, in the browser, which hands it to WhatsApp or
WhatsApp Web. No message is written or sent. The app makes no request and reads nothing back; the browser and WhatsApp do see the
number, as with any link. Opening records nothing: only Yes or No does. An extension is left out. If no browser opens, the status line says so.

**Open in Telegram** opens `https://t.me/+` and the full number, digits only, in the browser, which hands it to Telegram. The same holds: his press,
no message, no request by the app, nothing read back, opening records nothing. Telegram's own words: such a link "will only work if your privacy
settings let others find you by your phone number". To try when building: what it shows for a number that isn't found.

**A number that can't be opened** (57) has the reason in place of its buttons: "No country code: choose a country above to open it", "Too short for
Costa Rica: it can't be opened", "Not a phone number: it can't be opened". No answer can be recorded, since there is no full number to keep it under.
It stays in the 584, is counted as "can't be opened", and Next Unchecked passes over it. Changing the country changes which full
number is meant, so an answer recorded under another country shows no more, and comes back with that country.

**What an answer is worth:** Yes: the number is in use; numbers are given out again, so it may be someone else's. No: no account today, or in Telegram one that hides from being found by number; fixed
lines, people without WhatsApp (common in the USA) and dead numbers look the same. The app draws no conclusion, marks nothing as dead,
and neither the wizard nor any tool uses the answers to tick or delete anything.

**Deleting a number** (`-check-delete`): "−" at the row's end, the same as in the details pane: the number goes from this contact at once, without a
question, and a line under the rows, which doesn't scroll with them, says "Deleted +506 2200 0131" with Put Back, which restores its row and label where they were.
One line only, showing the latest deletion of this contact. A second deletion takes the line over; putting that one back shows the first again: last
in, first out, the same list as in the details pane, and like there as long as nothing else changed in the contact (answers don't count). Never
automatic, one number at a time, and the number's answer stays. The address book becomes unsaved; the file changes only when he saves. If it was the
contact's last number, the contact and the line stay in sight until he moves on. "−" is greyed in a read-only address book; recording works there.

**Hover texts:** Open: "Open +506 8300 0135 in WhatsApp (O)", "… in Telegram (⇧O)". Telegram's Yes: "Telegram has this number (⇧Y): in use, not
whose"; its No: "Telegram doesn't show this number (⇧N): the person may only hide from being found by number". Next: "What Next Unchecked looks for". Yes: "WhatsApp has this number (Y): in use, not whose". No: "WhatsApp doesn't have this
number (N): no proof that it is dead". The chosen one: "Press again to take it back (C; Telegram ⇧C)". Number: kind, country and reason, date recorded. Date: "Recorded 2026-10-02". "−": "Delete this number
from the contact; Put Back restores it. Not on WhatsApp is no proof that it is dead". Next Unchecked: "The next contact with a number not checked (→)". Previous: "The contact before (←)". Undo: "Take back the
last thing done here (⌘Z): +506 8300 0132, Yes". Can't be opened: "Not valid, or without a country code".

**Where the answers are kept:** in the app's own folder (spec 7), in a file of their own, `number-answers.json`, saved at each press. Keyed
by the full number (+50683000135), not by contact or address book: the same number has the same answer in every contact and file, and
merging, renaming or moving contacts loses nothing. Each holds the service, the answer and its date. Since dunkelherzmann asked
(2026-11-30), the answers also stand in the contact's Note, in one block after two empty lines ("Checked on DD/MM/YYYY", "WhatsApp: number yes, number no", "Telegram: …"), so recording does mark the address book unsaved. They stay when a
number or contact is deleted.

**Backup:** a copy of the file goes to the app's backups folder when the view opens and something has changed since the last, and
before each backup of the contacts; the ten newest are kept. Restore Backup's question gets a tick, "Also the answers about numbers", off at
first. A file that can't be read is set aside, never overwritten, and the app says so.

**What Undo does:** one way back. Undo in the footer, ⌘Z (Ctrl+Z), takes back whatever was done last in this view, an answer recorded, changed or
taken back, or a deletion, one at a time back to the view's opening, and goes to the number it changed. An answer returns to what it was, with its
old date; a deleted number returns to its place, exactly as Put Back does. Put Back is the same step for the contact's latest deletion: it
also takes that deletion off Undo's list, so neither does it twice; answers recorded since stay. Leaving the view ends
Undo: then an answer is changed on its row, and a deleted number still has Put Back in the details pane. The wizard's Undo All never touches
the answers.

**States:** no phone numbers: "No phone numbers in this address book", only Close. All checked: "Nothing left to check" (of what Next looks for) with each service's figures,
Next Unchecked greyed (`-check-done`); Previous still goes back. Undo is greyed with nothing to take back. **Remembered:** the contact, until the app
quits or another address book is shown. **Closing** loses nothing recorded.

**☰ and commands:** no menu item and no command-line command, as for the Toolbox's other tools. **Per system:** ⌘Z on the Mac, Ctrl+Z
elsewhere; nothing else differs.

## The worked example in the wizard pictures

`Messy.vcf` holds 5 contacts: ANA GARCÍA, bob stone, Stone Bob, a contact with only info@acme.example, and Broken.
The run: Inner Duplicates repairs bob stone; Merge Contacts merges Stone Bob into it; Invalid Contacts deletes
Broken; Fill In Empty Names names the third "info"; Capitalization fixes ANA GARCÍA and bob stone. So 5 before,
3 after (one merged away, one deleted), 3 modified; the preview shows Changed 3 and Deleted 2 (Stone Bob, Broken).

## ☰ Main Menu

- **File:** Open… (⌘O), Save (⌘S), Export… (⇧⌘E), Merge Address Books, Close Address Book, Restore Backup…
- **Edit:** Undo (⌘Z), Redo (⇧⌘Z; Ctrl+Y on Linux and Windows) (65), Edit Contact, New Contact (⌘N), Edit Ticked Contacts…, Copy To…, Move To… (also in the ticked-contacts bar),
  Delete (⌫), Find (⌘F), Select All (⌘A), Deselect All (Esc)
- **View:** Show Filters (⇧⌘F), Clear Filters, Sort By ▸ (Name, Last Name, Phone, Email, File Order),
  Appearance ▸ (As the System, Light, Dark), Keep on Top
- **Tools:** Find Duplicates (⌘D), Delete Duplicates…, Optimization Wizard, Toolbox
- **Help:** About Herb's Contacts Optimizer
- **Last:** Quit Herb's Contacts Optimizer (⌘Q) on the Mac, Quit (Ctrl+Q) on Linux, Exit (Ctrl+Q) on Windows

## Closing the window

Closing or quitting with unsaved changes, or with something typed in an open form, asks first: Cancel (default) goes back,
Quit Without Saving loses it. What was open stays in sight behind the question.

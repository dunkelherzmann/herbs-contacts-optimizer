# Layout of each window

Rough arrangement only: no final spacing, colours or icons. Numbers point to the rows of `references.md`.
The same layout on macOS, Linux and Windows; only the title bar and its window buttons are each system's own.
Each system keeps its own separate title bar: the toolbar never runs into it (project rule).

## Main window (`main-light.svg`, `main-dark.svg`)

1. Title bar: the system's own, smallest size, "Herb's Contacts Optimizer" only (1).
2. Toolbar (Herbert's picture, 2026-11-30; the mockup pictures drawn before it show the old order), at the left: Search
   field, Filter (count); at the right, ending at the edge: Open, Save, Export, Find Duplicates (count), Wizard, Toolbox, New
   Contact, then Keep on Top (pin) and ☰ Main Menu at the right end (2-5).
3. Sidebar: ADDRESS BOOKS with count, "(read-only)", unsaved dot; Open a file…; Merge Address Books at the foot (6).
4. Contact list: header (tick-all, Name, Phone, E-mail, sortable), rows with tick box, picture, name, phone,
   e-mail (7, 8); the ticked-contacts bar at its foot while any are ticked (9).
5. Details pane: Edit and Delete at the top right, picture with name and title, then Phones, E-mails,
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

## Number Types (asked by Herbert 2026-11-30; not yet approved)

Work view, read-only (`number-types.svg`, `number-types-business.svg`, `number-types-empty.svg`), opened from the
Toolbox's OVERVIEW group (43). No wizard step, nothing sent anywhere. The toolbar and sidebar rest, as in every step.

Parts, in order:

1. "‹ Toolbox" (16), title, and two lines always shown: "What each phone number is, told from the number alone. Nothing
   is changed." and "A shop or office on an ordinary mobile or fixed number can't be told apart from a person." (40).
2. "Numbers without a country code are from" and the country dropdown (38), the same countries as in Country Codes.
   It only says how to read such numbers; putting the code into them stays Country Codes' work.
3. TYPES (37): the seven types, always in this order, each with its count of distinct numbers; a type with none is
   greyed and can't be chosen. The counts add up to all the numbers (584 in the picture).
4. The chosen type's name as heading, one line saying what it means (44), then one row per distinct number, by name:
   contact, number as written, "›" (39). Only this list scrolls. A number in several contacts is one row, "Carla Esquivel and 1 other".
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
- Country: "How to read numbers without a country code; 19 here have none. The numbers are not changed." With none:
  greyed, "Every number has a country code."
- A type: "Show the 28 fixed lines"; with none: "No numbers of this type here".
- A number: its exact kind and country ("Toll-free line, Costa Rica"), where it is saved ("Saved in Banco Ejemplo as
  work", one line per contact), "read as Costa Rica (+506)" if it has no code, "Click to go to the contact".
- An unknown number: the reason first: "Too short for Costa Rica", "Too long for …", "No such range in …",
  "No country code, and no country chosen" or "Not a phone number".

**Remembered:** the country, between starts (the details pane and the filter read numbers by it too); it starts as the country code most
numbers have, else the system's own country, else "Choose a country". The type and the place in the list, until the
app quits or another address book is shown; it opens on the first type that has numbers.

**Empty state:** "No phone numbers in this address book"; no country, types or list, only Close.

**Nothing changes:** no contact, label or number is written, the address book isn't marked unsaved, so there is nothing
to undo. Types are worked out when shown and never saved in a file.

**Details pane** (`number-types-details.svg`, 41): the type in small grey type at the right end of a number's row,
left out where the saved label already says it (mobile on a mobile number). The label stays the file's own. Hover
on the number: exact kind, country and reason, shown for every number, also where the word is left out.
In a narrow pane the word gives way before the number does. The contact list and the editor show no types.

**Filter bar** (`number-types-filter.svg`, 42): Filter by "Number type", Match Has or Lacks, Value one of the seven.
Has: at least one of the contact's numbers is of that type. Lacks: none is, so a contact without numbers counts too.
"a mobile number" doesn't include fixed or mobile ones. Hover on the value: "The kind of number, told from the number alone".
The first dropdown is wide enough for "Number type", in every row.

**☰ and commands:** no new menu item (the Toolbox's tools have none of their own) and no command-line command.
**Same on every system:** no words or keys differ.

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

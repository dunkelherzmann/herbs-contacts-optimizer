# Herb's Contacts Optimizer: specification

A desktop app that cleans up address books: it finds duplicates, merges and repairs contacts, and moves them
between files. For macOS, Linux and Windows, written in Rust. The name is tentative.

What is built so far is tracked in `enhancements.md`; this file describes the whole app.

## 1. Reference app

The feature list comes from looking closely at Contacts Optimizer 6.1.400 for Android (Compelson Labs): what
it offers, what its screens say and how its steps behave. This app does the same jobs where that makes
sense, but it is written from scratch. None of that app's code, text, data or artwork is in here.

### 1.1 What the reference app does

#### Start screen

| Function | What it does |
|---|---|
| Select account | Lists the accounts on the phone with their contact counts, empty and read-only ones included. One account is optimized at a time. Tap and hold shows its contacts. |
| Duplicates counter | Shows how many duplicates were found; a tap opens them, a second search looks for similar contacts. |
| Delete duplicates | Removes all exact duplicates in one step, after a confirmation. |
| Optimization wizard | Runs the chosen steps one after another (see below). |
| Toolbox | Opens any single step on its own. |
| View contacts / Edit contacts | The contact list; read-only accounts can only be viewed. |
| Sync warning | Warns when contact sync is on and offers the sync settings. |

#### Wizard and Toolbox steps

| Group | Step | What it does |
|---|---|---|
| Duplicates and merging | Duplicates | Groups identical contacts; duplicate fields are marked red and deleted when ticked. |
| | Inner duplicates | Removes repeated values inside one contact. |
| | Similar contacts | Finds contacts that are probably the same person; the user ticks which to delete. |
| | Merging contacts | Proposes merging simple contacts into one rich contact; shows what is added to the primary one. |
| | Manual merging | The user picks two or more contacts, orders them (move up, move down), previews and merges. |
| Advanced optimization | Invalid contacts | Lists contacts that look wrong, for deletion. |
| | Missing information | Lists incomplete contacts; a tap opens the editor. |
| | Fill in empty names | Builds a missing display name from email, organization or name parts. |
| | Capitalization | Fixes letter case in names. |
| | Internationalization | Adds the country code to phone numbers. The country is chosen from a list; country code, international prefix and trunk prefix can be changed. |
| | Simplify numbers | Strips non-digit characters from phone numbers. |
| | Search and replace | Replaces a text in all contact data, every occurrence. |
| | Mass delete of contacts | Deletes the ticked contacts. |
| | Mass delete of data | Deletes one type of data (for example all notes) from the ticked contacts. |
| | Unresolved numbers | Offers numbers from call logs and messages that are not saved yet as new contacts. |
| Accounts | Mass copy between accounts | Copies the ticked contacts to another account, also from read-only accounts. |
| | Mass move between accounts | Moves the ticked contacts to another account. |
| | Move all contacts | Moves everything from the chosen accounts into one. |
| Finish | Final preview | Shows all contacts with the changed ones in red; a tap edits. |
| | Save changes | Writes everything at once, after a confirmation. Nothing is written before this. |
| | Summary | Counts per step: found, deleted, merged, repaired, added; contacts before, after and modified. |

#### In every step

- A description of the step, a "Step N of M" and "Page N of M" header, and the count of selected contacts.
- Proposed changes are a tick list; obvious ones are ticked already. Original and suggested data are shown side by side.
- Select all, deselect all, sort, filter, preview.
- Skip the current entries, skip the whole step, or finish the step.
- Tap and hold a contact: view the complete contact, edit, delete, copy to account, move to account.
- Quitting asks whether to save or drop the changes.

#### Contact list

- Sort by a chosen data type.
- Filter by text (with or without it), by data (has or lacks a field), by group (in or outside it).
- Add contact.

#### Contact editor

- Name prefix, first, middle and last name, name suffix, nickname, display name.
- Photo: add, change, remove.
- Phones, emails, addresses (street, PO box, neighborhood, city, state, ZIP/Postal code, country), organizations
  (company, department, title, position, address) and websites, each with a type and as many rows as needed.
- Birthday, anniversary, note, groups, instant-messaging names, relatives.

#### Other

- About page with version, what's new and a short guide.
- Logging to a chosen folder; an error report after a crash.
- A paid PRO version unlocks saving the advanced steps; share and rate links; links to the maker's other apps.

## 2. What our app does

Everything in 1.1 except the paid version, the share and rate links, the advertising links, the
unresolved-numbers step (a desktop has no call log) and everything about accounts (section 5). On top of that:

- It works on **files**: contact files and the contact export files of other services. Each opened file is an
  *address book* in the sidebar.
- It reads and writes every common contact format (section 4).
- It makes no connection to any account (section 5).
- Nothing is changed until the user saves. A file is never written over: the changes go to a copy beside it,
  `<name> - optimized.<extension>`. Before a save to that copy, the app keeps a backup of what
  was there, and Restore brings it back.

## 3. Window

One window. From left to right: the sidebar with address books, the contact list, and the selected contact.

- **Main Menu** (☰), at the right end of the toolbar: File, Edit, View, Tools, Help and, last,
  Quit Herb's Contacts Optimizer (⌘Q; Quit on Linux and Exit on Windows, Ctrl+Q), which asks first when something is
  unsaved. Every command is there; the macOS menu bar keeps only the app menu.
- **Toolbar**: the search field and Filter at the left; Open, Save, Export, Find Duplicates, Wizard, Toolbox, New
  Contact, Keep on Top and the Main Menu at the right. In a narrow window the search field gives way.
- **Keep on Top** (the pin left of ☰, and View → Keep on Top; ⌃⌘T on the Mac, Ctrl+Alt+T on Windows, Ctrl+Shift+T on
  Linux) keeps the window above other apps' windows, on the Mac also above full-screen ones, and is remembered. GNOME
  lets no app do that itself, so on Linux the app installs a small GNOME helper and says once to log out and back in.
  Find Duplicates shows how many exact duplicates there are, as "Find Duplicates (2)"; in a narrow window only its hover text does.
- **Sidebar**: address books with contact counts, read-only ones (a layout that can be read but not written) marked, a dot
  on those with unsaved changes; the shown or chosen ones are filled with the selection's colour. Open a file… under them;
  Merge Address Books at the foot, grey until two or more are chosen.
- **Contact list**: tick box, picture or initials, name, phone and email. A value that doesn't fit ends in "…"; in a narrow
  list Email goes first, whole.
- **Ticked-contacts bar**, under the list and the details while any contact is ticked: how many, Copy To…, Move To…, Edit
  Ticked…, Delete (3.2); Deselect All at the right end.
- **Details**: picture or initials beside the name; Edit and Delete at the top right, for this contact whatever is ticked;
  Edit switches to the editor (1.1, Contact editor). "No contact selected" while none is.
- **Status bar**: contacts shown, ticked, "unsaved changes"; the last message at the right.
- **Icon**: two contact cards becoming one, amber on a dark tile; 32 and 16 pixels have drawings of their own.
- Every control has a hover text that says what it does and its shortcut, and a label for screen readers.

| Command | Shortcut (macOS; Ctrl on Linux and Windows) |
|---|---|
| Open file | ⌘O |
| Save | ⌘S |
| Export | ⇧⌘E |
| New contact | ⌘N |
| Find | ⌘F |
| Show or hide the filters | ⇧⌘F |
| Restore backup | Main Menu → File → Restore Backup |
| Optimization wizard | Main Menu → Tools → Optimization Wizard |
| Find duplicates | ⌘D |
| Toolbox | Main Menu → Tools → Toolbox |
| Edit contact | Main Menu → Edit → Edit Contact |
| Select all | ⌘A |
| Delete contact | ⌫, asks first, Cancel is the default |
| About | Main Menu → Help → About |

### 3.2 Contact list

Each row has a tick box left of the name; the box in the header ticks or unticks every contact shown, and so
do Select All (⌘A) and Deselect All (Esc). The status bar counts the ticked ones. A click on Name, Phone or
Email in the header orders the list by that column, a second click turns the order around; View → Sort By
also offers Last Name and the file's own order. Contacts without the value sorted by come last.

| Key | In the list |
|---|---|
| ↑ ↓ | the contact above or below |
| Home, End | the first or last contact |
| Return | edit the contact |
| Space | tick or untick it |
| ⌫ | delete it, after asking |
| ⌘A, Esc | tick all shown, untick all |

The keys rest while a dialog is open or a text field has the cursor.
Shortcuts other than Quit and Keep on Top rest too while anything is open, and a file dropped on the window meanwhile opens once it
is closed, so nothing changes which address book a question or form is about.

Export writes the ticked contacts, or all of them when none is ticked.

Edit → Edit Ticked Contacts changes all ticked contacts at once: company, department, title, city, state,
country, add to a group, remove from a group, and a line added to the note. Only the fields filled in are
applied. Copy To and Move To (the bar, or Main Menu → Edit) ask for another open address book or a new one; a read-only one
can only be where contacts come from. Undo takes a copy or a move back in both address books at once; when the other one was changed
since, it says so and changes nothing (after fifty later changes there only this side goes back, so the contacts may be in both), and it never takes moved contacts away once the address book they came from is
closed. Delete (⌫) is about the ticked contacts when there are any, else about the selected one; it asks
first, with Cancel as the default.

Filters narrow the list down further than the search. Filter in the toolbar (or View → Show Filters, ⇧⌘F)
opens a bar above the list with one row per filter, and a contact is shown only when it matches every row:

| Filter by | Match | Value |
|---|---|---|
| Text | Contains, Does not contain | the text, looked for in every part of the contact (names, nickname, company, numbers, email addresses, websites, addresses, dates, note, groups); case, accents and spacing don't count, and a number matches however it is spaced |
| Data | Has, Lacks | a name, a phone number, an email address, an address, a company, a website, a birthday, a note, a group, a picture; a blank value counts as lacking |
| Group | In group, Not in group | a group the contacts of this address book are in |

Add Filter adds a row, "−" at its end takes it away, Clear Filters (also View → Clear Filters) removes them all, and
Done hides the bar while the filters keep working. A text or group filter with nothing in it yet hides
nothing. The toolbar button shows how many filters are at work, as "Filter (2)", and the status bar shows
"5 of 6 contacts". The filters stay as they are when another address book is chosen. Select All ticks the
contacts the search and the filters let through.

### 3.3 Several address books

Several files can be opened at once, in the Open dialog or by dropping them on the window. In the sidebar a
click selects one address book, ⌘-click adds or removes one, Shift-click takes the range, a drag sweeps over
several, and ⌘A takes all when the sidebar was clicked last (after a click in the list it ticks contacts).
With two or more selected, Merge Address Books (sidebar button, or Main Menu → File) puts their contacts
into one new address book, where every tool works on them together; Export keeps it as a file. Close Address Book closes the
selected ones.

### 3.4 Appearance

View → Appearance offers As the System, Light and Dark. The app remembers the choice in its own folder
(`settings.txt`) and starts with it.

Each system has its own colours in both appearances: macOS 27's Finder on the Mac, GNOME Files on Linux, File Explorer
on Windows: window, sidebar and bar greys, striped rows, selection, separators and text. Only the colours are theirs;
the layout and the shapes are the app's own: the toolbar across the top with the Main Menu at its right end, the
address books below it at the left, rounded-rectangle buttons, and the status bar along the bottom.

### 3.1 About

Help → About Herb's Contacts Optimizer (and the app menu on macOS) shows the icon, the name, the version, the
line "Clean up your contacts.", "By dunkelherzmann" and the project link. The version comes from the `VERSION`
file plus the number of commits since it last changed.

## 4. Formats

| Format | Extensions | Read | Write |
|---|---|---|---|
| vCard 2.1, 3.0, 4.0 (single and multi-contact, folded lines, quoted-printable, embedded pictures) | `.vcf`, `.vcard` | yes | 3.0 and 4.0 |
| CSV: Google, Outlook, Thunderbird and others by their column names | `.csv`, `.tsv`, `.txt` | yes | Google and Outlook layouts (Outlook's columns follow Microsoft's import template) |
| Excel workbook: the first sheet, with a header row | `.xlsx` | yes | yes, in Google's columns, every cell as text |
| LDIF (Thunderbird, LDAP directories), with the attribute names Thunderbird's importer accepts | `.ldif`, `.ldi` | yes | yes |
| jCard (RFC 7095) | `.json` | yes | yes |
| xCard (RFC 6351) | `.xml` | yes | yes |

Each of these can be opened, saved back in place and chosen in File → Export. LDIF and Outlook CSV have a
fixed number of places (two or three email addresses, one phone number of each kind, a work and a home
address); what does not fit is left out when writing them. Pictures travel in vCard, jCard and xCard.

Not built yet:

| Format | Extensions | Planned |
|---|---|---|
| Any CSV layout through column mapping | `.csv` | read |
| Windows Contacts | `.contact` | read and write |
| Outlook items and stores | `.msg`, `.pst`, `.ost` | read |
| Outlook Express / Windows Address Book | `.wab` | read |
| macOS Contacts archive | `.abbu` | read |
| Thunderbird address book | `.mab`, `abook.sqlite` | read |
| Android contacts database | `contacts2.db` | read |
| Nokia and Samsung backups | `.nbu`, `.nbf`, `.spb` | read |

The format is recognised from the content, not the extension. Text encodings are detected (UTF-8, UTF-16,
Latin-1).
Unknown vCard properties are kept and written back unchanged. A label of your own on a number, address, email or website keeps its
capitals and signs in vCard (a grouped X-ABLabel line, as the Mac's Contacts writes it), jCard, xCard, Google CSV and Excel; Outlook CSV
and LDIF have fixed kinds and no place for it.

## 5. No accounts

The app works on contact files only, and on the export files that other services make (a vCard from iCloud, a CSV
from Google or Outlook, and so on). It connects to no account, server or sign-in store, and it asks the system for
no contacts: download the file from the service, clean it here, and upload the result again. The app sends nothing
anywhere.

## 6. Optimization rules

| Step | Rule |
|---|---|
| Comparing | Text is compared without case, accents, spacing and punctuation; email addresses without case. Two phone numbers match when their digits are equal, or when one is the other with a country code or a leading 0 in front. |
| Duplicates | A contact is a duplicate of another when it has the same name and everything it holds is also in the other one. The fuller contact is kept; of two equal ones, the first. |
| Inner duplicates | Inside one contact, values that match are reduced to one; of a number with and without its country code, the longer form stays. |
| Similar contacts | The same name in any word order; the same last name with one first name an initial or a short form of the other ("J. Smith", "John Smith"); a shared phone number or email address; or names that differ by a typo. Shown as sets; nothing is ticked in advance. |
| Merging | The primary contact keeps its fields; fields the others have and it lacks are added. |
| Invalid contacts | No name and no data; a name of one character that is not an initial, or with `! ? _ # $ % * < >` in it; a phone number that is not 112 or 911, does not start with `*`, and has fewer than 5 or more than 15 digits; an email address without exactly one `@`, or without a domain with a dot and two letters after it. |
| Missing information | No name, or no phone number and no email address. |
| Fill in empty names | The nickname, then the organization, then the part of the email address before `@`, then the phone number. |
| Tidy names | A contact whose Name field already holds the whole name while the middle and last names repeat it (a leftover from merging two copies). Only flagged when the parts are redundant with the Name field: a healthy contact with the full name in its display name and the parts separate is left alone. The fix either keeps the full name in the Name field and empties the parts, or splits the Name field into first, middle and last. |
| Capitalization | "JOHN SMITH" and "john smith" become "John Smith" and "MCDONALD" becomes "McDonald"; particles (van, de, von), academic titles (Dr., Prof.), names already in mixed case and email addresses are left alone. |
| Find and replace | Replaces the exact text, upper and lower case included, everywhere in the ticked contacts. |
| Country codes | With the chosen country: an international prefix becomes `+`, a trunk prefix is dropped, and the country code is put in front of national numbers. |
| Simplify numbers | Everything but digits and a leading `+` is removed. |

### 6.1 Toolbox and editor

Toolbox (toolbar, or Main Menu → Tools → Toolbox) opens in the main area beside the sidebar, not as a dialog,
and lists every step on its own in three groups, with a line saying what it does. A step opens in the same
place, with "‹ Toolbox" to go back, as a tick list of what it would change, with the count selected, Select All and Deselect
All. Repairs and exact duplicates come ticked; anything else that deletes or merges comes unticked, and a
button that deletes is red (a row's Delete only its word). The button a view is there for (the step's button,
Start, Done, Save Contact, Open…) is in the accent colour. Dialogs open near the top of the window. Nothing changes until the step's button is pressed, and the file changes only on
Save.

In the contact's panel every phone number ends with "−", which deletes that number alone at once. Under the numbers
then stands "Deleted …" with Put Back, which brings it back where it was, also after looking at another contact, as long
as nothing else changed in the contact. A work view (the Toolbox, its tools, the wizard) takes the panel's room while it is
open.

Tidy Business and Job Names (Toolbox, Repairs) lists every business name, department, job title and name with words
written together ("LikeThis" → "Like This", "BACCredomatic" → "BAC Credomatic", underscores and double spaces too), one
line per text, each ticked on its own; nothing comes ticked, as where a word begins is a guess from the capitals. Web and
email addresses, "McDonald", "PhD" and "iPhone" are left alone (a name like "YouTube" is offered, for you to leave
unticked), a name line fixes every name field of its contact, and words all in small letters or all in capitals have no seam
to find. "Fix" can also turn business, department and job names in all capitals or all small letters into ordinary ones;
abbreviations of up to four capitals stay.

The editor (Edit in the contact's panel, Main Menu → Edit → Edit Contact, or New Contact, ⌘N) opens in the
contact's panel, not as a dialog, and is a form over a copy of the contact: name parts, phones, emails, addresses, organization, websites, birthday, anniversary,
groups and note, and the picture. The round picture (or the contact's initials) stands at the left of the name
fields, each label above its field. Each phone, email, address and website row has its type as a dropdown of
the usual types, with a Custom field at its foot for a type of your own, and "−" at its end to remove it; "+ Add Phone"
and the like add a row. Add or Change Picture takes a JPEG, PNG or GIF file and keeps it byte for
byte; Remove Picture takes it off. The contact's panel shows the picture above the name. Pictures are read
from and written to vCard files of every version; a picture that is only a web address stays as it is.
The address fields are Street, Apartment, suite, PO box, City, State/Province, ZIP/Postal code and Country; the contact's
panel heads its groups PHONE NUMBERS, EMAILS, ADDRESSES, WEBSITES, OTHER DETAILS and NOTE.
Save Contact keeps the changes; Cancel or Esc drops them. Delete Contact (⌫) asks first, with Cancel
as the default.

Under the name fields are Flatten and Split. Flatten puts the first, middle and last names on one line in
First name and empties the middle and last ("Hubert", "Henry", "Harrison" become "Hubert Henry Harrison");
it is off when there is no middle or last name to join. Split pulls the First name field back into first,
middle and last: the first word is the first name, the last word the last name, and the rest the middle
("Allan Michael Turing" becomes "Allan", "Michael", "Turing"); it is off when the field holds one word. Split
is a guess on spaces, so unusual names (a particle like "van der", a two-word surname, a suffix) want a look
afterwards.

Every line of a step has Edit and Delete for its contact. Edit opens the editor and comes back to the step;
Delete asks first, with Cancel as the default, and comes back too. The step then works out its lines anew.
In Merge Contacts each set has an "Into" dropdown to choose which contact keeps its data and gains the
others'; in Merge Ticked Contacts "Merge into" does the same for the ticked contacts. Preview, on each set in Merge
Contacts and beside "Merge into" in Merge Ticked Contacts, shows under the list the contact the merge would make, laid
out like the contact's panel, with every value the others add marked "+" in the accent colour; pressing it
again hides it. A preview changes nothing. Tidy Names works on every contact, with a "Fix by" dropdown:
joining puts the whole name in the Name field and empties the middle and last; splitting puts the whole name
in first, middle and last. It lists every contact whose name the fix would change, showing the name fields as
they are and what they would become. Contacts whose Name field repeats the middle and last names (a merge
artefact; joining keeps that Name as it is) come ticked, the others unticked.

One at a Time goes through every contact of the address book, not only those the step found: "Contact N of
M", the contact's main details with Edit and Delete, and the step's lines about that contact with their tick
boxes, or "Nothing for this step in this contact". Previous goes back, Next Found skips to the next contact the
step found something in, Leave and Select untick or tick the contact's lines and go on, and Next goes on from a
contact with nothing. After the last contact the list is back for a look and the step's button.

In Merge Contacts, One at a Time shows the contact's set as a list of its entries, in the address book's order:
the contact "Contact N of M" stands on is semibold. Above it is "N similar contacts" with the count ticked and Preview (of the ticked entries, two at least), then a row per entry with its tick box and name, its first
phone number or email address (the rest in the hover text), "Into", Edit and Delete. Merge joins only the ticked
entries; the others stay as they are. "Into" marks the ticked entry that keeps its data; when that one is unticked
the next ticked one takes its place. A set needs two ticked entries to count as selected. A set with entries left
out shows a dash in the list's tick box and "(N left out)". Select and Select All leave such a choice as it is;
Leave and Deselect All untick every entry. Deleting an entry stays on its set. Next Found goes to the next set. An
entry that an Edit brings into a set waits for its own tick.

Edit and Delete keep the ticks: back in the step, every line still there keeps its tick and its choices (the
contact to merge into, a line's country code), and in the contact list the ticked contacts stay ticked. Every
tick list has Select All and Deselect All: each step, the wizard's list of steps, and the contact list (its
header box, and Edit → Select All and Deselect All).

Country Codes lists every phone number without a country code, one line per number, with the number as it
would become. "Country for all" sets the country, from a dropdown of countries with their codes or by typing
the code; each line has the same two controls for a number from elsewhere. A line changed by hand keeps its
choice when the country for all changes. The country's international prefix (00, 011…) becomes the plus and
its trunk prefix (0) is dropped. Emergency and service numbers are left out. In the editor each phone number
has a code dropdown that shows its country code and puts the chosen country's code in front; a note appears
while a number has none. Country data comes from libphonenumber and Unicode CLDR (`THIRD-PARTY.md`).

Number Types (Toolbox, Overview) shows every distinct phone number of the address book by its type: Mobile, Fixed Line,
Fixed or Mobile (the US, Canada and a few more share one range), Business Line (toll-free, shared cost, premium and
company-wide), Internet, Other and Unknown, each with its count and how many are on WhatsApp (or, by a dropdown, on Telegram), not, or not checked. The type is told
from the number alone, offline, by libphonenumber's ranges; a business on an ordinary number can't be told apart from a
person, and the view says so. A dropdown says from which country numbers without a code are; it starts as the country most
numbers have and is remembered. A row goes to its contact (a shared number asks which). Nothing is changed.

Check Numbers (Toolbox, Overview, and Number Types) goes contact by contact through every number, with a line for WhatsApp and
one for Telegram. Open in WhatsApp, pressed by you, opens `https://wa.me/` and the number in the browser, Open in Telegram
`https://t.me/+` and the number; Yes or No records what you saw, with the day (UTC). The app itself asks neither of them anything.
O or Return opens, Y and N record, C takes back, with ⇧ for Telegram; the arrows move, ⌘Z (Ctrl+Z) undoes. "Next:" (WhatsApp, Telegram
or Both) says what counts as unchecked; an answer goes on once nothing it looks for is missing.
Yes shows the number is in use, not whose it is; No is no proof that it is dead, and in Telegram the person may only hide
from being found by number. A number without a country, or not valid, says why it
can't be opened. "−" deletes one number, with Put Back; Delete Contact, on the contact's line, deletes the whole contact after asking
(Cancel is the default) and goes on to the next; Edit beside it opens the editor and comes back, and a number's label (mobile, work,
home…) is a small menu in its row, with the custom labels this address book already has and a Custom field for a new one. Delete Contact has no key, so it can't be hit by mistake. Undo takes back answers and deletions done
in the view, the last first. Nothing is ever deleted or ticked because of an answer. The answers are kept in `number-answers.json` in the app's data
folder, by full number. Each contact's note also has them, two empty lines after what the note had: "Checked on 30/11/2026"
(the newest answer's day), then "WhatsApp: +506 8300 0130 yes, +506 2200 0131 no" and "Telegram: …", changed and taken out with the
answer or the number. Nothing else in the note is touched; answers recorded before are added when Check Numbers opens, as one change Undo
takes back. The file of answers: a file that can't be read is set aside, copies go to the backups folder (ten), and
Restore Backup's "Also the recorded answers", off at first, brings the newest earlier copy back, keeping
the present answers as a copy (so doing it again swaps the two). In a low window the
explanations shorten so the buttons stay.

In the contact's panel each number shows its type (unless its label says it) and its answer; the hover text has the exact kind, the
country and the day. In a narrow panel the type takes a line of its own, or gives way. The filters have Number type, WhatsApp and Telegram.

### 6.2 Optimization wizard

Wizard (toolbar, or Main Menu → Tools → Optimization Wizard) opens in the main area beside the sidebar, not as
a dialog, with a strip showing the steps' progress. It first lists its steps, all ticked: Duplicates,
Inner Duplicates, Similar Contacts, Merge Contacts, Invalid Contacts, Missing Information, Fill In Empty
Names, Tidy Names, Capitalization, Country Codes, Simplify Numbers, with Select All and Deselect All. Start runs the ticked ones in that order. Each is the same tick list
as in the Toolbox, with "Step N of M" above it, its own button to carry it out, and Skip. A step that finds
nothing is passed over. Cancel Wizard stops and puts every contact back as it was. After the last step the
Summary shows the contacts before and now and what each step did; Undo All puts everything back, Done keeps
the changes.

### 6.2.1 Undo and Redo

Undo and Redo (☰ → Edit; ⌘Z and ⇧⌘Z, Ctrl+Z and Ctrl+Shift+Z or Ctrl+Y on Linux and Windows) take back and do again every change to the
contacts, whatever made it, up to fifty for each address book, until it is closed. The menu items name it. What a tool, the wizard or Check
Numbers did while open is one change. A number's Put Back is the same step as undoing its deletion: it takes that deletion off the list,
wherever it stands there. A copy or move is one step of both address books (3.2). Going back to the contacts as opened or saved, nothing is unsaved any more. A text
field keeps the keys for its own text, and an open view or dialog keeps them for itself. Recorded answers are not
contacts: the check has its own Undo for them.

### 6.3 Saving

Save (⌘S) never changes the file that was opened: it writes a copy beside it, `<name> - optimized.<extension>`
(`Friends.vcf` becomes `Friends - optimized.vcf`), and the address book stands for that copy from then on, so
later saves go to it. A file that already is such a copy is saved in place. The copy is in the file's own
format: vCard 4.0 stays 4.0, vCard 2.1 and 3.0 are written as 3.0, and Google CSV, Outlook CSV, Excel, LDIF,
jCard and xCard each stay what they are. Before a copy is written over, it is copied to the app's backups
folder; the ten newest backups of each are kept. A CSV file in another layout is not
overwritten: the app says so and points to Export. An address book without a file goes to Export.

File → Restore Backup puts the newest backup back over the copy, after asking with Cancel as the default, and
shows its contacts again. Restoring again reaches the backup before that.

Closing the window or quitting (⌘Q, Ctrl+Q, the menus, the Dock) with unsaved changes, or with something typed in
an open form, asks first: Cancel, the default, goes back to what was open; Quit Without Saving loses it.

## 7. Data and safety

- Settings, backups and logs are in the app's own folder (`~/Library/Application Support/HerbsContactsOptimizer`
  on macOS, `%APPDATA%\HerbsContactsOptimizer` on Windows, the Flatpak data folder on Linux).
- The window's size, place and panel widths (`window.ron`), the list's order, the filter bar, Keep on Top and the numbers'
  country are remembered.
- A crash writes a report (what happened, the version, the stack) into that folder and the next start says where it is. It
  stays on the computer and is sent nowhere; the ten newest are kept.
- Deleting and overwriting ask first, with Cancel as the default.
- Logging is off unless switched on in Help → Logging.

## 8. Platforms

| Platform | Package |
|---|---|
| macOS | `Herb's Contacts Optimizer.app`, ad-hoc signed |
| Linux | Flatpak `org.herbscontactsoptimizer.app` |
| Windows | one portable `.exe` |

The three versions look and work the same; the core (`core/`) and the window (`app/`, egui) are shared Rust,
and each is built and tested on its own system. What differs:

- Each system draws its own title bar, with its window buttons where that system puts them. Below it the
  toolbar is the same on all three: Search and Filter at the left; Open, Save, Export, Find Duplicates, Wizard, Toolbox,
  New Contact, Keep on Top and the Main Menu at the right, in that order and in the same places. Shortcuts use Ctrl where the Mac uses ⌘.
- The Mac draws text in its own font; Linux and Windows carry the Inter font inside the app.
- On Windows the app draws with Direct3D 12 or Vulkan and never asks for OpenGL.
- `--self-check` starts the program without a window, tries the core, and says whether it passed; every
  build script ends with it. On Windows it prints nothing; its exit code tells.

## Install

Each release includes the Mac and Windows ZIPs, Linux Flatpak, SHA256SUMS.txt and three scripts
named install-macos.sh, install-linux.sh and install-windows.ps1. Run `scripts/release.sh VERSION DIRECTORY`
to stage the scripts and checksums with the packages. Add `--attach` to attach all seven files to an approved draft.

The scripts verify the latest or requested package before closing the installed copy. They wait for
unsaved work and reopen a running copy after replacement. On Wayland the user closes the window.
The Mac app goes in Applications (the user's Applications folder if necessary), the Flatpak in the
user's installation and the Windows executable in Program Files. Contact files and settings stay in place.

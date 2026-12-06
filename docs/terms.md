# Terms

His rule (`herberts-preferences`, product.md, 2026-12-06): every label, setting, message and help term uses the name
the apps that do the same job use, or the industry standard where they differ. No coined words. This table checks the
words the window shows (`app/src/ui.rs`, `toolbox.rs`, `editor.rs`, `bulk.rs`, `history.rs`, `numbers.rs`) against
those apps. The app is English only.

"Keep" means the word already matches, or no source has a better one. "Change" is a proposal waiting for the
Commander's approval in Herbert's name; this PR changes no strings, and the approved renames land as one PR. His own
names stay: Main Menu, Keep on Top, and the words of his requests in `enhancements.md` (Wizard, Toolbox, tick boxes,
Select All and Deselect All, flatten and split).

## Sources (all read 2026-12-06)

| Key | App | What was read |
|---|---|---|
| AP | Apple Contacts | Contacts User Guide on support.apple.com: merge contact cards, link contacts, change how contacts are sorted, add people and companies |
| HIG | Apple Human Interface Guidelines | The menu bar page through its JSON endpoint (App, File, Edit, View menus and the Find submenu), the toggles page |
| GC | Google Contacts | Contacts Help: "Merge duplicate contacts" (answer 7078226), "Edit or delete contacts" (answer 7280886) |
| MS | Outlook and Microsoft 365 People | Support pages "Add missing information by linking contacts" and "Manage duplicate contacts in Outlook" |
| MSG | Microsoft Style Guide | The entry "check, checkbox, check mark" |
| TB | Thunderbird Address Book | Its own en-US strings, `vcard.ftl` and `aboutAddressBook.ftl` (mozilla/releases-comm-central) |
| GN | GNOME Contacts | Its `po/en_GB.po` (GNOME/gnome-contacts) |
| CD | Cisdem ContactsMate | Its user guides on cisdem.com (vendor pages) |
| DF | Duplicate Contacts Fixer | Its App Store description |

Not read: Compelson Contacts Optimizer's own words (its site and store pages refused or redirected; a store snippet
says "country codes", "similar contacts" and "merge"), Outlook's contact field names (the pages read don't list them),
Google's label words, Cardhop's (no merge page found). TB, GN and HIG were read through a fetch summary, not byte for byte. The words behind each change (MSG, GC, AP, HIG,
TB, GN, MS Email) were checked again at their sources in a second, separate run.

## Selecting contacts

| Our word | Where | What the apps say | Verdict |
|---|---|---|---|
| tick, untick, ticked ("3 ticked", "Tick all", "the ticked contacts") | list, Toolbox, Wizard, hover text | MSG: use select and clear with checkboxes, not check and uncheck; GC "check the box", then "selected"; HIG "Select All"; CD tick and check both; no platform source says tick | **open**: Herbert's own request (2026-11-11) says "Tick boxes … tick/untick all", so keep; the industry word is select, but the app already uses "selected" for the one contact shown on the right, so a rename to select needs that one renamed too (for example "the contact shown") |
| Edit Ticked…, Edit Ticked Contacts… | list, Edit menu | AP "Merge Selected Cards", "Link Selected Cards" | follows the tick verdict (Edit Selected…) |
| Select All, Deselect All | Edit menu, lists | HIG Select All, no Deselect All; MSG names select and deselect as wrong for checkboxes | keep: a mismatch, but his request of 2026-11-13 names both |
| (read-only) | sidebar, Copy To and Move To | AP "read-only accounts" | keep |

## Menus and toolbar

| Our word | Where | What the apps say | Verdict |
|---|---|---|---|
| New Contact | toolbar, Edit menu | TB New Contact; GN Add New Contact | keep |
| Open…, Save, Undo, Redo, Find, Delete…, About, Quit | menus | HIG the same | keep |
| File, Edit, View, Tools, Help; Exit (Windows) | menu names, ☰ | HIG the same menus; Windows says Exit | keep |
| New Address Book | Copy To and Move To, Merge Address Books | AP and TB call a contacts collection an address book or list | keep |
| Export… | File menu, toolbar | TB Export…; GN Export; HIG Export As… | keep |
| Restore Backup…, Restore | File menu, its dialog | CD Restore, Backup & Restore | keep |
| Merge Address Books, Close Address Book | File menu | GC Merge; HIG Close for a document | keep |
| Copy To…, Move To… | Edit menu, list | HIG Move To…; it calls Copy To vague for documents and prefers Duplicate, which doesn't fit copying contacts to another file | keep |
| Edit Contact | Edit menu | AP Edit | keep |
| Show Filters, Hide Filters, Clear Filters | View menu | HIG Show/Hide items name the current state | keep |
| Sort By, Name (by last name) | View menu, list column | AP Sort By, first or last name; TB Sort by name | keep |
| Appearance: As the System, Light, Dark | View menu | not found in the sources read | keep |
| Find Duplicates | toolbar, Tools menu | AP Look for Duplicates; GC Merge & fix; CD Scan | keep (the shared word is Duplicates; Look for Duplicates is Apple's alternative) |
| Optimization Wizard…, Wizard, Toolbox… | Tools menu, toolbar | no source; the reference app's words and his request's | keep (his names) |

## The contact

| Our word | Where | What the apps say | Verdict |
|---|---|---|---|
| Prefix, First name, Middle name, Last name, Suffix, Nickname, Display name | editor | TB the same seven | keep |
| Last Name (Sort By), Name, Phone | View menu | HIG title case in menus; TB Last name as a field | keep (title case in the menu, sentence case in the editor, by each platform's rule) |
| Address, Country | editor, Edit Ticked, Country Codes | TB and GN Address, Country | keep |
| Street, City, PO box | editor | TB Street address, City; GN Street, City, PO box | keep |
| State | editor, Edit Ticked | TB and GN State/Province | **change** to State/Province |
| ZIP code | editor | TB ZIP/Postal code; GN Zip/Postal Code | **change** to ZIP/Postal code |
| Apartment, suite | editor | no source | keep |
| ORGANIZATION, Company, Department, Title | editor | TB Organization, Department, Title; GN and MS Company | keep |
| Website, Birthday, Anniversary | editor | TB the same; GN Website | keep |
| Note, NOTE | editor, details | AP Note; TB and GN Notes | keep (Apple) |
| Groups, Add to group, In group | editor, Edit Ticked, filters | AP lists; TB lists; GC labels (not read) | keep (the sources disagree) |
| E-mail (Sort By), E-MAILS | View menu, details | TB Add email address; GN Add email; GC Email address; MS Email | **change** to Email, EMAILS |
| PHONES | details | TB Phone number; GN Add phone number | **change** to PHONE NUMBERS |
| Other type, Your own label, Label of your own | editor, Check Numbers | AP Custom; TB Custom | **change** to Custom |
| Add Picture…, Change Picture…, Remove Picture | editor | AP contact pictures; TB photo; GN avatar | keep (Apple) |
| + Add … | editor | AP Add; TB Add prefix and the like | keep |
| home fax, work fax | number labels | TB Fax, with Home and Work | keep |
| Save Contact | editor | AP Done | keep (only Apple read) |
| Flatten, Split | editor | no source | keep (his words) |

## The Toolbox and the Wizard

| Our word | Where | What the apps say | Verdict |
|---|---|---|---|
| Merge, Merge Contacts, Merge into | Toolbox | AP Merge Selected Cards; GC Merge, Merge all; CD Merge | keep |
| Merge by Hand | Toolbox | AP Merge Selected Cards; GC "select the contacts you want to merge"; nobody says by hand | **change** to Merge Selected Contacts (Merge Ticked Contacts if tick stays) |
| Duplicates, Similar Contacts | Toolbox | GC duplicate contact suggestions; Compelson similar contacts (snippet) | keep |
| Inner Duplicates | Toolbox | no source | keep |
| Search and Replace, Search for, Replace with | Toolbox | HIG Find and Replace | **change** to Find and Replace (the fields Find, Replace with) |
| Capitalization | Toolbox | HIG Capitalize (a verb, in Transformations) | keep |
| Country Codes, Add Codes | Toolbox | Compelson country codes (snippet) | keep |
| Fix Contacts | Toolbox | CD Fix All | keep |
| Preview, Skip, Undo All | Toolbox, Wizard | CD merged contact info, ignore; GC Undo changes | keep |

Not found in any source, kept: the filter words (Contains, Does not contain, Has, Lacks, Match), Put Back, Quit
Without Saving, Delete Duplicates, Delete Data, Delete Contacts, Missing Information, Invalid Contacts, Fill In Empty
Names, Tidy Names, Tidy Business and Job Names, Simplify Numbers, Next Found, Number Types, Check Numbers and its words
(Open in WhatsApp, Next Unchecked, Use Label, On WhatsApp, Not found on Telegram, Not checked).

## Proposed renames

1. State → State/Province (editor, Edit Ticked).
2. ZIP code → ZIP/Postal code (editor).
3. E-mail → Email, E-MAILS → EMAILS (Sort By, details).
4. PHONES → PHONE NUMBERS (details).
5. Other type, Your own label, Label of your own → Custom (editor, Check Numbers).
6. Merge by Hand → Merge Selected Contacts, or Merge Ticked Contacts if tick stays (Toolbox).
7. Search and Replace → Find and Replace; Search for → Find (Toolbox).
8. Open: tick → select. Kept unless approved, since Herbert asked for tick boxes in his own words.

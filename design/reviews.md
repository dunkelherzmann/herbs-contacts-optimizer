# Design reviews

One line per Designer verdict and per approval by dunkelherzmann, newest last, written by
`~/.agents/library/owner-preferences/scripts/review-log.py`. The commit is the one the review judged
(`+changes`: uncommitted work on top of it, committed together with this line).

- 2026-11-28 · mockups of every main window (design/*.png, before main f6bfbc2) · Designer FAIL, 1 high · round 1 · @ f6bfbc2 · proposal views missing (toolbox, wizard-start); example data inconsistent; fixed by the Drafter
- 2026-11-28 · mockups of every main window (design/*.png) · Designer PASS, 0 high · round 2 · @ f6bfbc2+changes · 3 low left: copy-to status line (fixed), wizard-step strip end and editor header right edge (a few px, open)
- 2026-11-28 · main-area work views (design/toolbox, toolbox-step, wizard-*, editor) · dunkelherzmann APPROVED · @ e1b91d1+changes · the rest of the mockups not yet approved
- 2026-11-28 · main-area work views as built (target/pictures: toolbox, steps, wizard, summary, editor; Mac) · Designer FAIL, 3 high · round 1 · @ 16f9fa0+changes · Toolbox list cut off; merge footer clipped; wizard start and summary buttons floating
- 2026-11-28 · main-area work views as built (target/pictures; Mac) · Designer PASS, 0 high · round 2 · @ 16f9fa0+changes · 10 low left, in bugs.md; Linux, Windows, title bar and hover not judged
- 2026-11-28 · main-area work views as built (target/pictures; Mac) · Designer PASS, 0 high · round 3 · @ 4076a79 · judged at a557ab0: the six points of the bugs.md mockup-gaps entry pass; 8 low, row-button height and code width fixed in ea18074, the rest in bugs.md
- 2026-11-28 · main-area work views as built (target/pictures; Mac light and dark, Linux Toolbox dark) · Designer PASS, 0 high · round 4 · @ 4076a79+changes · final pictures at ea18074 (0.2.57); 5 low: one-column names (unapproved grid), grey main buttons (bugs.md), Linux type wider than SF, Windows/title bar/hover not judged, Add an account… link (bugs.md)
- 2026-11-30 · Merge Contacts' list of a set (target/pictures/merge-set*.png; Mac off screen) · Designer PASS, 0 high · round 1 · @ df9bc97+changes · 11 low: description, heading weight, whole rows, current row fixed; radios, scrollbar, inset in bugs.md; hover, title bar, Linux, Windows not judged
- 2026-11-30 · Merge Contacts' list of a set (target/pictures/merge-set*.png; Mac off screen) · Designer FAIL, 1 high · round 2 · @ 1874a3a+changes · footer lost in the smallest window with Preview on; fixed: the body scrolls above the footer
- 2026-11-30 · Merge Contacts' list of a set and the shared step body (target/pictures/merge-set*.png, step-*.png; Mac off screen) · Designer PASS, 0 high · round 3 · @ af66879 · 6 low; smallest window's nested scroll and scrollbar place, focused fields' outline in bugs.md; judged at af66879
- 2026-11-30 · whole app against the shared look rules (46 pictures; Mac off screen) · Designer FAIL, 4 high · round 1 · @ af66879+changes · gaps in bugs.md; four conflicts between project and shared rules wait for dunkelherzmann
- 2026-11-30 · look fixes: Quit, dialogs, accent buttons, red Delete, Open a file… (target/pictures; Mac off screen) · Designer FAIL, 2 high · round 1 · @ 5d4e0e3+changes · Open a file… twice in the empty window, grey main button in two dialogs; both fixed
- 2026-11-30 · look fixes (target/pictures; Mac off screen) · Designer FAIL, 1 high · round 2 · @ 6b4dffb+changes · both round 1 highs fixed; no pictures of the Unlock and message dialogs, now drawn in light and dark
- 2026-11-30 · look fixes: Unlock and message dialogs (target/pictures; Mac off screen) · Designer PASS, 0 high · round 3 · @ 08c2317+changes · judged at 08c2317; 9 low, in bugs.md or logged before
- 2026-11-30 · mockups of Number Types (design/number-types*.png, toolbox.png) · Designer PASS, 0 high · round 1 · @ aecddf2+changes · 11 low: seven types for his three, hover places, scrollbars, narrow window; shown to dunkelherzmann, not approved yet
- 2026-11-30 · quit question (target/pictures/quit-typed.png; Mac off screen) · Designer FAIL, 1 high · round 1 · @ 3aea4e8+changes · the open form vanished behind the question; now it stays in sight
- 2026-11-30 · toolbar with Keep on Top and ☰ at the right end; quit and delete questions (target/pictures; Mac off screen) · Designer FAIL, 1 high · round 1 · @ 6eb5e70+changes · toolbar without highs; Edit Ticked Contacts vanished behind the quit question, now drawn
- 2026-11-30 · toolbar with Keep on Top and ☰ at the right end; quit and delete questions (target/pictures; Mac off screen) · Designer PASS, 0 high · round 2 · @ 692cd5b · 12 low, the new ones in bugs.md
- 2026-11-30 · mockups of Check on WhatsApp (design/number-types-check*.png) · Designer FAIL, 3 high · round 1 · @ 7bff6b1+changes · smallest window, word twice in a row, two ways back; fixed by the Drafter
- 2026-11-30 · mockups of Check on WhatsApp (design/number-types-check*.png) · Designer PASS, 0 high · round 2 · @ 7bff6b1+changes · 8 low; not yet approved by dunkelherzmann
- 2026-11-30 · delete one number and Put Back; Tidy Business and Job Names (target/pictures; Mac off screen) · Designer PASS, 0 high · round 1 · @ da0b3db+changes · judged at da0b3db; only text rules and tests changed after; lows in bugs.md
- 2026-11-30 · mockups of Number Types and Check on WhatsApp (design/number-types*.png) · dunkelherzmann APPROVED · @ 3881512 · "Yes, build both"; Telegram not included
- 2026-11-30 · Number Types, Check on WhatsApp and look changes as built (.build/pictures; Mac off screen) · Designer FAIL, 7 high · round 1 · @ c2a9c65 · finished state, headings, picture, whole button, low window fixed; Linux and Windows pictures and the two dialogs drawn
- 2026-11-30 · Number Types, Check on WhatsApp and look changes as built (.build/pictures*; three systems off screen) · Designer FAIL, 2 high · round 2 · @ 748b204 · seven highs of round 1 gone; pale red fill on Linux and Windows dark and cut numbers in the smallest window, both fixed
- 2026-11-30 · Number Types, Check on WhatsApp and look changes as built (.build/round3-*; three systems off screen) · Designer PASS, 0 high · round 3 · @ a1f0059 · 3 low: meaning line cut in the smallest window, long numbers and other red buttons not pictured
- 2026-11-30 · mockups of the main window, title bar A/B, icons, Check Numbers with Telegram (design/, branch design/next) · Designer FAIL, 2 high · round 1 · @ c9bcae9+changes · broken picture; a Telegram No without its limit in sight; back with the Drafter
- 2026-11-30 · title bar A (design/titlebar-compare.png) · dunkelherzmann APPROVED · @ c9bcae9+changes · "Title Bar A"
- 2026-11-30 · app icon 3 (design/icons.png) · dunkelherzmann APPROVED · @ c9bcae9+changes · "Icon 3"; seen before the 16 px drawing was simplified
- 2026-11-30 · last mockups (design/, branch design/next) · Designer PASS, 0 high · round 2 · @ c9bcae9+changes · 9 low
- 2026-11-30 · main window and Check Numbers with Telegram (design/main-*.png, filters*.png, number-types-check*.png) · dunkelherzmann APPROVED · @ 6220c42 · "Yes, build it"; includes Copy To and Move To in the ticked bar
- 2026-11-30 · the main window, Copy To and Move To, Check Numbers' smallest window as built (.build/pics-*; three systems off screen) · Designer FAIL, 2 high · round 1 · @ 90ffc4a · buttons not under each other and Merge without a shape on Linux; both and the mediums fixed in e081c96
- 2026-11-30 · same, after round 1 · Designer FAIL, 2 high · round 2 · @ e081c96 · Cancel without a shape on Linux dark; Undo didn't name what it takes back; both fixed in 07e984a
- 2026-11-30 · same, after round 2 · Designer PASS, 0 high · round 3 · @ 07e984a · lows in bugs.md; title bar, Dock and taskbar icons, the Mac's own keys and hover texts not pictured
- 2026-11-30 · the open look faults (.build/pics-*; three systems off screen) · Designer FAIL, 5 medium · round 1 · @ 6008ad4 · all fixed in 5bdb451
- 2026-11-30 · same, with Edit, Delete Contact, the label menu and the notes · Designer FAIL, 1 medium · round 2 · @ 0ac0f2b · label menu looked disabled; fixed, with its lows
- 2026-11-30 · same, last round · Designer PASS, 0 high, 0 medium · round 3 · @ 4bb97d9 · 55 of 483 pictures opened; only Esc's handling changed after
- 2026-11-30 · own labels in Check Numbers' label menu (.build/pics-*; three systems off screen) · Designer FAIL round 1 @ 7cd5839 and round 2 @ 60cf1a1 (Use without a button's look) · PASS, 0 high, 0 medium · round 3 · @ c998761 · 24 pictures; Use's fill on Linux dark made a step lighter after
- 2026-12-07 · README (README.md, docs/readme/window-{light,dark}.png) · Designer PASS, 0 high · round 1 · @ 24a1fd6 · judged 17bdce7; 4 lows fixed in 24a1fd6

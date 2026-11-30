# Finishing the batch of 2026-11-30 (branch feat/next-batch)

Herbert: "add telegram check, and then finish the rest. Don't install until fully done." Title bar A, icon 3 (his choices). Rule for
all projects: bulk work first, then one build, one round of checks, one install.

Done on the branch, green on the Mac only: Accounts removed; Undo and Redo (app/src/history.rs, BookId); Telegram beside
WhatsApp (Check Numbers); icon 3 in every size; title bar A (nothing to build).

Left, in order:
1. Main window as in design/main-light.png, main-dark.png, main-small.png, filters.png, layout.md: ONLY after his yes to them.
   Initials in list and panel, Edit and Delete at the panel's top right, ticked-contacts bar, "unsaved changes" in the status
   line, selected address book row, e-mails ending in "…", filter bar ending in "−", "No contact selected", Merge Address Books.
   Copy To and Move To in the ticked bar: its own open request (enhancements.md 164): ask before building.
2. Put Back as the same step as undoing that deletion (layout.md); now it is a new step.
3. SPECIFICATION.md: Check Numbers with Telegram (6.1), the icon. Ticks for Telegram, Accounts, Undo, icon.
4. One round: scripts/check.sh on the three machines (Linux and Windows have not compiled this branch yet), Designer with pictures
   from all three (.build/pics.sh in ~/Projects/hco-number-types shows how), Adversary (never starts an app), PR, pr-land.sh.
5. Install once on all three; then remove the memory note install-hold. Live tries then: Check Numbers with the real links, Keep on
   Top on Linux after a login, window place remembered.
Installed now: Mac and Windows 0.2.92, Linux 0.2.86.

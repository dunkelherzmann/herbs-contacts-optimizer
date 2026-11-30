#!/usr/bin/env python3
"""Writes core/src/number_data.rs: the ranges of every kind of number, per country.

    scripts/number_types.py PhoneNumberMetadata.xml VERSION

PhoneNumberMetadata.xml: github.com/google/libphonenumber, resources/, at the tag VERSION (Apache License 2.0).
"""
import re
import sys
import xml.etree.ElementTree as ET

KINDS = ["generalDesc", "premiumRate", "tollFree", "sharedCost", "voip", "personalNumber", "pager", "uan", "voicemail",
         "fixedLine", "mobile"]


def squeeze(text):
    return re.sub(r"\s", "", text or "")


def lengths(text):
    """"8,[9-11]" as a set of numbers."""
    out = set()
    if text == "-1":
        return set()
    for part in re.findall(r"\[\d+-\d+\]|\d+", text or ""):
        ends = [int(n) for n in re.findall(r"\d+", part)]
        out.update(range(ends[0], ends[-1] + 1))
    return out


meta, version = sys.argv[1], sys.argv[2]
by_code = {}
for t in ET.parse(meta).getroot().iter("territory"):
    by_code.setdefault(t.get("countryCode"), []).append(t)
rows = []
for code in sorted(by_code, key=int):
    # The main country of a shared code first, the others in the file's order.
    for t in sorted(by_code[code], key=lambda t: t.get("mainCountryForCode") != "true"):
        ranges, every, local = [], set(), set()
        for kind in KINDS:
            desc = t.find(kind)
            pattern = squeeze(desc.findtext("nationalNumberPattern")) if desc is not None else ""
            possible = desc.find("possibleLengths") if desc is not None else None
            found = lengths(possible.get("national")) if possible is not None else set()
            near = lengths(possible.get("localOnly")) if possible is not None else set()
            every |= found
            local |= near
            ranges.append((pattern, found))
        # The general range has no lengths of its own: those of all the kinds together.
        ranges[0] = (ranges[0][0], every)
        rows.append((t.get("id"), code, squeeze(t.get("leadingDigits")), squeeze(t.get("internationalPrefix")),
                     squeeze(t.get("nationalPrefixForParsing") or t.get("nationalPrefix")),
                     t.get("nationalPrefixTransformRule", ""), sorted(local - every), ranges))


def bits(numbers):
    return sum(1 << n for n in numbers)


out = [f"// Made by scripts/number_types.py from libphonenumber {version}'s metadata. Do not edit.", "",
       "use crate::numbers::Plan;", "", f"pub static PLANS: [Plan; {len(rows)}] = ["]
for iso, code, leading, idd, trunk, rule, local, ranges in rows:
    shown = ", ".join(f'(r"{p}", {bits(n)})' for p, n in ranges)
    out.append(f'    Plan {{ iso: "{iso}", code: "{code}", leading: r"{leading}", idd: r"{idd}", trunk: r"{trunk}", '
               f'rule: "{rule}", local: {bits(local)}, ranges: [{shown}] }},')
out.append("];")
open("core/src/number_data.rs", "w", encoding="utf-8").write("\n".join(out) + "\n")
print(len(rows), "plans")

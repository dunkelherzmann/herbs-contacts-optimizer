# Data and fonts from others

- Country codes and dialling prefixes (`core/src/countries_data.rs`) come from libphonenumber's
  `PhoneNumberMetadata.xml`, © Google and contributors, Apache License 2.0
  (github.com/google/libphonenumber).
- Country names in the same file come from Unicode CLDR, © Unicode, Inc., Unicode License v3
  (github.com/unicode-org/cldr-json).

`scripts/countries.py` makes the file from the two sources.

- The Linux and Windows versions carry the Inter font, version 4.001 with all its weights (`app/assets/Inter-Variable.ttf`), © The Inter Project
  Authors, SIL Open Font License 1.1 (github.com/rsms/inter; the licence is `app/assets/Inter-LICENSE.txt`).

- The ranges of every kind of phone number (`core/src/number_data.rs`) come from the same `PhoneNumberMetadata.xml`,
  version 9.0.44, through `scripts/number_types.py`. The test answers (`core/tests/data/number_types.tsv`) were made
  with the Python port of libphonenumber, `phonenumbers` 9.0.44 (Apache License 2.0), which the app does not carry.

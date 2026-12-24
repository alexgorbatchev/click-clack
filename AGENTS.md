# Click Clack

Read `README.md` for the build, run and verification commands.

## Interface glossary

Codes such as `D08` refer to entries in `glossary/site/entries.js`; `glossary/captures.mjs` names their source. In the same commit as an interface change, run `just glossary CODE...` for the changed parts with `ANDROID_SERIAL` naming a dedicated emulator, look at the new pictures and correct the text. Give a new part an entry and a capture. For a removed part, delete its entry, capture and media, and add its code to `retired`. Never renumber or reuse a code.

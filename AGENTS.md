# Click Clack

Read `README.md` for the build, run and verification commands.

## Target audience

Design for a 2.9-year-old boy. Make the first tap do something he can see. Use large, forgiving targets and let him repeat actions freely. He should be able to play without reading, counting, aiming precisely or timing a release. Keep settings and written instructions for grown-ups.

## Interface glossary

Codes such as `D08` refer to entries in `glossary/site/entries.js`; `glossary/captures.mjs` names their source. In the same commit as an interface change, run `just glossary CODE...` for the changed parts with `ANDROID_SERIAL` naming a dedicated emulator, look at the new pictures and correct the text. Give a new part an entry and a capture. For a removed part, delete its entry, capture and media, and add its code to `retired`. Never renumber or reuse a code.

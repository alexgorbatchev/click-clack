# Click Clack

Read `README.md` for the build, run and verification commands.

## Interface glossary

`glossary/` holds the visual glossary of the interface. Codes in requests, such as `D08`, refer to its entries in `glossary/site/entries.js`.

When a change affects a listed part, find its codes by matching the changed files with `source` in `glossary/captures.mjs`, run `just glossary CODE...` on a dedicated emulator, correct descriptions the change made untrue, and commit the new media with the change. Codes are permanent: never renumber or reuse one, and add the code of a removed entry to `retired`.

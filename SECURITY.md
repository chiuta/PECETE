# Security

PECETE handles signing keys, so the rules are strict:

- Private keys stay on your computer (`~/.pecete`) and go to GitHub only as encrypted repository or environment secrets. They are never typed into the GUI and never written to a log.
- The GUI listens on 127.0.0.1 only and needs a one-time launch key.
- Run `node pecete.mjs selfcheck` after every download: it compares the kit with `MANIFEST.sha256`.
- Nothing in this kit makes Windows SmartScreen or macOS Gatekeeper trust an app automatically; see `MANUAL.md` for what each platform really needs.

**Report a vulnerability** privately through GitHub: Security → Report a vulnerability, or write to alexio@trom.tf. Please do not open a public issue for a key-handling bug.

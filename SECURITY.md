# Security policy

## Supported versions

Only the latest commit on `main` receives security fixes while the project is early.

## Reporting a vulnerability

Please do not open a public issue. Use **Security → Report a vulnerability** on https://github.com/eulercodes/RustonicScanner. You will get a first reply within 7 days.

## What the scanner protects against

Scanning a plugin means loading it, and loading runs the plugin's code. The scanner does this in a separate process with a time limit, so a plugin that crashes or hangs cannot stop a scan or take down the application that uses it.

This is crash isolation. It is not a security sandbox: a malicious plugin runs with your user's permissions while it loads. Only scan plugins you trust.

In scope: memory-safety bugs in the scanner, unsafe handling of plugin folders or `moduleinfo.json`, and ways to make a scan run something other than the plugin being probed. Bugs inside a third-party plugin belong with that plugin's vendor.

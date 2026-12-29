# Security Policy

## Supported versions

The latest version of `decodin` on crates.io receives security updates.

## Reporting a vulnerability

Do not open a public GitHub issue for a security problem.

Report it through GitHub private vulnerability reporting:

https://github.com/riya-amemiya/decodin/security/advisories/new

If that form is unavailable, email riya-amemiya+github@tokidux.com.

Include a description of the issue, steps to reproduce, affected versions, and
a proof of concept when you have one.

Please wait for a maintainer response before any public disclosure.

## What to report

Report defects in this crate, including panics, a character returned for bytes
that are not its encoding, such as an overlong encoding or a surrogate, and a
returned length that is 0 for a slice with bytes or reaches past its end,
because other code checks text and moves through input with these results.

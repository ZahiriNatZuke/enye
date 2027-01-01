# Security policy

> Versión en español: [SECURITY.es.md](SECURITY.es.md). Both versions say the same thing.

## Reporting a vulnerability

Please **do not open a public issue** for a security problem.

Report it privately through **GitHub Security Advisories** on this repository: open the **Security** tab and choose
**Report a vulnerability**. That creates a private thread with the maintainers to discuss the problem, work on a fix
and agree on the disclosure.

Include, if you can:

- the Enye version (or commit) and the Windows version;
- the steps to reproduce, with the smallest input that triggers the problem;
- what you expected and what happened;
- the impact you think it has (for example keys reaching the wrong window, keys being recorded, or code running with
  more rights than the user).

Do not include real personal data or private paths. Use placeholders such as `%USERPROFILE%`.

## What to expect

This is volunteer work. The aim is to answer within a week and to publish a fix for a confirmed problem in the next
patch version; if that is not possible you will be told.

## Supported versions

Only the latest published version receives fixes.

## What Enye promises

- The resident program (`enye.exe`) never uses the network, is never elevated and does not store or log typed keys.
- It only opens other processes to read the path of their executable.
- With a recognised game or an excluded application in front, its keyboard hook is removed. In any other program in
  exclusive full screen the hook stays and the bar does not open.

A behaviour that breaks one of these is a security problem and is welcome as a report.

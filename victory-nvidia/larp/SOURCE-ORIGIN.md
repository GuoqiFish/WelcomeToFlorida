# Source origin

- Upstream repository: `gamingwithhomie/larp`
- Imported release: `v1.1.6`
- Imported commit: `c048b3a54c9539a79e781dd6c46a09a08603256f`
- Release date: 2026-12-06
- License: GPL-3.0-or-later, see `LICENSE`

This source import excludes upstream build output and `shaders/replace/`.
Game-derived replacement shaders and the FSR runtime stay in local runtime data
outside this repository. The WTF launcher builds the imported Larp source and
points it at those version-matched runtime files.

The import retains two local, opt-in watchdog controls for the supported Series X
1.0.2.1 executable. It checks the executable hash and watchdog instruction
signature before changing the title flag. It is inactive by default. A separate
stack-dump switch reports the other threads at the watchdog fault.

# Sevyn Open Console

SevynOS as the open console platform replacing locked console programs — no certification gate, owner-upgradeable. Part of SevynOS.

> "Anything that needs a license, we make an open-source to replace it."
> — "and make it better."
> — Kevon Porter, 2026-12-26

> "With this approach, we can have SevynOS as a beacon of hope in the gaming
> space, open, play our games on any machine, no lock-in."
> — Kevon Porter, 2026-12-26

**Replaces:** Licensed console programs (PlayStation / Xbox / Nintendo certification, devkits, NDAs, 30% platform cut)
**Status:** Building — platform as code: profiles, validator, QA checklist, economics model implemented

## Better, measurably

Developer economics (~88% revenue kept vs 70% illustrative), $0 devkit, no approval/no NDA, patch in minutes vs certification rounds, owner-upgradeable hardware, sideloading, trust-by-badge instead of gatekeeping.

**Trails today:** Installed base (~94M PS5 / ~176M Switch family / ~35M Xbox Series vs ~zero), catalog, payment trust, retail presence. Closes over a decade via runs-on-hardware-you-own + same-apps-everywhere + no-gate developer pitch.

## Approach

The replacement for a licensed console program is not a compile target — it is an open platform:
- **SevynOS on hardware you own**, including small-batch Sevyn-logo computers at daily-driver quality, owner-upgradeable with basic tools (no glued/soldered parts where replaceable will do, no proprietary fasteners, no parts-pairing).
- **Open store:** all apps through the Sevyn Store, official apps carry an authenticity badge — trust by badge, not gate. Developers publish as individual or company with Sevyn ID; no concept approval.
- **Console-shaped engineering** in the engine (platform abstraction, certification-shaped behaviors, Series S-class perf profile, packaging) without the engine core ever depending on a console SDK.
- Honest split: shipping on PlayStation/Xbox/Nintendo remains a platform-holder business decision; this repo is the open alternative, not a port.

## Implemented increment (2026-12-26)

The platform's promises as executable code in `src/lib.rs`:

- **Console profiles as config** (`profiles/*.json`): desktop /
  handheld / TV — resolution, fps, memory, input, owner-upgradeable —
  with a validator that rejects incoherent profiles using itemized
  bandwidth/fill-rate math (a handheld profile claiming 4K120 fails with
  numbers, tested).
- **QA checklist as code** (`docs/QA.md`): certification-shaped checks
  (signed bundle, input coverage, suspend/resume, profile switch,
  offline, no kernel anti-cheat, no DRM, frame budget) as a developer
  self-check that earns a badge and blocks nothing — trust by badge.
- **Economics model** (`docs/ECONOMICS.md`): published inputs, console
  figures labelled illustrative. $30 x 10k units: Sevyn keeps $264k
  (88%, $0 fixed, patch in ~10 min) vs illustrative console $205k (70%,
  $5k fixed, patch ~14 days). Break-even 0 vs 239 units.

Honest trailing axis: installed base (~94M PS5 / ~176M Switch family /
~35M Xbox Series vs ~zero). Better economics on zero users is zero
dollars today; the bet compounds over a decade.

## Proof criteria

- A developer builds, signs, and publishes a game to the Sevyn Store with no approval step and no fee beyond the published cut — timed, end to end.
- Same game package runs on desktop, handheld-class, and TV profiles via the adaptive runtime.
- Patch published and live on devices in minutes, measured.

## Program rules

1. The open replacement is the deliverable. Licensed integration is not
   planned; any exception requires Kevon's explicit word.
2. "Better" is measurable, not a slogan — it appears above with numbers,
   and the trailing axis is stated just as plainly.
3. Adopting a genuinely open library (MIT/Apache/BSD/zlib/CC0) satisfies
   the principle. Source-available-but-restricted does not.
4. No binary blobs, no patent-pool codecs as load-bearing paths, no
   hosted-service dependencies that can be revoked, no kernel anti-cheat.
5. Built properly: no shims, no approximation labeled as the real
   technique. Quality tiers for performance are proper engineering;
   faking a system is not.
6. Adaptive by default: quality knobs + tier budgets + frame-cost
   reporting for the engine's adaptive runtime, so games run playable
   and honest on any machine.

Full spec: [docs/SPEC.md](docs/SPEC.md). Contributing:
[CONTRIBUTING.md](CONTRIBUTING.md) (DCO sign-off, no CLA).

Part of [SevynOS](https://github.com/realkevonporter/sevynos) /
[Sevyn Engine](https://github.com/realkevonporter/sevyn-game-engine).
Sister replacement repos live under
[github.com/realkevonporter](https://github.com/realkevonporter) with the
`sevyn-` prefix.

## Round 2 (2026-12-27): saves, achievements, suspend/resume, platform QA

`src/platform.rs` — save slots with CRC-32 integrity (single-byte corruption
detected), versioned format with v1->v2 migration and future-version refusal,
atomic write-temp-rename store with `.bak` fallback, achievements with
progress targets and exactly-once unlock (idempotent re-recording),
suspend/resume lifecycle state machine (illegal transitions rejected, saves
only writable while Running, suspended time tracked), and 7 platform QA
checks composing with round-1 `run_qa`, passing on desktop/handheld/TV
profiles. 9 tests.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE). Adopted open libraries keep
their own licenses, recorded where they are adopted.

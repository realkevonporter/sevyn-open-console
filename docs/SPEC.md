# Sevyn Open Console — Specification

**Replaces:** Licensed console programs (PlayStation / Xbox / Nintendo certification, devkits, NDAs, 30% platform cut)
**Status:** Building — SevynOS itself; console-shaped platform work planned
**Size:** XL platform
**Sequence:** SevynOS daily-driver quality first; console-shaped engine work with cross-platform export.

## Principle

> "Anything that needs a license, we make an open-source to replace it."
> — "and make it better." — Kevon Porter, 2026-12-26

The open replacement is the deliverable, never the licensed integration.
"Better" means measurably better on named axes in the proof criteria,
with the trailing axis stated honestly and a plan to close it.

## Better axis

Developer economics (~88% revenue kept vs 70% illustrative), $0 devkit, no approval/no NDA, patch in minutes vs certification rounds, owner-upgradeable hardware, sideloading, trust-by-badge instead of gatekeeping.

## Trailing axis

Installed base (~94M PS5 / ~176M Switch family / ~35M Xbox Series vs ~zero), catalog, payment trust, retail presence. Closes over a decade via runs-on-hardware-you-own + same-apps-everywhere + no-gate developer pitch.

## Approach

The replacement for a licensed console program is not a compile target — it is an open platform:
- **SevynOS on hardware you own**, including small-batch Sevyn-logo computers at daily-driver quality, owner-upgradeable with basic tools (no glued/soldered parts where replaceable will do, no proprietary fasteners, no parts-pairing).
- **Open store:** all apps through the Sevyn Store, official apps carry an authenticity badge — trust by badge, not gate. Developers publish as individual or company with Sevyn ID; no concept approval.
- **Console-shaped engineering** in the engine (platform abstraction, certification-shaped behaviors, Series S-class perf profile, packaging) without the engine core ever depending on a console SDK.
- Honest split: shipping on PlayStation/Xbox/Nintendo remains a platform-holder business decision; this repo is the open alternative, not a port.

## Proof criteria

- A developer builds, signs, and publishes a game to the Sevyn Store with no approval step and no fee beyond the published cut — timed, end to end.
- Same game package runs on desktop, handheld-class, and TV profiles via the adaptive runtime.
- Patch published and live on devices in minutes, measured.

## Refused shortcuts

- No licensed SDK, binary blob, or hosted service as a load-bearing path.
- No approximation labeled as the real technique; honest partials are
  labeled with their limits.
- No silent quality degradation: adaptive tiers are declared, measured,
  and published.
- No copied licensed code, assets, models, weights, or text. Original
  work and genuinely open libraries only, with provenance recorded.

## Relation to Sevyn Engine / SevynOS

This replacement serves the Sevyn Engine AAA roadmap (God of War /
GTA-class capability) and the adaptive-runtime commitment: same game
package, any machine, no lock-in, resolution and quality decided
automatically from measured device capability. A system is not done
until it exposes quality knobs to the adaptive layer and holds its tier
budgets on more than the reference machine.

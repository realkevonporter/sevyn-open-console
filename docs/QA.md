# QA checklist — self-check, not a gate

On a licensed console, certification is a gate the platform holder runs
over weeks. Here the same-shaped checklist is code the developer runs in
seconds (`run_qa` in `src/lib.rs`). Failing items are reported; they do
not block publishing. Passing earns the "Sevyn QA passed" badge — trust
by badge, not gatekeeping.

Checks: signed bundle; permissions declared; input coverage for the
profile (gamepad/touch/keyboard-mouse); suspend/resume safe; profile
switch (same package desktop/handheld/TV); offline playable; no kernel
anti-cheat; no DRM; p95 frame time within the profile's fps budget;
package size sane.

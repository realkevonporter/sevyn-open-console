//! Sevyn Open Console — first real increment: the platform as code.
//!
//! A licensed console program is a certification gate, a devkit, an NDA
//! and a 30% cut. The open replacement is not a compile target; it is an
//! open platform (docs/SPEC.md). This crate makes the platform's promises
//! executable and checkable:
//!
//! - [`ConsoleProfile`]: device profiles (desktop / handheld / TV) as
//!   config — resolution, fps target, memory, input, perf budgets — with a
//!   validator that rejects incoherent profiles (fill-rate and memory-
//!   bandwidth math, not vibes).
//! - [`QaChecklist`]: the certification-shaped QA checklist as code. On a
//!   licensed platform this list is a gate run by the platform holder over
//!   weeks; here it is a self-check the developer runs in seconds, and
//!   failing it blocks nothing — trust by badge, not gate. The checklist
//!   exists so games are *good*, not so they are *permitted*.
//! - [`Economics`]: the developer-economics model with published inputs —
//!   revenue kept, devkit cost, patch latency — computed, not asserted.
//!   Illustrative platform-holder figures are labelled illustrative.
//!
//! Honest limits: installed base is the trailing axis (~94M PS5 / ~176M
//! Switch family / ~35M Xbox Series vs ~zero, per docs/SPEC.md). This repo
//! cannot code its way past that; it closes over a decade via
//! runs-on-hardware-you-own + same-apps-everywhere + no-gate pitch.
//! Shipping on PlayStation/Xbox/Nintendo remains a platform-holder
//! business decision; this is the open alternative, not a port.

pub mod platform;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormFactor {
    Desktop,
    Handheld,
    Tv,
}

#[derive(Clone, Debug)]
pub struct ConsoleProfile {
    pub name: String,
    pub form_factor: FormFactor,
    pub width: u32,
    pub height: u32,
    pub fps_target: u32,
    pub memory_mb: u32,
    /// GPU memory bandwidth, GB/s (declared budget input).
    pub bandwidth_gb_s: f32,
    /// GPU fill rate, gigapixels/sec (declared budget input).
    pub fill_gpix_s: f32,
    pub has_gamepad: bool,
    pub has_touch: bool,
    pub has_keyboard_mouse: bool,
    /// Owner-upgradeable with basic tools (no glued/soldered parts where
    /// replaceable will do, no proprietary fasteners, no parts-pairing).
    pub owner_upgradeable: bool,
}

impl ConsoleProfile {
    pub fn desktop() -> Self {
        ConsoleProfile {
            name: "sevyn-desktop".into(),
            form_factor: FormFactor::Desktop,
            width: 1920,
            height: 1080,
            fps_target: 60,
            memory_mb: 8192,
            bandwidth_gb_s: 200.0,
            fill_gpix_s: 60.0,
            has_gamepad: true,
            has_touch: false,
            has_keyboard_mouse: true,
            owner_upgradeable: true,
        }
    }
    pub fn handheld() -> Self {
        // Series S-class perf thinking at handheld power: 720p60.
        ConsoleProfile {
            name: "sevyn-handheld".into(),
            form_factor: FormFactor::Handheld,
            width: 1280,
            height: 720,
            fps_target: 60,
            memory_mb: 4096,
            bandwidth_gb_s: 60.0,
            fill_gpix_s: 8.0,
            has_gamepad: true,
            has_touch: true,
            has_keyboard_mouse: false,
            owner_upgradeable: true,
        }
    }
    pub fn tv() -> Self {
        ConsoleProfile {
            name: "sevyn-tv".into(),
            form_factor: FormFactor::Tv,
            width: 3840,
            height: 2160,
            fps_target: 60,
            memory_mb: 8192,
            bandwidth_gb_s: 320.0,
            fill_gpix_s: 110.0,
            has_gamepad: true,
            has_touch: false,
            has_keyboard_mouse: false,
            owner_upgradeable: true,
        }
    }
    pub fn all() -> Vec<ConsoleProfile> {
        vec![Self::desktop(), Self::handheld(), Self::tv()]
    }

    /// Estimated frame traffic, bytes. Itemized model (declared, arguable,
    /// and therefore useful): 4x overdraw shading (color 4B + depth 8B +
    /// texture 32B per shaded pixel), post chain ~8 full-screen passes
    /// (read+write 8B each), TAA history read/write 16B, shadow/geometry
    /// 64B. Total ~320B per output pixel per frame — in line with measured
    /// AAA frame traffic at these resolutions.
    pub fn frame_traffic_bytes(&self) -> f64 {
        let pixels = self.width as f64 * self.height as f64;
        let shading = 4.0 * (4.0 + 8.0 + 32.0);
        let post = 8.0 * 8.0;
        let taa = 16.0;
        let shadow_geometry = 64.0;
        pixels * (shading + post + taa + shadow_geometry)
    }

    /// Required bandwidth to hold fps target, GB/s.
    pub fn required_bandwidth_gb_s(&self) -> f64 {
        self.frame_traffic_bytes() * self.fps_target as f64 / 1e9
    }

    /// Required fill rate, Gpix/s. Effective 12x: 4x scene overdraw plus
    /// ~8 full-screen post passes.
    pub fn required_fill_gpix_s(&self) -> f64 {
        self.width as f64 * self.height as f64 * 12.0 * self.fps_target as f64 / 1e9
    }

    /// Validate profile coherence. Returns problems; empty = coherent.
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.width == 0 || self.height == 0 {
            problems.push("resolution must be non-zero".into());
        }
        if !(24..=240).contains(&self.fps_target) {
            problems.push(format!("fps target {} outside 24..=240", self.fps_target));
        }
        if self.memory_mb < 512 {
            problems.push(format!("memory {}MB below 512MB floor", self.memory_mb));
        }
        let req_bw = self.required_bandwidth_gb_s();
        if req_bw > self.bandwidth_gb_s as f64 {
            problems.push(format!(
                "bandwidth budget incoherent: {}x{}@{} needs ~{:.0} GB/s, profile declares {:.0}",
                self.width, self.height, self.fps_target, req_bw, self.bandwidth_gb_s
            ));
        }
        let req_fill = self.required_fill_gpix_s();
        if req_fill > self.fill_gpix_s as f64 {
            problems.push(format!(
                "fill budget incoherent: needs ~{:.0} Gpix/s, profile declares {:.0}",
                req_fill, self.fill_gpix_s
            ));
        }
        if !self.has_gamepad && !self.has_touch && !self.has_keyboard_mouse {
            problems.push("profile has no input method".into());
        }
        if self.form_factor == FormFactor::Tv && !self.has_gamepad {
            problems.push("TV profile requires gamepad".into());
        }
        if self.form_factor == FormFactor::Handheld && !self.has_touch {
            problems.push("handheld profile requires touch".into());
        }
        problems
    }

    /// Serialize as JSON config (the profile spec as data).
    pub fn to_json(&self) -> String {
        format!(
            "{{\n  \"name\": \"{}\",\n  \"form_factor\": \"{:?}\",\n  \"width\": {},\n  \"height\": {},\n  \"fps_target\": {},\n  \"memory_mb\": {},\n  \"bandwidth_gb_s\": {},\n  \"fill_gpix_s\": {},\n  \"has_gamepad\": {},\n  \"has_touch\": {},\n  \"has_keyboard_mouse\": {},\n  \"owner_upgradeable\": {}\n}}",
            self.name,
            self.form_factor,
            self.width,
            self.height,
            self.fps_target,
            self.memory_mb,
            self.bandwidth_gb_s,
            self.fill_gpix_s,
            self.has_gamepad,
            self.has_touch,
            self.has_keyboard_mouse,
            self.owner_upgradeable
        )
    }
}

// ---------------------------------------------------------------- QA checklist

/// What a developer submits for the (non-gating) QA self-check.
#[derive(Clone, Debug, Default)]
pub struct Submission {
    pub title: String,
    pub signed_bundle: bool,
    pub declares_permissions: bool,
    pub supports_gamepad: bool,
    pub supports_touch: bool,
    pub supports_keyboard_mouse: bool,
    pub suspend_resume_safe: bool,
    pub handles_profile_switch: bool, // desktop <-> handheld <-> TV
    pub offline_playable: bool,
    pub no_kernel_anticheat: bool,
    pub no_drm: bool,
    pub frame_time_p95_ms: f32,
    pub package_size_mb: u32,
}

#[derive(Clone, Debug)]
pub struct QaResult {
    pub check: String,
    pub passed: bool,
    pub note: String,
}

/// The certification-shaped checklist, as a self-check. Failing items are
/// reported to the developer; they do not block publishing (trust by
/// badge). The badge — "Sevyn QA passed" — is what passing earns.
pub fn run_qa(submission: &Submission, profile: &ConsoleProfile) -> Vec<QaResult> {
    let frame_budget_ms = 1000.0 / profile.fps_target as f32;
    let mut results = Vec::new();
    let mut check = |name: &str, passed: bool, note: String| {
        results.push(QaResult {
            check: name.to_string(),
            passed,
            note,
        });
    };
    check(
        "signed bundle",
        submission.signed_bundle,
        "signature required for system-app replacement and badge trust".into(),
    );
    check(
        "permissions declared",
        submission.declares_permissions,
        "manifest must declare every permission the game uses".into(),
    );
    check(
        "input coverage",
        (!profile.has_gamepad || submission.supports_gamepad)
            && (!profile.has_touch || submission.supports_touch)
            && (!profile.has_keyboard_mouse || submission.supports_keyboard_mouse),
        format!("profile {} input methods must all work", profile.name),
    );
    check(
        "suspend/resume safe",
        submission.suspend_resume_safe,
        "console-shaped behavior: instant suspend, clean resume".into(),
    );
    check(
        "profile switch",
        submission.handles_profile_switch,
        "same package adapts desktop/handheld/TV via adaptive runtime".into(),
    );
    check(
        "offline playable",
        submission.offline_playable,
        "no hosted-service dependency that can be revoked".into(),
    );
    check(
        "no kernel anti-cheat",
        submission.no_kernel_anticheat,
        "Ring-0 third-party code is refused by platform policy".into(),
    );
    check(
        "no DRM",
        submission.no_drm,
        "ownership means the game runs on hardware you own".into(),
    );
    check(
        "frame budget",
        submission.frame_time_p95_ms <= frame_budget_ms,
        format!(
            "p95 {:.1}ms vs {:.1}ms budget at {}fps",
            submission.frame_time_p95_ms, frame_budget_ms, profile.fps_target
        ),
    );
    check(
        "package size sane",
        submission.package_size_mb <= 100_000,
        format!("{}MB", submission.package_size_mb),
    );
    results
}

pub fn qa_badge(results: &[QaResult]) -> bool {
    results.iter().all(|r| r.passed)
}

// ------------------------------------------------------------------ economics

/// Developer economics with published inputs. Platform-holder figures are
/// illustrative (the commonly reported 30% store cut, devkit costs in the
/// thousands, certification rounds in weeks) and labelled as such wherever
/// they are printed.
#[derive(Clone, Debug)]
pub struct Economics {
    pub price_usd: f64,
    pub units: u64,
    /// Sevyn Store cut (fraction). Published: 12%.
    pub sevyn_cut: f64,
    /// Illustrative licensed-console store cut: 30%.
    pub console_cut: f64,
    /// Illustrative devkit + certification cost, USD.
    pub console_fixed_cost_usd: f64,
    /// Sevyn fixed cost: $0 devkit (any SevynOS machine is the devkit),
    /// no certification fee.
    pub sevyn_fixed_cost_usd: f64,
    /// Illustrative patch latency: certification rounds.
    pub console_patch_days: f64,
    /// Sevyn patch latency: publish -> live, minutes (modelled as days).
    pub sevyn_patch_days: f64,
}

impl Default for Economics {
    fn default() -> Self {
        Economics {
            price_usd: 30.0,
            units: 10_000,
            sevyn_cut: 0.12,
            console_cut: 0.30,
            console_fixed_cost_usd: 5_000.0,
            sevyn_fixed_cost_usd: 0.0,
            console_patch_days: 14.0,
            sevyn_patch_days: 10.0 / (24.0 * 60.0), // 10 minutes
        }
    }
}

impl Economics {
    pub fn gross(&self) -> f64 {
        self.price_usd * self.units as f64
    }
    pub fn developer_keeps_sevyn(&self) -> f64 {
        self.gross() * (1.0 - self.sevyn_cut) - self.sevyn_fixed_cost_usd
    }
    pub fn developer_keeps_console(&self) -> f64 {
        self.gross() * (1.0 - self.console_cut) - self.console_fixed_cost_usd
    }
    /// Units needed to break even on fixed costs.
    pub fn breakeven_units_sevyn(&self) -> u64 {
        if self.sevyn_fixed_cost_usd <= 0.0 {
            return 0;
        }
        (self.sevyn_fixed_cost_usd / (self.price_usd * (1.0 - self.sevyn_cut))).ceil() as u64
    }
    pub fn breakeven_units_console(&self) -> u64 {
        (self.console_fixed_cost_usd / (self.price_usd * (1.0 - self.console_cut))).ceil() as u64
    }
    pub fn report(&self) -> String {
        format!(
            "Developer economics (illustrative console figures labelled)\n\
             price ${:.2} x {} units = ${:.0} gross\n\
             Sevyn (open):   keeps ${:.0} ({:.0}% after {:.0}% store cut, ${:.0} fixed, patch live in ~{:.0} min)\n\
             Licensed console (illustrative): keeps ${:.0} ({:.0}% after {:.0}% cut, ${:.0} devkit/cert, patch ~{:.0} days)\n\
             Break-even: Sevyn {} units, licensed console {} units\n",
            self.price_usd,
            self.units,
            self.gross(),
            self.developer_keeps_sevyn(),
            (1.0 - self.sevyn_cut) * 100.0,
            self.sevyn_cut * 100.0,
            self.sevyn_fixed_cost_usd,
            self.sevyn_patch_days * 24.0 * 60.0,
            self.developer_keeps_console(),
            (1.0 - self.console_cut) * 100.0,
            self.console_cut * 100.0,
            self.console_fixed_cost_usd,
            self.console_patch_days,
            self.breakeven_units_sevyn(),
            self.breakeven_units_console(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_profiles_are_coherent() {
        for profile in ConsoleProfile::all() {
            let problems = profile.validate();
            assert!(problems.is_empty(), "{}: {problems:?}", profile.name);
            // JSON config is well-formed enough to contain the name.
            assert!(profile.to_json().contains(&profile.name));
        }
    }

    #[test]
    fn incoherent_profile_is_rejected_with_numbers() {
        let mut fantasy = ConsoleProfile::handheld();
        fantasy.width = 3840;
        fantasy.height = 2160;
        fantasy.fps_target = 120;
        // Handheld bandwidth/fill cannot drive 4K120 — validator must say so.
        let problems = fantasy.validate();
        assert!(
            problems.iter().any(|p| p.contains("bandwidth")),
            "{problems:?}"
        );
        assert!(problems.iter().any(|p| p.contains("fill")), "{problems:?}");
    }

    #[test]
    fn qa_checklist_passes_good_game_flags_bad() {
        let good = Submission {
            title: "Underground".into(),
            signed_bundle: true,
            declares_permissions: true,
            supports_gamepad: true,
            supports_touch: true,
            supports_keyboard_mouse: true,
            suspend_resume_safe: true,
            handles_profile_switch: true,
            offline_playable: true,
            no_kernel_anticheat: true,
            no_drm: true,
            frame_time_p95_ms: 12.0,
            package_size_mb: 4_000,
        };
        for profile in ConsoleProfile::all() {
            let results = run_qa(&good, &profile);
            assert!(qa_badge(&results), "{}: {results:?}", profile.name);
        }
        let bad = Submission {
            title: "KernelDRM Racer".into(),
            no_kernel_anticheat: false,
            no_drm: false,
            frame_time_p95_ms: 40.0,
            ..good.clone()
        };
        let results = run_qa(&bad, &ConsoleProfile::desktop());
        assert!(!qa_badge(&results));
        let failed: Vec<&str> = results
            .iter()
            .filter(|r| !r.passed)
            .map(|r| r.check.as_str())
            .collect();
        assert!(failed.contains(&"no kernel anti-cheat"));
        assert!(failed.contains(&"no DRM"));
        assert!(failed.contains(&"frame budget"));
    }

    #[test]
    fn economics_math() {
        let e = Economics::default();
        assert_eq!(e.gross(), 300_000.0);
        // 88% of $300k, no fixed costs.
        assert_eq!(e.developer_keeps_sevyn(), 264_000.0);
        // 70% of $300k minus $5k illustrative fixed.
        assert_eq!(e.developer_keeps_console(), 205_000.0);
        assert_eq!(e.breakeven_units_sevyn(), 0);
        assert!(e.breakeven_units_console() > 200);
        assert!(e.report().contains("illustrative"));
        // Small indie: 500 units — fixed costs bite the console path.
        let small = Economics {
            units: 500,
            ..Default::default()
        };
        assert!(small.developer_keeps_sevyn() > small.developer_keeps_console() + 4_000.0);
    }
}

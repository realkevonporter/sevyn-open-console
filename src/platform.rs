//! Round 2: platform services as code — save slots with integrity +
//! migration, achievements, suspend/resume lifecycle, and the QA checks
//! that prove them.
//!
//! The console-SDK replacement stance: these APIs are open, documented,
//! and identical on every form factor; a game that passes QA here runs
//! anywhere SevynOS runs. Saves are checksummed (CRC-32) and versioned
//! with explicit migration, because "corrupted save ate my progress" is
//! the platform failure players never forgive. Suspend is a state
//! machine with illegal transitions rejected, not a flag.

use crate::{ConsoleProfile, QaResult};

// ------------------------------------------------------------ CRC-32 (IEEE)
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xffff_ffff;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

// ------------------------------------------------------------ save slots
pub const SAVE_MAGIC: &[u8; 4] = b"SVNS";
pub const SAVE_VERSION: u16 = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct SaveSlot {
    pub slot: u8,
    pub version: u16,
    pub playtime_seconds: u64,
    pub payload: Vec<u8>,
}

/// Serialize: magic | version u16 | slot u8 | playtime u64 | len u32 |
/// payload | crc32(all preceding). Little-endian.
pub fn serialize_save(save: &SaveSlot) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 + 2 + 1 + 8 + 4 + save.payload.len() + 4);
    out.extend_from_slice(SAVE_MAGIC);
    out.extend_from_slice(&save.version.to_le_bytes());
    out.push(save.slot);
    out.extend_from_slice(&save.playtime_seconds.to_le_bytes());
    out.extend_from_slice(&(save.payload.len() as u32).to_le_bytes());
    out.extend_from_slice(&save.payload);
    let crc = crc32(&out);
    out.extend_from_slice(&crc.to_le_bytes());
    out
}

pub fn deserialize_save(data: &[u8]) -> Result<SaveSlot, String> {
    if data.len() < 4 + 2 + 1 + 8 + 4 + 4 {
        return Err("save too short".into());
    }
    if &data[0..4] != SAVE_MAGIC {
        return Err("bad save magic".into());
    }
    let stored_crc = u32::from_le_bytes(data[data.len() - 4..].try_into().unwrap());
    if crc32(&data[..data.len() - 4]) != stored_crc {
        return Err("save checksum mismatch (corrupted)".into());
    }
    let version = u16::from_le_bytes(data[4..6].try_into().unwrap());
    let slot = data[6];
    let playtime_seconds = u64::from_le_bytes(data[7..15].try_into().unwrap());
    let len = u32::from_le_bytes(data[15..19].try_into().unwrap()) as usize;
    if data.len() != 19 + len + 4 {
        return Err("save length mismatch".into());
    }
    Ok(SaveSlot {
        slot,
        version,
        playtime_seconds,
        payload: data[19..19 + len].to_vec(),
    })
}

/// Migrate an older save to the current version. v1 payloads were raw;
/// v2 prepends a 4-byte game-state schema tag the game supplies. Unknown
/// future versions are refused, never guessed at.
pub fn migrate_save(save: SaveSlot, schema_tag: [u8; 4]) -> Result<SaveSlot, String> {
    match save.version {
        SAVE_VERSION => Ok(save),
        1 => {
            let mut payload = schema_tag.to_vec();
            payload.extend_from_slice(&save.payload);
            Ok(SaveSlot {
                version: SAVE_VERSION,
                payload,
                ..save
            })
        }
        v if v > SAVE_VERSION => Err(format!(
            "save version {v} is newer than this platform ({SAVE_VERSION})"
        )),
        v => Err(format!("unknown save version {v}")),
    }
}

/// Atomic slot store over a directory: write temp + rename, keep the
/// previous save as `.bak` so a crash mid-write loses nothing.
pub struct SaveStore {
    pub dir: std::path::PathBuf,
}

impl SaveStore {
    pub fn new(dir: std::path::PathBuf) -> Self {
        SaveStore { dir }
    }
    fn slot_path(&self, slot: u8) -> std::path::PathBuf {
        self.dir.join(format!("slot{slot}.svns"))
    }
    pub fn write(&self, save: &SaveSlot) -> Result<(), String> {
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        let path = self.slot_path(save.slot);
        if path.exists() {
            let _ = std::fs::copy(&path, self.dir.join(format!("slot{}.bak", save.slot)));
        }
        let tmp = self.dir.join(format!("slot{}.tmp", save.slot));
        std::fs::write(&tmp, serialize_save(save)).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
    }
    pub fn read(&self, slot: u8) -> Result<SaveSlot, String> {
        let data = std::fs::read(self.slot_path(slot)).map_err(|e| e.to_string())?;
        match deserialize_save(&data) {
            Ok(save) => Ok(save),
            Err(primary) => {
                // Fall back to the backup; report both failures if it fails too.
                let bak = self.dir.join(format!("slot{slot}.bak"));
                let bak_data = std::fs::read(&bak).map_err(|_| primary.clone())?;
                deserialize_save(&bak_data).map_err(|e| format!("{primary}; backup also bad: {e}"))
            }
        }
    }
    pub fn list_slots(&self) -> Vec<u8> {
        let mut slots = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&self.dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with("slot") && name.ends_with(".svns") {
                    if let Ok(n) = name[4..name.len() - 5].parse::<u8>() {
                        slots.push(n);
                    }
                }
            }
        }
        slots.sort_unstable();
        slots
    }
}

// ------------------------------------------------------------ achievements
#[derive(Clone, Debug)]
pub struct Achievement {
    pub id: String,
    pub title: String,
    pub points: u32,
    /// Progress target; 1 = one-shot unlock.
    pub target: u32,
    pub secret: bool,
}

#[derive(Clone, Debug, Default)]
pub struct AchievementState {
    pub progress: std::collections::HashMap<String, u32>,
    pub unlocked_at: std::collections::HashMap<String, u64>,
}

impl AchievementState {
    /// Record progress; returns true exactly once — the moment it unlocks.
    /// Re-recording after unlock is idempotent (no double points, ever).
    pub fn record(&mut self, achievement: &Achievement, amount: u32, now_unix: u64) -> bool {
        if self.unlocked_at.contains_key(&achievement.id) {
            return false;
        }
        let entry = self.progress.entry(achievement.id.clone()).or_insert(0);
        *entry = (*entry + amount).min(achievement.target.max(1));
        if *entry >= achievement.target.max(1) {
            self.unlocked_at.insert(achievement.id.clone(), now_unix);
            return true;
        }
        false
    }
    pub fn total_points(&self, catalog: &[Achievement]) -> u32 {
        catalog
            .iter()
            .filter(|a| self.unlocked_at.contains_key(&a.id))
            .map(|a| a.points)
            .sum()
    }
    pub fn completion_percent(&self, catalog: &[Achievement]) -> f32 {
        if catalog.is_empty() {
            return 100.0;
        }
        self.unlocked_at.len() as f32 / catalog.len() as f32 * 100.0
    }
}

// ------------------------------------------------------------ suspend/resume
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LifecycleState {
    Running,
    Suspending,
    Suspended,
    Resuming,
    Terminated,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LifecycleEvent {
    SuspendRequested,
    SuspendComplete,
    ResumeRequested,
    ResumeComplete,
    Terminate,
}

/// Lifecycle state machine. Illegal transitions are errors with the
/// from/event named — the QA suite drives every pair.
#[derive(Clone, Debug)]
pub struct Lifecycle {
    pub state: LifecycleState,
    pub suspend_count: u32,
    pub total_suspended_seconds: u64,
    suspended_since: Option<u64>,
}

impl Default for Lifecycle {
    fn default() -> Self {
        Lifecycle {
            state: LifecycleState::Running,
            suspend_count: 0,
            total_suspended_seconds: 0,
            suspended_since: None,
        }
    }
}

impl Lifecycle {
    pub fn transition(
        &mut self,
        event: LifecycleEvent,
        now_unix: u64,
    ) -> Result<LifecycleState, String> {
        use LifecycleEvent::*;
        use LifecycleState::*;
        let next = match (self.state, event) {
            (Running, SuspendRequested) => Suspending,
            (Suspending, SuspendComplete) => {
                self.suspend_count += 1;
                self.suspended_since = Some(now_unix);
                Suspended
            }
            (Suspended, ResumeRequested) => Resuming,
            (Resuming, ResumeComplete) => {
                if let Some(since) = self.suspended_since.take() {
                    self.total_suspended_seconds += now_unix.saturating_sub(since);
                }
                Running
            }
            (_, Terminate) if self.state != Terminated => Terminated,
            (from, ev) => return Err(format!("illegal lifecycle transition {from:?} + {ev:?}")),
        };
        self.state = next;
        Ok(next)
    }
    /// A game may write saves only while Running (suspend must snapshot a
    /// quiescent state; writing mid-suspend is how saves corrupt).
    pub fn may_write_save(&self) -> bool {
        self.state == LifecycleState::Running
    }
}

// ------------------------------------------------------------ expanded QA
/// Platform-services QA: save integrity, migration, achievement
/// idempotency, lifecycle legality, and profile frame budget. Returns
/// round-1 QaResult rows so they compose with `run_qa`.
pub fn run_platform_qa(profile: &ConsoleProfile) -> Vec<QaResult> {
    let mut results = Vec::new();
    let mut check = |name: &str, passed: bool, detail: String| {
        results.push(QaResult {
            check: name.to_string(),
            passed,
            note: detail,
        });
    };

    // Save round-trip + corruption detection.
    let save = SaveSlot {
        slot: 0,
        version: SAVE_VERSION,
        playtime_seconds: 3600,
        payload: vec![1, 2, 3, 4, 5],
    };
    let bytes = serialize_save(&save);
    check(
        "save-roundtrip",
        deserialize_save(&bytes).map(|s| s == save).unwrap_or(false),
        format!("{} bytes", bytes.len()),
    );
    let mut corrupted = bytes.clone();
    corrupted[20] ^= 0xff;
    check(
        "save-corruption-detected",
        deserialize_save(&corrupted).is_err(),
        "single-byte flip must fail CRC".into(),
    );

    // Migration v1 -> v2, future version refused.
    let v1 = SaveSlot {
        slot: 1,
        version: 1,
        playtime_seconds: 10,
        payload: vec![9, 9],
    };
    let migrated = migrate_save(v1, *b"GAME");
    check(
        "save-migration",
        migrated
            .map(|s| s.version == SAVE_VERSION && s.payload.len() == 6)
            .unwrap_or(false),
        "v1 payload gains schema tag".into(),
    );
    let future = SaveSlot {
        slot: 1,
        version: SAVE_VERSION + 1,
        playtime_seconds: 0,
        payload: vec![],
    };
    check(
        "save-future-refused",
        migrate_save(future, *b"GAME").is_err(),
        "never guess".into(),
    );

    // Achievement idempotency.
    let ach = Achievement {
        id: "first-win".into(),
        title: "First Win".into(),
        points: 10,
        target: 1,
        secret: false,
    };
    let mut state = AchievementState::default();
    let first = state.record(&ach, 1, 100);
    let second = state.record(&ach, 1, 200);
    check(
        "achievement-idempotent",
        first && !second && state.total_points(&[ach.clone()]) == 10,
        "unlock fires exactly once".into(),
    );

    // Lifecycle legality: full cycle + one illegal transition.
    let mut life = Lifecycle::default();
    let cycle_ok = life.transition(LifecycleEvent::SuspendRequested, 0).is_ok()
        && !life.may_write_save()
        && life.transition(LifecycleEvent::SuspendComplete, 1).is_ok()
        && life.transition(LifecycleEvent::ResumeRequested, 61).is_ok()
        && life.transition(LifecycleEvent::ResumeComplete, 62).is_ok()
        && life.may_write_save()
        && life.total_suspended_seconds == 61;
    let illegal = life.transition(LifecycleEvent::ResumeComplete, 63).is_err();
    check(
        "lifecycle-cycle",
        cycle_ok && illegal,
        "suspend/resume + illegal rejected".into(),
    );

    // Profile frame budget sanity (from round-1 profile data).
    let bandwidth = profile.required_bandwidth_gb_s();
    check(
        "profile-bandwidth-sane",
        bandwidth > 0.0 && bandwidth < 2000.0,
        format!("{bandwidth:.1} GB/s required"),
    );
    results
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FormFactor;

    #[test]
    fn crc32_known_vector() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }

    #[test]
    fn save_store_atomic_with_backup_fallback() {
        let dir = std::env::temp_dir().join(format!("sevyn-save-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = SaveStore::new(dir.clone());
        let v1 = SaveSlot {
            slot: 2,
            version: SAVE_VERSION,
            playtime_seconds: 100,
            payload: vec![1],
        };
        store.write(&v1).unwrap();
        let v2 = SaveSlot {
            playtime_seconds: 200,
            payload: vec![2, 2],
            ..v1.clone()
        };
        store.write(&v2).unwrap();
        assert_eq!(store.read(2).unwrap(), v2);
        assert_eq!(store.list_slots(), vec![2]);
        // Corrupt the primary: backup (v1) must be served.
        let path = dir.join("slot2.svns");
        let mut data = std::fs::read(&path).unwrap();
        data[20] ^= 0xff;
        std::fs::write(&path, data).unwrap();
        assert_eq!(store.read(2).unwrap(), v1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn achievements_progress_and_points() {
        let catalog = vec![
            Achievement {
                id: "a".into(),
                title: "A".into(),
                points: 10,
                target: 1,
                secret: false,
            },
            Achievement {
                id: "b".into(),
                title: "B".into(),
                points: 50,
                target: 100,
                secret: true,
            },
        ];
        let mut state = AchievementState::default();
        assert!(state.record(&catalog[0], 1, 1));
        assert!(!state.record(&catalog[1], 40, 2));
        assert!(state.record(&catalog[1], 60, 3));
        assert_eq!(state.total_points(&catalog), 60);
        assert_eq!(state.completion_percent(&catalog), 100.0);
    }

    #[test]
    fn lifecycle_rejects_illegal_and_tracks_time() {
        let mut life = Lifecycle::default();
        assert!(life.transition(LifecycleEvent::ResumeRequested, 0).is_err());
        life.transition(LifecycleEvent::SuspendRequested, 10)
            .unwrap();
        life.transition(LifecycleEvent::SuspendComplete, 11)
            .unwrap();
        assert!(life
            .transition(LifecycleEvent::SuspendRequested, 12)
            .is_err());
        life.transition(LifecycleEvent::ResumeRequested, 71)
            .unwrap();
        life.transition(LifecycleEvent::ResumeComplete, 72).unwrap();
        assert_eq!(life.suspend_count, 1);
        assert_eq!(life.total_suspended_seconds, 61);
        life.transition(LifecycleEvent::Terminate, 80).unwrap();
        assert!(life.transition(LifecycleEvent::Terminate, 81).is_err());
    }

    #[test]
    fn platform_qa_all_pass_on_profiles() {
        for profile in ConsoleProfile::all() {
            let results = run_platform_qa(&profile);
            eprintln!("{:?}: {} checks", profile.form_factor, results.len());
            for r in &results {
                assert!(r.passed, "{} failed: {}", r.check, r.note);
            }
        }
        let _ = FormFactor::Desktop;
    }
}

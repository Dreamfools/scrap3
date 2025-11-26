use serde::{Deserialize, Serialize};
use smallvec::SmallVec;
use utils::progress::Progress;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimationData {
    /// Unique instance ID of this animation
    id: AnimationId,

    /// Total duration of the animation in seconds
    pub duration: f32,
    /// Current progress of the animation from 0.0 to 1.0
    pub progress: Progress,
    /// Tags associated with this animation
    pub tags: SmallVec<[AnimationTag; 4]>,
    /// Unique tags associated with this animation. Multiple animations with
    /// the same unique tag cannot play simultaneously
    pub unique_tags: SmallVec<[AnimationTag; 4]>,

    /// Persisted animations become suspended when conflicting animations play,
    /// and get resumed when conflicts are gone
    pub persisted: bool,

    /// Whether the animation should loop upon completion instead of being removed
    pub looping: bool,
}

impl AnimationData {
    pub fn new(id: AnimationId, duration: f32) -> Self {
        Self {
            id,
            duration,
            progress: Progress::default(),
            tags: SmallVec::new(),
            unique_tags: SmallVec::new(),
            persisted: false,
            looping: false,
        }
    }

    pub fn id(&self) -> AnimationId {
        self.id
    }

    /// Returns true if this animation conflicts with another animation
    pub fn conflicts_with(&self, other: &Self) -> bool {
        for tag in &self.unique_tags {
            if other.unique_tags.contains(tag) {
                return true;
            }
        }
        false
    }

    /// Returns the remaining time in seconds until the animation completes
    pub fn remaining_time(&self) -> f32 {
        self.duration * (1.0 - self.progress.get_linear())
    }
}

static ANIMATION_ID_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

#[derive(Debug, Clone)]
pub enum AnimationStart {
    Immediate,
    AfterDelay(f32),
    AfterAnimation(AnimationId),
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum AnimationTag {
    Movement,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum AnimationState {
    Playing,
    Suspended,
    Pending,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct AnimationId(pub u64);

impl AnimationId {
    pub(super) fn next() -> Self {
        let id = ANIMATION_ID_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        AnimationId(id)
    }
}

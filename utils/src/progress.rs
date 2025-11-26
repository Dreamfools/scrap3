use serde::{Deserialize, Serialize};

#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
pub struct Progress {
    value: f32,
    pub easing: Easing,
}

impl Progress {
    #[must_use] 
    pub fn new(easing: Easing) -> Self {
        Self { value: 0.0, easing }
    }
    /// Progresses the progress by delta time over the given duration
    ///
    /// Delta time can be negative to reverse progress
    pub fn elapsed(&mut self, duration: f32, delta: f32) {
        self.value = (self.value + delta / duration).clamp(0.0, 1.0);
    }

    /// Sets the progress to a specific value between 0.0 and 1.0
    pub fn set(&mut self, value: f32) {
        self.value = value.clamp(0.0, 1.0);
    }

    /// Resets the progress to 0.0
    pub fn reset(&mut self) {
        self.value = 0.0;
    }

    /// Returns true if the progress is complete (value >= 1.0)
    #[must_use]
    pub fn done(&self) -> bool {
        self.value >= 1.0
    }

    /// Returns the current progress value, adjusted by the easing function
    ///
    /// Easing function can result in values outside the range [0.0, 1.0]
    #[must_use]
    pub fn get(&self) -> f32 {
        self.easing.apply(self.value)
    }

    /// Returns the current linear progress value without easing
    #[must_use]
    pub fn get_linear(&self) -> f32 {
        self.value
    }
}

impl Default for Progress {
    fn default() -> Self {
        Self::new(Easing::Linear)
    }
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
pub enum Easing {
    Linear,
    EaseInQuad,
    EaseOutQuad,
    EaseInOutQuad,
}

impl Easing {
    #[must_use] 
    pub fn apply(&self, t: f32) -> f32 {
        match self {
            Easing::Linear => t,
            Easing::EaseInQuad => t * t,
            Easing::EaseOutQuad => 1.0 - (1.0 - t) * (1.0 - t),
            Easing::EaseInOutQuad => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    let s = -2.0 * t + 2.0;
                    1.0 - s * s / 2.0
                }
            }
        }
    }
}

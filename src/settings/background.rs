//! A per-pane background override that remembers its color while switched off

use serde::{Deserialize, Serialize};

/// Custom background for one pane: `color` survives toggling `enabled` off
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(from = "PaneBackgroundRepr")]
pub struct PaneBackground {
    pub enabled: bool,
    pub color: Option<String>,
}

/// Accepts the current table form and the older bare-string form (`editor_background = "#..."`)
#[derive(Deserialize)]
#[serde(untagged)]
enum PaneBackgroundRepr {
    Current {
        #[serde(default)]
        enabled: bool,
        #[serde(default)]
        color: Option<String>,
    },
    Legacy(Option<String>),
}

impl From<PaneBackgroundRepr> for PaneBackground {
    fn from(repr: PaneBackgroundRepr) -> Self {
        match repr {
            PaneBackgroundRepr::Current { enabled, color } => Self { enabled, color },
            PaneBackgroundRepr::Legacy(Some(color)) => Self::on(color),
            PaneBackgroundRepr::Legacy(None) => Self::default(),
        }
    }
}

impl PaneBackground {
    /// Enabled, with the given color
    #[must_use]
    pub fn on(color: impl Into<String>) -> Self {
        Self {
            enabled: true,
            color: Some(color.into()),
        }
    }

    /// The color to apply, or `None` when the override is off
    #[must_use]
    pub fn active_color(&self) -> Option<&str> {
        if self.enabled {
            self.color.as_deref()
        } else {
            None
        }
    }

    /// Switch the override on or off without discarding the remembered color
    pub fn set_enabled(&mut self, on: bool, default: &str) {
        self.enabled = on;
        if on && self.color.is_none() {
            self.color = Some(default.to_owned());
        }
    }

    /// Remember a new color; ignored while the override is off
    pub fn set_color(&mut self, css: String) {
        if self.enabled {
            self.color = Some(css);
        }
    }
}

#[cfg(test)]
mod tests;

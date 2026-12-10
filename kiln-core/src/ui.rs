//! Saved in-game screens. GPU handles and transient interaction stay outside Project.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

/// Shared with the existing sprite renderer's per-batch capacity.
pub const MAX_UI_QUADS: usize = 16_384;

/// Responsive authoring canvas and reusable named screens.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiDocument {
    pub reference_size: [f32; 2],
    pub initial_screen: String,
    pub pause_screen: String,
    pub scene_screens: BTreeMap<String, String>,
    pub screens: BTreeMap<String, UiScreen>,
    pub fonts: BTreeMap<String, UiFont>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub images: BTreeMap<String, UiImage>,
}
impl Default for UiDocument {
    fn default() -> Self {
        Self {
            reference_size: [640.0, 360.0],
            initial_screen: String::new(),
            pause_screen: String::new(),
            scene_screens: BTreeMap::new(),
            screens: BTreeMap::new(),
            fonts: BTreeMap::new(),
            images: BTreeMap::new(),
        }
    }
}

/// Font resource plus extra dynamic-text characters to bake alongside ASCII and authored text.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UiFont {
    pub path: String,
    #[serde(default)]
    pub extra_chars: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiScreen {
    pub name: String,
    pub pause_game: bool,
    pub modal: bool,
    pub allow_cancel: bool,
    pub default_focus: String,
    pub widgets: Vec<UiWidget>,
}
impl Default for UiScreen {
    fn default() -> Self {
        Self {
            name: "Screen".into(),
            pause_game: true,
            modal: true,
            allow_cancel: true,
            default_focus: String::new(),
            widgets: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiKind {
    Panel,
    Label,
    #[default]
    Button,
    Slider,
    Toggle,
    Dropdown,
    Progress,
    Image,
    List,
    Scroll,
}

impl UiKind {
    /// Widgets participating in focus, navigation and pointer interaction.
    pub fn interactive(self) -> bool {
        matches!(
            self,
            Self::Button | Self::Slider | Self::Toggle | Self::Dropdown | Self::List | Self::Scroll
        )
    }
}

/// Authored numeric control; input snaps to steps anchored at minimum.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiSlider {
    pub minimum: f64,
    pub maximum: f64,
    pub step: f64,
    pub value: f64,
}
impl Default for UiSlider {
    fn default() -> Self {
        Self {
            minimum: 0.0,
            maximum: 1.0,
            step: 0.1,
            value: 0.0,
        }
    }
}
impl UiSlider {
    fn is_default(&self) -> bool {
        self == &Self::default()
    }
    /// Validate bounded finite parameters before authoring/runtime publication.
    pub fn validate(&self) -> Result<(), String> {
        if [self.minimum, self.maximum, self.value]
            .iter()
            .any(|v| !v.is_finite() || v.abs() > 1_000_000.0)
            || !self.step.is_finite()
            || !(0.000001..=1_000_000.0).contains(&self.step)
            || self.minimum >= self.maximum
            || !(self.minimum..=self.maximum).contains(&self.value)
        {
            return Err("Slider requires finite ordered bounds, an in-range value and positive bounded step".into());
        }
        Ok(())
    }
    /// Quantize an input while preserving both range endpoints.
    pub fn snap(&self, value: f64) -> f64 {
        if value <= self.minimum {
            return self.minimum;
        }
        if value >= self.maximum {
            return self.maximum;
        }
        (self.minimum + ((value - self.minimum) / self.step).round() * self.step)
            .clamp(self.minimum, self.maximum)
    }
    /// Adjacent step of a validated range, including a partial final endpoint.
    pub fn stepped(&self, forward: bool) -> f64 {
        let ratio = (self.value - self.minimum) / self.step;
        let nearest = ratio.round();
        let aligned = if (ratio - nearest).abs() <= (ratio.abs() * f64::EPSILON * 4.0).max(1e-9) {
            nearest
        } else {
            ratio
        };
        let step = if forward {
            aligned.floor() + 1.0
        } else {
            aligned.ceil() - 1.0
        };
        (self.minimum + step * self.step).clamp(self.minimum, self.maximum)
    }
}

/// Bounded stable-ID choice displayed in an authored dropdown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiOption {
    pub id: String,
    pub text: String,
    #[serde(default = "enabled_option")]
    pub enabled: bool,
}
fn enabled_option() -> bool {
    true
}
/// Bounded popup choices; empty selection/options support empty inventories.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiDropdown {
    pub options: Vec<UiOption>,
    pub selected: String,
}
impl UiDropdown {
    fn is_default(&self) -> bool {
        self == &Self::default()
    }
    /// Validate IDs, labels, resource bounds and stable selected reference.
    pub fn validate(&self) -> Result<(), String> {
        if self.options.len() > 8 {
            return Err("Dropdown supports at most eight options".into());
        }
        self.validate_choices()
    }
    fn validate_choices(&self) -> Result<(), String> {
        let mut ids = HashSet::new();
        for option in &self.options {
            if option.id.is_empty()
                || option.id.len() > 128
                || option.id.chars().any(char::is_control)
                || !ids.insert(&option.id)
                || option.text.chars().count() > 256
            {
                return Err("Dropdown option ID/label is invalid or duplicated".into());
            }
        }
        if !self.selected.is_empty() && !ids.contains(&self.selected) {
            return Err("Dropdown selected ID is missing".into());
        }
        Ok(())
    }
}
/// A bounded vertical choice container with an independent visible window.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiList {
    pub choices: UiDropdown,
    pub visible_rows: usize,
    pub first_visible: usize,
}
impl Default for UiList {
    fn default() -> Self {
        Self {
            choices: UiDropdown::default(),
            visible_rows: 4,
            first_visible: 0,
        }
    }
}
impl UiList {
    fn is_default(&self) -> bool {
        self == &Self::default()
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.choices.options.len() > 256 || !(1..=12).contains(&self.visible_rows) {
            return Err("List supports at most 256 choices and 1..12 visible rows".into());
        }
        self.choices.validate_choices()?;
        if self.first_visible > self.maximum_first() {
            return Err("List first visible row is out of range".into());
        }
        Ok(())
    }
    pub fn maximum_first(&self) -> usize {
        self.choices.options.len().saturating_sub(self.visible_rows)
    }
    /// Reveal a selected stable ID; scrolling alone never changes the selection.
    pub fn reveal_selection(&mut self) {
        if let Some(index) = self
            .choices
            .options
            .iter()
            .position(|o| o.id == self.choices.selected)
        {
            if index < self.first_visible {
                self.first_visible = index;
            } else if index >= self.first_visible.saturating_add(self.visible_rows) {
                self.first_visible = index + 1 - self.visible_rows;
            }
        }
        self.first_visible = self.first_visible.min(self.maximum_first());
    }
    /// Budget the worst visible text window, including all disabled choices.
    pub fn visible_text_cost(&self) -> usize {
        self.choices
            .options
            .windows(
                self.visible_rows
                    .max(1)
                    .min(self.choices.options.len().max(1)),
            )
            .map(|rows| rows.iter().map(|o| o.text.chars().count()).sum())
            .max()
            .unwrap_or(0)
    }
}
/// A vertical viewport for ordinary child widgets; offset is a 0..1 fraction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiScroll {
    pub content_height: f32,
    pub offset: f64,
}
impl Default for UiScroll {
    fn default() -> Self {
        Self {
            content_height: 480.0,
            offset: 0.0,
        }
    }
}
impl UiScroll {
    fn is_default(&self) -> bool {
        self == &Self::default()
    }
    pub fn validate(&self) -> Result<(), String> {
        if !self.content_height.is_finite()
            || !(0.0..=1_000_000.0).contains(&self.content_height)
            || !self.offset.is_finite()
            || !(0.0..=1.0).contains(&self.offset)
        {
            return Err("Scroll requires content height 0..1000000 and finite offset 0..1".into());
        }
        Ok(())
    }
    pub fn maximum(&self, viewport_height: f32) -> f32 {
        (self.content_height - viewport_height).max(0.0)
    }
    pub fn pixels(&self, viewport_height: f32) -> f32 {
        (self.offset * f64::from(self.maximum(viewport_height))) as f32
    }
}
/// Decorative unsnapped numeric progress value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiProgress {
    pub minimum: f64,
    pub maximum: f64,
    pub value: f64,
}
impl Default for UiProgress {
    fn default() -> Self {
        Self {
            minimum: 0.0,
            maximum: 1.0,
            value: 0.0,
        }
    }
}
impl UiProgress {
    fn is_default(&self) -> bool {
        self == &Self::default()
    }
    /// Refuse nonfinite/unordered ranges and values outside bounded endpoints.
    pub fn validate(&self) -> Result<(), String> {
        if [self.minimum, self.maximum, self.value]
            .iter()
            .any(|v| !v.is_finite() || v.abs() > 1_000_000.0)
            || self.minimum >= self.maximum
            || !(self.minimum..=self.maximum).contains(&self.value)
        {
            return Err("Progress requires finite ordered bounds and an in-range value".into());
        }
        Ok(())
    }
}

/// Named PNG resource; multiple names may select regions of one file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiImage {
    pub path: String,
    pub uv: [f32; 4],
}
impl Default for UiImage {
    fn default() -> Self {
        Self {
            path: String::new(),
            uv: [0.0, 0.0, 1.0, 1.0],
        }
    }
}
impl UiImage {
    /// Require exported project-relative paths and finite nonempty normalized UVs.
    pub fn validate(&self) -> Result<(), String> {
        if self.path.is_empty()
            || self.path.len() > 1024
            || self.path.contains(['\\', ':'])
            || self.path.chars().any(char::is_control)
            || self
                .path
                .split('/')
                .any(|p| p.is_empty() || p.starts_with('.'))
        {
            return Err("UI image requires a normal exported project-relative path".into());
        }
        if self
            .uv
            .iter()
            .any(|v| !v.is_finite() || !(0.0..=1.0).contains(v))
            || self.uv[0] >= self.uv[2]
            || self.uv[1] >= self.uv[3]
        {
            return Err("UI image UV rectangle must be finite, normalized and nonempty".into());
        }
        Ok(())
    }
}
/// Fit the cropped source region to the widget while preserving UV clipping.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiImageFit {
    #[default]
    Contain,
    Cover,
    Stretch,
}
impl UiImageFit {
    fn is_default(&self) -> bool {
        *self == Self::Contain
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiAction {
    #[default]
    Event,
    ShowScreen(String),
    Back,
    Close,
}

/// Anchor and pivot are normalized; stretched size is an addition to parent size.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiLayout {
    pub anchor: [f32; 2],
    pub pivot: [f32; 2],
    pub offset: [f32; 2],
    pub size: [f32; 2],
    pub stretch: [bool; 2],
}
impl Default for UiLayout {
    fn default() -> Self {
        Self {
            anchor: [0.0; 2],
            pivot: [0.0; 2],
            offset: [20.0; 2],
            size: [160.0, 36.0],
            stretch: [false; 2],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiWidget {
    pub id: String,
    /// Empty means screen root. Children are clipped by all ancestors.
    pub parent: String,
    pub kind: UiKind,
    #[serde(skip_serializing_if = "UiSlider::is_default")]
    pub slider: UiSlider,
    pub checked: bool,
    #[serde(skip_serializing_if = "UiList::is_default")]
    pub list: UiList,
    #[serde(skip_serializing_if = "UiScroll::is_default")]
    pub scroll: UiScroll,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub image: String,
    #[serde(default, skip_serializing_if = "UiImageFit::is_default")]
    pub image_fit: UiImageFit,
    #[serde(skip_serializing_if = "UiDropdown::is_default")]
    pub dropdown: UiDropdown,
    #[serde(skip_serializing_if = "UiProgress::is_default")]
    pub progress: UiProgress,
    pub layout: UiLayout,
    pub visible: bool,
    pub enabled: bool,
    /// Panels may block buttons behind them. Decorative labels do not block.
    pub blocks_pointer: bool,
    pub text: String,
    /// Empty selects the built-in 5x7 bitmap font.
    pub font: String,
    pub font_size: f32,
    /// Normalized alignment within the widget bounds.
    pub text_align: [f32; 2],
    pub color: [f32; 4],
    pub text_color: [f32; 4],
    pub focus_color: [f32; 4],
    pub event: String,
    pub action: UiAction,
    /// Optional stable target IDs, keyed by up/down/left/right/next/previous.
    pub navigation: BTreeMap<String, String>,
}
impl Default for UiWidget {
    fn default() -> Self {
        Self {
            id: String::new(),
            parent: String::new(),
            kind: UiKind::Button,
            slider: UiSlider::default(),
            checked: false,
            list: UiList::default(),
            scroll: UiScroll::default(),
            image: String::new(),
            image_fit: UiImageFit::Contain,
            dropdown: UiDropdown::default(),
            progress: UiProgress::default(),
            layout: UiLayout::default(),
            visible: true,
            enabled: true,
            blocks_pointer: true,
            text: "Button".into(),
            font: String::new(),
            font_size: 18.0,
            text_align: [0.5; 2],
            color: [0.12, 0.18, 0.28, 1.0],
            text_color: [1.0; 4],
            focus_color: [0.25, 0.5, 0.85, 1.0],
            event: String::new(),
            action: UiAction::Event,
            navigation: BTreeMap::new(),
        }
    }
}

impl UiDocument {
    /// Reject broken references and unbounded/invalid layout before gameplay starts.
    pub fn validate(&self) -> Result<(), String> {
        if self
            .reference_size
            .iter()
            .any(|v| !v.is_finite() || *v < 1.0 || *v > 16384.0)
        {
            return Err("UI reference size must be within 1..16384".into());
        }
        if self.screens.len() > 128 || self.fonts.len() > 16 {
            return Err("UI screen/font limit exceeded".into());
        }
        if self.images.len() > 64 {
            return Err("UI supports at most 64 named images".into());
        }
        for (id, image) in &self.images {
            if id.is_empty() || id.len() > 128 || id.chars().any(char::is_control) {
                return Err("Invalid UI image ID".into());
            }
            image
                .validate()
                .map_err(|e| format!("UI image '{id}': {e}"))?;
        }
        for name in [&self.initial_screen, &self.pause_screen]
            .into_iter()
            .chain(self.scene_screens.values())
        {
            if !name.is_empty() && !self.screens.contains_key(name) {
                return Err(format!("Missing UI screen '{name}'"));
            }
        }
        for (id, screen) in &self.screens {
            if id.is_empty() || screen.widgets.len() > 1024 {
                return Err("UI screen ID or widget limit is invalid".into());
            }
            let ids: HashSet<_> = screen.widgets.iter().map(|w| w.id.as_str()).collect();
            if ids.len() != screen.widgets.len() || ids.contains("") {
                return Err(format!("Duplicate/empty widget ID in '{id}'"));
            }
            if !screen.default_focus.is_empty()
                && !screen
                    .widgets
                    .iter()
                    .any(|w| w.id == screen.default_focus && w.kind.interactive())
            {
                return Err(format!("Invalid default focus in '{id}'"));
            }
            // Bitmap glyphs use at most 3 runs in each of 7 rows; atlas fonts
            // use one quad per glyph. Include hidden widgets because scripts can show them.
            let cost: usize = screen
                .widgets
                .iter()
                .map(|w| {
                    (match w.kind {
                        UiKind::Slider => 3,
                        UiKind::Toggle | UiKind::Progress => 2,
                        UiKind::Dropdown => 3 + w.dropdown.options.len(),
                        UiKind::Image => 4,
                        UiKind::Scroll => 3,
                        UiKind::List => 3 + w.list.visible_rows.min(12),
                        UiKind::Label => 0,
                        _ => 1,
                    }) + if matches!(w.kind, UiKind::Panel | UiKind::Scroll) {
                        0
                    } else {
                        let choices = if w.kind == UiKind::List {
                            w.list.visible_text_cost()
                        } else if w.kind == UiKind::Dropdown {
                            let lengths: Vec<_> = w
                                .dropdown
                                .options
                                .iter()
                                .map(|o| o.text.chars().count())
                                .collect();
                            lengths.iter().sum::<usize>()
                                + lengths.iter().max().copied().unwrap_or(0)
                                + 1
                        } else {
                            0
                        };
                        (w.text.chars().count() + choices) * if w.font.is_empty() { 21 } else { 1 }
                    }
                })
                .sum();
            if cost > MAX_UI_QUADS {
                return Err(format!(
                    "UI screen '{id}' exceeds the quad budget; use an atlas font or fewer widgets"
                ));
            }
            for widget in &screen.widgets {
                self.validate_widget(id, screen, widget)?;
            }
        }
        Ok(())
    }

    fn validate_widget(
        &self,
        screen_id: &str,
        screen: &UiScreen,
        w: &UiWidget,
    ) -> Result<(), String> {
        let bad = || format!("Invalid UI widget '{}' in '{screen_id}'", w.id);
        if !w.image.is_empty() && !self.images.contains_key(&w.image) {
            return Err(format!("Missing UI image '{}' on '{}'", w.image, w.id));
        }
        w.scroll
            .validate()
            .map_err(|error| format!("{}: {error}", bad()))?;
        w.list
            .validate()
            .map_err(|error| format!("{}: {error}", bad()))?;
        w.slider
            .validate()
            .map_err(|error| format!("{}: {error}", bad()))?;
        w.progress
            .validate()
            .map_err(|e| format!("{}: {e}", bad()))?;
        w.dropdown
            .validate()
            .map_err(|e| format!("{}: {e}", bad()))?;
        if matches!(
            w.kind,
            UiKind::Slider
                | UiKind::Toggle
                | UiKind::Dropdown
                | UiKind::Progress
                | UiKind::Image
                | UiKind::List
                | UiKind::Scroll
        ) && w.action != UiAction::Event
        {
            return Err("Value controls use events; screen actions require buttons".into());
        }
        if w.text.chars().count() > 4096
            || !w.font_size.is_finite()
            || !(1.0..=256.0).contains(&w.font_size)
        {
            return Err(bad());
        }
        if !w.font.is_empty() && !self.fonts.contains_key(&w.font) {
            return Err(format!("Missing UI font '{}'", w.font));
        }
        for value in w
            .layout
            .anchor
            .iter()
            .chain(&w.layout.pivot)
            .chain(&w.text_align)
        {
            if !value.is_finite() || !(0.0..=1.0).contains(value) {
                return Err(bad());
            }
        }
        for axis in 0..2 {
            if !w.layout.stretch[axis] && w.layout.size[axis] <= 0.0 {
                return Err(bad());
            }
        }
        for value in w.layout.offset.iter().chain(&w.layout.size) {
            if !value.is_finite() || value.abs() > 32768.0 {
                return Err(bad());
            }
        }
        for color in [&w.color, &w.text_color, &w.focus_color] {
            if color
                .iter()
                .any(|v| !v.is_finite() || !(0.0..=1.0).contains(v))
            {
                return Err(bad());
            }
        }
        if let UiAction::ShowScreen(target) = &w.action {
            if !self.screens.contains_key(target) {
                return Err(format!("Missing UI action screen '{target}'"));
            }
        }
        for (direction, target) in &w.navigation {
            if !["up", "down", "left", "right", "next", "previous"].contains(&direction.as_str())
                || !screen
                    .widgets
                    .iter()
                    .any(|w| w.id == *target && w.kind.interactive())
            {
                return Err(format!("Invalid navigation on '{}'", w.id));
            }
        }
        let mut parent = w.parent.as_str();
        let mut seen = HashSet::from([w.id.as_str()]);
        while !parent.is_empty() {
            if !seen.insert(parent) || seen.len() > 32 {
                return Err(format!("Cyclic/deep UI parent on '{}'", w.id));
            }
            parent = &screen
                .widgets
                .iter()
                .find(|w| w.id == parent)
                .ok_or_else(|| format!("Missing UI parent '{parent}'"))?
                .parent;
        }
        Ok(())
    }
}

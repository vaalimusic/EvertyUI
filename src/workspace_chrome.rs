//! Universal `WorkspaceTitleBar` and `WorkspaceTabBar` components for EvertyUI.
//!
//! Platform layout is parameterized by `WorkspacePlatform` (data, not `#[cfg]`)
//! so the shared toolkit stays 100% platform-agnostic and testable everywhere.

use crate::materials::SurfaceMaterial;
use crate::{
    Color, DesignTokens, LogicalPoint, LogicalRect, LogicalSize, PaintBuilder, PaintLayer,
};

pub const WORKSPACE_TITLEBAR_HEIGHT: f64 = 46.0;
pub const WORKSPACE_TAB_HEIGHT: f64 = 36.0;
pub const WORKSPACE_TAB_PREFERRED_WIDTH: f64 = 188.0;
pub const WORKSPACE_TAB_MIN_WIDTH: f64 = 80.0;
pub const WORKSPACE_TAB_HOME_WIDTH: f64 = 112.0;
pub const WORKSPACE_TAB_GAP: f64 = 5.0;
pub const WORKSPACE_TAB_CLOSE_HIT_SIZE: f64 = 24.0;
pub const MACOS_TRAFFIC_LIGHT_INSET: f64 = 78.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkspacePlatform {
    Windows,
    MacOs,
    Linux,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WorkspaceTabId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WorkspaceTabKind {
    Home,
    RemoteDesktop,
    AddressBook,
    VirtualMachines,
    VirtualMachineSession,
    GameMode,
    Settings,
    NewConnection,
    Custom(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionIndicator {
    Connected,
    Connecting,
    Disconnected,
    Error,
}

impl SessionIndicator {
    pub fn color(self, tokens: &DesignTokens) -> Color {
        match self {
            Self::Connected => tokens.success,
            Self::Connecting => tokens.warning,
            Self::Disconnected => tokens.text_muted,
            Self::Error => tokens.error,
        }
    }

    /// Accessible non-color text label for tooltips and screen readers.
    pub fn label_ru(self) -> &'static str {
        match self {
            Self::Connected => "Подключено",
            Self::Connecting => "Подключение…",
            Self::Disconnected => "Отключено",
            Self::Error => "Ошибка подключения",
        }
    }

    pub fn label_en(self) -> &'static str {
        match self {
            Self::Connected => "Connected",
            Self::Connecting => "Connecting…",
            Self::Disconnected => "Disconnected",
            Self::Error => "Connection error",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceTabSpec {
    pub id: WorkspaceTabId,
    pub kind: WorkspaceTabKind,
    pub title: String,
    pub pinned: bool,
    pub closable: bool,
    pub indicator: Option<SessionIndicator>,
    pub tooltip: Option<String>,
}

impl WorkspaceTabSpec {
    pub fn home(title: impl Into<String>) -> Self {
        Self {
            id: WorkspaceTabId(0),
            kind: WorkspaceTabKind::Home,
            title: title.into(),
            pinned: true,
            closable: false,
            indicator: None,
            tooltip: None,
        }
    }

    pub fn is_home(&self) -> bool {
        self.kind == WorkspaceTabKind::Home || self.pinned
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComputedTabRect {
    pub id: WorkspaceTabId,
    pub index: usize,
    pub rect: LogicalRect,
    pub close_rect: Option<LogicalRect>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TabBarLayout {
    pub visible_tabs: Vec<ComputedTabRect>,
    pub overflow_count: usize,
    pub overflow_button_rect: Option<LogicalRect>,
    pub plus_button_rect: LogicalRect,
    pub used_width: f64,
}

/// Pure single-row tab strip layout engine.
/// Never wraps tabs onto a second row: shrinks smoothly from preferred width
/// to minimum width, then overflows while keeping the pinned Home tab and
/// active tab visible.
#[derive(Clone, Debug)]
pub struct WorkspaceTabBar {
    pub tab_height: f64,
    pub preferred_width: f64,
    pub min_width: f64,
    pub home_width: f64,
    pub gap: f64,
}

impl Default for WorkspaceTabBar {
    fn default() -> Self {
        Self {
            tab_height: WORKSPACE_TAB_HEIGHT,
            preferred_width: WORKSPACE_TAB_PREFERRED_WIDTH,
            min_width: WORKSPACE_TAB_MIN_WIDTH,
            home_width: WORKSPACE_TAB_HOME_WIDTH,
            gap: WORKSPACE_TAB_GAP,
        }
    }
}

impl WorkspaceTabBar {
    pub fn layout(
        &self,
        bounds: LogicalRect,
        tabs: &[WorkspaceTabSpec],
        active_id: WorkspaceTabId,
        scroll_offset: usize,
    ) -> TabBarLayout {
        let plus_size = 30.0;
        let overflow_btn_w = 28.0;
        let tab_y = bounds.top() + (bounds.size.height.0 - self.tab_height).max(0.0);

        if tabs.is_empty() {
            let plus = LogicalRect::from_xywh(
                bounds.left(),
                bounds.top() + (bounds.size.height.0 - plus_size) * 0.5,
                plus_size,
                plus_size,
            );
            return TabBarLayout {
                visible_tabs: Vec::new(),
                overflow_count: 0,
                overflow_button_rect: None,
                plus_button_rect: plus,
                used_width: plus_size,
            };
        }

        let pinned_count = tabs.iter().take_while(|t| t.pinned).count();
        let unpinned = &tabs[pinned_count..];
        let pinned_width = pinned_count as f64 * (self.home_width + self.gap);

        let available_for_unpinned =
            (bounds.size.width.0 - pinned_width - plus_size - self.gap).max(0.0);

        let mut visible_indices: Vec<usize> = (0..pinned_count).collect();
        let mut overflow_count = 0usize;
        let mut unpinned_width = self.preferred_width;
        let mut active_width = self.preferred_width;

        if !unpinned.is_empty() {
            let count = unpinned.len() as f64;
            let total_gaps = (unpinned.len().saturating_sub(1)) as f64 * self.gap;
            let width_if_all = ((available_for_unpinned - total_gaps) / count).floor();

            if width_if_all >= self.min_width {
                unpinned_width = width_if_all.min(self.preferred_width);
                active_width = unpinned_width;
                visible_indices.extend(pinned_count..tabs.len());
            } else {
                // Overflow mode: reserve space for overflow trigger button and guarantee active tab visibility.
                let avail_with_overflow =
                    (available_for_unpinned - overflow_btn_w - self.gap).max(0.0);
                let max_visible =
                    ((avail_with_overflow + self.gap) / (self.min_width + self.gap)).floor()
                        as usize;
                let max_visible = max_visible.max(1).min(unpinned.len());
                unpinned_width = self.min_width;

                let active_unpinned_pos = tabs[pinned_count..]
                    .iter()
                    .position(|t| t.id == active_id);

                let mut start = scroll_offset.min(unpinned.len().saturating_sub(max_visible));
                if let Some(pos) = active_unpinned_pos {
                    if pos < start {
                        start = pos;
                    } else if pos >= start + max_visible {
                        start = pos + 1 - max_visible;
                    }
                }
                let end = (start + max_visible).min(unpinned.len());
                let width_used = max_visible as f64 * self.min_width
                    + max_visible.saturating_sub(1) as f64 * self.gap;
                let spare_width = (avail_with_overflow - width_used).max(0.0);
                active_width = self.min_width
                    + spare_width.min((self.preferred_width - self.min_width).max(0.0));
                for i in start..end {
                    visible_indices.push(pinned_count + i);
                }
                overflow_count = unpinned.len().saturating_sub(end - start);
            }
        }

        let mut x = bounds.left();
        let mut visible_tabs = Vec::with_capacity(visible_indices.len());
        for idx in visible_indices {
            let tab = &tabs[idx];
            let w = if tab.pinned {
                self.home_width
            } else if tab.id == active_id {
                active_width
            } else {
                unpinned_width
            };
            let rect = LogicalRect::from_xywh(x, tab_y, w, self.tab_height);
            let close_rect = if tab.closable && !tab.pinned {
                let cx = rect.right() - WORKSPACE_TAB_CLOSE_HIT_SIZE - 4.0;
                let cy = rect.top() + (rect.size.height.0 - WORKSPACE_TAB_CLOSE_HIT_SIZE) * 0.5;
                Some(LogicalRect::from_xywh(
                    cx,
                    cy,
                    WORKSPACE_TAB_CLOSE_HIT_SIZE,
                    WORKSPACE_TAB_CLOSE_HIT_SIZE,
                ))
            } else {
                None
            };
            visible_tabs.push(ComputedTabRect {
                id: tab.id,
                index: idx,
                rect,
                close_rect,
            });
            x += w + self.gap;
        }

        let overflow_button_rect = if overflow_count > 0 {
            let r = LogicalRect::from_xywh(
                x,
                bounds.top() + (bounds.size.height.0 - plus_size) * 0.5,
                overflow_btn_w,
                plus_size,
            );
            x += overflow_btn_w + self.gap;
            Some(r)
        } else {
            None
        };

        let plus_button_rect = LogicalRect::from_xywh(
            x,
            bounds.top() + (bounds.size.height.0 - plus_size) * 0.5,
            plus_size,
            plus_size,
        );
        x += plus_size;

        TabBarLayout {
            visible_tabs,
            overflow_count,
            overflow_button_rect,
            plus_button_rect,
            used_width: (x - bounds.left()).max(0.0),
        }
    }

    /// Reorder a tab by moving `from_index` to `to_index`, respecting pinned tabs.
    /// Returns `true` if the tab order changed.
    pub fn reorder_tabs(
        tabs: &mut Vec<WorkspaceTabSpec>,
        from_index: usize,
        to_index: usize,
    ) -> bool {
        let pinned_count = tabs.iter().take_while(|t| t.pinned).count();
        if from_index < pinned_count
            || to_index < pinned_count
            || from_index >= tabs.len()
            || to_index >= tabs.len()
            || from_index == to_index
        {
            return false;
        }
        let item = tabs.remove(from_index);
        tabs.insert(to_index, item);
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleBarDragOutcome {
    None,
    StartDrag,
    DoubleClick,
}

/// Non-focusable native drag-region tracker for `WorkspaceTitleBar`.
/// Never enters keyboard focus, hover, or pressed visual states; classifies
/// primary pointer presses into `StartDrag` or `DoubleClick`.
#[derive(Clone, Debug, Default)]
pub struct TitleBarDragTracker {
    origin: Option<std::time::Instant>,
    clicks: crate::ClickTracker,
}

impl TitleBarDragTracker {
    pub fn on_primary_press(
        &mut self,
        point: LogicalPoint,
        at: std::time::Instant,
    ) -> TitleBarDragOutcome {
        let origin = *self.origin.get_or_insert(at);
        let elapsed = at.saturating_duration_since(origin);
        let count = self
            .clicks
            .register(elapsed, point, crate::MouseButton::Primary);
        if count >= 2 {
            self.clicks.reset();
            TitleBarDragOutcome::DoubleClick
        } else {
            TitleBarDragOutcome::StartDrag
        }
    }

    pub fn reset(&mut self) {
        self.clicks.reset();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleBarAction {
    MainMenu,
    Search,
    Notifications,
    Settings,
    Minimize,
    MaximizeRestore,
    Close,
    NewTab,
    OverflowTabs,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TitleBarLayout {
    pub bounds: LogicalRect,
    pub brand_menu_rect: LogicalRect,
    pub tab_strip_bounds: LogicalRect,
    pub tabs: TabBarLayout,
    pub drag_region: LogicalRect,
    pub search_rect: LogicalRect,
    pub notifications_rect: LogicalRect,
    pub settings_rect: LogicalRect,
    pub minimize_rect: Option<LogicalRect>,
    pub maximize_rect: Option<LogicalRect>,
    pub close_rect: Option<LogicalRect>,
}

impl TitleBarLayout {
    /// Returns `true` if `point` lies in the free draggable titlebar region
    /// (never overlapping brand menu, tabs, global actions, or window controls).
    pub fn is_in_drag_region(&self, point: LogicalPoint) -> bool {
        self.drag_region.contains(point)
    }
}

#[derive(Clone, Debug)]
pub struct WorkspaceTitleBar {
    pub platform: WorkspacePlatform,
    pub height: f64,
    /// On Linux, if the compositor cannot support client-side decorations cleanly,
    /// fall back to native OS window decorations and omit custom window buttons.
    pub use_system_decorations: bool,
    pub tab_bar: WorkspaceTabBar,
}

impl WorkspaceTitleBar {
    pub fn new(platform: WorkspacePlatform) -> Self {
        Self {
            platform,
            height: WORKSPACE_TITLEBAR_HEIGHT,
            use_system_decorations: false,
            tab_bar: WorkspaceTabBar::default(),
        }
    }

    pub fn layout(
        &self,
        window_size: LogicalSize,
        tabs: &[WorkspaceTabSpec],
        active_id: WorkspaceTabId,
        scroll_offset: usize,
    ) -> TitleBarLayout {
        self.layout_with_brand_width(window_size, tabs, active_id, scroll_offset, 172.0)
    }

    /// Computes the full chrome with the actual wordmark width selected by the
    /// caller, so narrow windows reclaim brand space before tabs reach minimum.
    pub fn layout_with_brand_width(
        &self,
        window_size: LogicalSize,
        tabs: &[WorkspaceTabSpec],
        active_id: WorkspaceTabId,
        scroll_offset: usize,
        brand_width: f64,
    ) -> TitleBarLayout {
        let bounds = LogicalRect::from_xywh(0.0, 0.0, window_size.width.0, self.height);
        let btn_size = 32.0;
        let btn_y = (self.height - btn_size) * 0.5;
        let win_btn_w = 46.0;

        let show_custom_win_controls = match self.platform {
            WorkspacePlatform::MacOs => false, // Always preserve native macOS traffic lights
            WorkspacePlatform::Windows => !self.use_system_decorations,
            WorkspacePlatform::Linux => !self.use_system_decorations,
        };

        // Right-side layout (from right edge inward):
        // [Minimize][Maximize][Close] (Windows/Linux CSD) <- Divider <- [Search][Bell][Settings]
        let mut right_x = bounds.right() - 10.0;
        let (close_rect, maximize_rect, minimize_rect) = if show_custom_win_controls {
            let close = LogicalRect::from_xywh(right_x - win_btn_w, 0.0, win_btn_w, self.height);
            right_x -= win_btn_w;
            let max = LogicalRect::from_xywh(right_x - win_btn_w, 0.0, win_btn_w, self.height);
            right_x -= win_btn_w;
            let min = LogicalRect::from_xywh(right_x - win_btn_w, 0.0, win_btn_w, self.height);
            right_x -= win_btn_w + 10.0; // caption width and divider spacing
            (Some(close), Some(max), Some(min))
        } else {
            right_x -= 10.0;
            (None, None, None)
        };

        let settings_rect = LogicalRect::from_xywh(right_x - btn_size, btn_y, btn_size, btn_size);
        right_x -= btn_size + 4.0;
        let notifications_rect =
            LogicalRect::from_xywh(right_x - btn_size, btn_y, btn_size, btn_size);
        right_x -= btn_size + 4.0;
        let search_rect = LogicalRect::from_xywh(right_x - btn_size, btn_y, btn_size, btn_size);
        right_x -= btn_size + 8.0;

        // Left-side layout:
        // macOS reserves native traffic-light inset first; Windows/Linux start at 10 dp.
        let mut left_x = match self.platform {
            WorkspacePlatform::MacOs => MACOS_TRAFFIC_LIGHT_INSET,
            WorkspacePlatform::Windows | WorkspacePlatform::Linux => 10.0,
        };

        let brand_w = brand_width;
        let brand_menu_rect = LogicalRect::from_xywh(left_x, btn_y, brand_w, btn_size);
        left_x += brand_w + 10.0;

        // Minimum drag spacer reserved so the user can always grab the window
        let min_drag_w = 40.0;
        let tab_strip_w = (right_x - left_x - min_drag_w).max(0.0);
        let tab_strip_bounds = LogicalRect::from_xywh(left_x, 0.0, tab_strip_w, self.height);
        let computed_tabs = self
            .tab_bar
            .layout(tab_strip_bounds, tabs, active_id, scroll_offset);

        let drag_start = (left_x + computed_tabs.used_width + 6.0).min(right_x);
        let drag_region = LogicalRect::from_xywh(
            drag_start,
            0.0,
            (right_x - drag_start).max(0.0),
            self.height,
        );

        TitleBarLayout {
            bounds,
            brand_menu_rect,
            tab_strip_bounds,
            tabs: computed_tabs,
            drag_region,
            search_rect,
            notifications_rect,
            settings_rect,
            minimize_rect,
            maximize_rect,
            close_rect,
        }
    }

    /// Paint the titlebar chrome and tab surfaces into a `PaintBuilder`.
    pub fn paint_chrome(
        &self,
        layout: &TitleBarLayout,
        tabs: &[WorkspaceTabSpec],
        active_id: WorkspaceTabId,
        hovered_tab: Option<WorkspaceTabId>,
        tokens: &DesignTokens,
        decorative_effects: bool,
        builder: &mut PaintBuilder,
    ) {
        builder.set_layer(PaintLayer::Background);
        builder.fill_rect(layout.bounds, tokens.title_bar, 0.0);
        // Subtle bottom hairline
        builder.fill_rect(
            LogicalRect::from_xywh(
                0.0,
                layout.bounds.bottom() - 1.0,
                layout.bounds.size.width.0,
                1.0,
            ),
            tokens.border_subtle,
            0.0,
        );

        builder.set_layer(PaintLayer::Content);
        for computed in &layout.tabs.visible_tabs {
            let is_active = computed.id == active_id;
            let is_hovered = hovered_tab == Some(computed.id);
            let mat = if is_active {
                SurfaceMaterial::active_tab(tokens)
            } else {
                SurfaceMaterial::inactive_tab(tokens, is_hovered)
            };
            mat.paint(builder, computed.rect, decorative_effects);

            if let Some(tab) = tabs.get(computed.index) {
                if let Some(ind) = tab.indicator {
                    let dot_r = 4.0;
                    let dot_x = computed.rect.left() + 10.0;
                    let dot_y =
                        computed.rect.top() + (computed.rect.size.height.0 - dot_r * 2.0) * 0.5;
                    builder.fill_rect(
                        LogicalRect::from_xywh(dot_x, dot_y, dot_r * 2.0, dot_r * 2.0),
                        ind.color(tokens),
                        dot_r,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DpiScale, PhysicalSize, Renderer, Rgba8Renderer, TextSystem};
    use std::time::Instant;

    #[test]
    fn windows_macos_and_linux_titlebar_ordering_and_invariants() {
        let tabs = vec![
            WorkspaceTabSpec::home("Главная"),
            WorkspaceTabSpec {
                id: WorkspaceTabId(1),
                kind: WorkspaceTabKind::RemoteDesktop,
                title: "1C-Server".into(),
                pinned: false,
                closable: true,
                indicator: Some(SessionIndicator::Connected),
                tooltip: Some("1C-Server • Подключено".into()),
            },
        ];
        let win = WorkspaceTitleBar::new(WorkspacePlatform::Windows);
        let win_l = win.layout(LogicalSize::new(1280.0, 800.0), &tabs, WorkspaceTabId(1), 0);
        assert!(win_l.minimize_rect.is_some());
        assert!(win_l.maximize_rect.is_some());
        assert!(win_l.close_rect.is_some());
        assert!(win_l.brand_menu_rect.left() < win_l.tab_strip_bounds.left());
        assert!(win_l.search_rect.left() < win_l.notifications_rect.left());
        assert!(win_l.notifications_rect.left() < win_l.settings_rect.left());
        assert!(win_l.settings_rect.right() < win_l.minimize_rect.unwrap().left());
        assert!(win_l.drag_region.size.width.0 >= 40.0);

        let mac = WorkspaceTitleBar::new(WorkspacePlatform::MacOs);
        let mac_l = mac.layout(LogicalSize::new(1280.0, 800.0), &tabs, WorkspaceTabId(1), 0);
        assert!(mac_l.minimize_rect.is_none());
        assert!(mac_l.maximize_rect.is_none());
        assert!(mac_l.close_rect.is_none());
        assert!(
            mac_l.brand_menu_rect.left() >= MACOS_TRAFFIC_LIGHT_INSET,
            "macOS must reserve native traffic-light inset before brand logo"
        );

        let mut linux_fallback = WorkspaceTitleBar::new(WorkspacePlatform::Linux);
        linux_fallback.use_system_decorations = true;
        let lin_l = linux_fallback.layout(
            LogicalSize::new(1280.0, 800.0),
            &tabs,
            WorkspaceTabId(1),
            0,
        );
        assert!(lin_l.close_rect.is_none());
    }

    #[test]
    fn tab_bar_shrinks_and_overflows_without_wrapping_keeping_home_and_active_visible() {
        let mut tabs = vec![WorkspaceTabSpec::home("Главная")];
        for i in 1..=15 {
            tabs.push(WorkspaceTabSpec {
                id: WorkspaceTabId(i),
                kind: WorkspaceTabKind::RemoteDesktop,
                title: format!("Host-{i}"),
                pinned: false,
                closable: true,
                indicator: Some(SessionIndicator::Connected),
                tooltip: None,
            });
        }
        let bar = WorkspaceTabBar::default();
        let layout = bar.layout(
            LogicalRect::from_xywh(0.0, 0.0, 620.0, WORKSPACE_TITLEBAR_HEIGHT),
            &tabs,
            WorkspaceTabId(14),
            0,
        );
        assert!(layout.overflow_count > 0);
        assert!(layout.overflow_button_rect.is_some());
        // Home tab is always first and has no close button
        assert_eq!(layout.visible_tabs[0].id, WorkspaceTabId(0));
        assert!(layout.visible_tabs[0].close_rect.is_none());
        // Active tab 14 must be visible
        assert!(layout.visible_tabs.iter().any(|t| t.id == WorkspaceTabId(14)));
        // Every tab stays on a single horizontal row and close hit >= 24x24
        let y0 = layout.visible_tabs[0].rect.top();
        for tab in &layout.visible_tabs {
            assert_eq!(tab.rect.top(), y0, "tabs must never wrap to a second row");
            if let Some(close) = tab.close_rect {
                assert!(close.size.width.0 >= 24.0 && close.size.height.0 >= 24.0);
            }
        }
    }

    #[test]
    fn overflow_layout_prioritizes_active_width_and_keeps_window_controls_clear() {
        let bar = WorkspaceTabBar::default();
        let tabs = vec![
            WorkspaceTabSpec::home("Home"),
            WorkspaceTabSpec {
                id: WorkspaceTabId(1),
                kind: WorkspaceTabKind::RemoteDesktop,
                title: "First host".into(),
                pinned: false,
                closable: true,
                indicator: None,
                tooltip: None,
            },
            WorkspaceTabSpec {
                id: WorkspaceTabId(2),
                kind: WorkspaceTabKind::RemoteDesktop,
                title: "Active host".into(),
                pinned: false,
                closable: true,
                indicator: None,
                tooltip: None,
            },
            WorkspaceTabSpec {
                id: WorkspaceTabId(3),
                kind: WorkspaceTabKind::RemoteDesktop,
                title: "Overflow host".into(),
                pinned: false,
                closable: true,
                indicator: None,
                tooltip: None,
            },
        ];
        let bounds = LogicalRect::from_xywh(0.0, 0.0, 360.0, WORKSPACE_TITLEBAR_HEIGHT);
        let layout = bar.layout(bounds, &tabs, WorkspaceTabId(2), 0);
        let active = layout.visible_tabs.iter().find(|tab| tab.id == WorkspaceTabId(2)).unwrap();
        let inactive = layout.visible_tabs.iter().find(|tab| tab.id == WorkspaceTabId(1)).unwrap();
        assert!(active.rect.size.width.0 > inactive.rect.size.width.0);
        assert!(layout.plus_button_rect.right() <= bounds.right());
        assert!(layout.overflow_button_rect.unwrap().right() < layout.plus_button_rect.left());
    }

    #[test]
    fn reorder_tabs_never_moves_pinned_home_tab() {
        let mut tabs = vec![
            WorkspaceTabSpec::home("Главная"),
            WorkspaceTabSpec {
                id: WorkspaceTabId(1),
                kind: WorkspaceTabKind::RemoteDesktop,
                title: "A".into(),
                pinned: false,
                closable: true,
                indicator: None,
                tooltip: None,
            },
            WorkspaceTabSpec {
                id: WorkspaceTabId(2),
                kind: WorkspaceTabKind::RemoteDesktop,
                title: "B".into(),
                pinned: false,
                closable: true,
                indicator: None,
                tooltip: None,
            },
        ];
        assert!(!WorkspaceTabBar::reorder_tabs(&mut tabs, 0, 1));
        assert!(!WorkspaceTabBar::reorder_tabs(&mut tabs, 1, 0));
        assert!(WorkspaceTabBar::reorder_tabs(&mut tabs, 1, 2));
        assert_eq!(tabs[1].id, WorkspaceTabId(2));
        assert_eq!(tabs[2].id, WorkspaceTabId(1));
    }

    #[test]
    fn titlebar_soft_glass_paint_stays_fast() {
        let tabs = vec![
            WorkspaceTabSpec::home("Главная"),
            WorkspaceTabSpec {
                id: WorkspaceTabId(1),
                kind: WorkspaceTabKind::RemoteDesktop,
                title: "1C".into(),
                pinned: false,
                closable: true,
                indicator: Some(SessionIndicator::Connected),
                tooltip: None,
            },
            WorkspaceTabSpec {
                id: WorkspaceTabId(2),
                kind: WorkspaceTabKind::RemoteDesktop,
                title: "RED OS".into(),
                pinned: false,
                closable: true,
                indicator: Some(SessionIndicator::Connecting),
                tooltip: None,
            },
        ];
        let bar = WorkspaceTitleBar::new(WorkspacePlatform::Windows);
        let layout = bar.layout(LogicalSize::new(1280.0, 46.0), &tabs, WorkspaceTabId(1), 0);
        let mut builder = PaintBuilder::new();
        bar.paint_chrome(
            &layout,
            &tabs,
            WorkspaceTabId(1),
            Some(WorkspaceTabId(2)),
            &DesignTokens::DARK,
            true,
            &mut builder,
        );
        let list = builder.finish();
        let mut renderer = Rgba8Renderer::default();
        let mut text = TextSystem::for_desktop_ui();
        let start = Instant::now();
        renderer
            .render(
                &list,
                &mut text,
                DpiScale::new(1.0).unwrap(),
                PhysicalSize::new(1280.0, 46.0),
            )
            .unwrap();
        let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
        assert!(
            elapsed_ms < 50.0,
            "titlebar CPU rasterization took {elapsed_ms:.2} ms (unexpectedly slow)"
        );
    }
}

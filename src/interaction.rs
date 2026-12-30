//! Reusable EvertyUI Interaction Engine: unified coordinate transforms, hit testing,
//! pointer capture, interaction state machine, and debug overlay.

use std::sync::Arc;

use crate::cursor::CursorKind;
use crate::{
    CanvasPoint, Color, DpiScale, LogicalPoint, LogicalRect, LogicalSize, MusicalPoint,
    PaintBuilder, PaintLayer, PhysicalPoint, ScreenPoint, TextStyle, TextSystem, WidgetPoint,
    WindowPoint,
};

#[inline]
fn rect(x: f64, y: f64, w: f64, h: f64) -> LogicalRect {
    LogicalRect::new(LogicalPoint::new(x, y), LogicalSize::new(w, h))
}

pub const DEFAULT_DRAG_THRESHOLD_PX: f64 = 3.5;

/// Semantic operation resolved by hit testing.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum InteractionAction {
    #[default]
    None,
    Select,
    Move,
    ResizeLeft,
    ResizeRight,
    ResizeVertical,
    Stretch,
    Split,
    Create,
    Erase,
    Duplicate,
    Marquee,
    Pan,
    DrawAutomation,
    MoveAutomationPoint,
    EditAutomationCurve,
}

impl InteractionAction {
    pub const fn default_cursor(self) -> CursorKind {
        match self {
            Self::None | Self::Select => CursorKind::Select,
            Self::Move => CursorKind::Move,
            Self::ResizeLeft => CursorKind::ResizeLeft,
            Self::ResizeRight => CursorKind::ResizeRight,
            Self::ResizeVertical => CursorKind::ResizeVertical,
            Self::Stretch => CursorKind::Stretch,
            Self::Split => CursorKind::Split,
            Self::Create | Self::DrawAutomation => CursorKind::Draw,
            Self::Erase => CursorKind::Erase,
            Self::Duplicate => CursorKind::Duplicate,
            Self::Marquee => CursorKind::Marquee,
            Self::Pan => CursorKind::Pan,
            Self::MoveAutomationPoint => CursorKind::AutomationPoint,
            Self::EditAutomationCurve => CursorKind::AutomationCurve,
        }
    }
}

/// Centralized interaction lifecycle states. Conflicting transitions are disallowed.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum InteractionState {
    #[default]
    Idle,
    Hovering,
    PendingDrag,
    Moving,
    ResizingLeft,
    ResizingRight,
    Stretching,
    Creating,
    Selecting,
    Cutting,
    Erasing,
    Duplicating,
    Panning,
    DrawingAutomation,
    MovingAutomationPoint,
    EditingAutomationCurve,
}

impl InteractionState {
    pub fn from_action(action: InteractionAction) -> Self {
        match action {
            InteractionAction::None => Self::Idle,
            InteractionAction::Select => Self::Selecting,
            InteractionAction::Move => Self::Moving,
            InteractionAction::ResizeLeft => Self::ResizingLeft,
            InteractionAction::ResizeRight => Self::ResizingRight,
            InteractionAction::ResizeVertical => Self::ResizingRight,
            InteractionAction::Stretch => Self::Stretching,
            InteractionAction::Split => Self::Cutting,
            InteractionAction::Create => Self::Creating,
            InteractionAction::Erase => Self::Erasing,
            InteractionAction::Duplicate => Self::Duplicating,
            InteractionAction::Marquee => Self::Selecting,
            InteractionAction::Pan => Self::Panning,
            InteractionAction::DrawAutomation => Self::DrawingAutomation,
            InteractionAction::MoveAutomationPoint => Self::MovingAutomationPoint,
            InteractionAction::EditAutomationCurve => Self::EditingAutomationCurve,
        }
    }

    pub const fn is_active_operation(self) -> bool {
        !matches!(self, Self::Idle | Self::Hovering)
    }
}

/// Unified hit-test result shared by cursor hover and `PointerDown`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitResult<Id = u64> {
    pub target_id: Id,
    pub action: InteractionAction,
    pub cursor: CursorKind,
    pub zone_rect: LogicalRect,
    pub geometry_revision: u64,
    pub priority: u8,
}

impl<Id> HitResult<Id> {
    pub fn new(
        target_id: Id,
        action: InteractionAction,
        zone_rect: LogicalRect,
        geometry_revision: u64,
    ) -> Self {
        Self {
            target_id,
            action,
            cursor: action.default_cursor(),
            zone_rect,
            geometry_revision,
            priority: 0,
        }
    }

    pub fn with_cursor(mut self, cursor: CursorKind) -> Self {
        self.cursor = cursor;
        self
    }

    pub fn with_priority(mut self, priority: u8) -> Self {
        self.priority = priority;
        self
    }
}

/// Single-source-of-truth coordinate pipeline:
/// Physical -> Logical -> Viewport -> Musical (horizontal timeline).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportTransform {
    pub dpi: DpiScale,
    pub viewport_origin: LogicalPoint,
    pub start_musical: f64,
    pub pixels_per_unit: f64,
}

impl ViewportTransform {
    pub fn new(
        dpi: DpiScale,
        viewport_origin: LogicalPoint,
        start_musical: f64,
        pixels_per_unit: f64,
    ) -> Self {
        Self {
            dpi,
            viewport_origin,
            start_musical,
            pixels_per_unit: pixels_per_unit.max(1e-6),
        }
    }

    #[inline]
    pub fn physical_to_logical(self, physical: PhysicalPoint) -> LogicalPoint {
        physical.to_logical(self.dpi)
    }

    #[inline]
    pub fn logical_to_viewport(self, logical: LogicalPoint) -> LogicalPoint {
        LogicalPoint::new(
            logical.x.0 - self.viewport_origin.x.0,
            logical.y.0 - self.viewport_origin.y.0,
        )
    }

    #[inline]
    pub fn logical_x_to_musical(self, logical_x: f64) -> f64 {
        self.start_musical + (logical_x - self.viewport_origin.x.0) / self.pixels_per_unit
    }

    #[inline]
    pub fn musical_to_logical_x(self, musical: f64) -> f64 {
        self.viewport_origin.x.0 + (musical - self.start_musical) * self.pixels_per_unit
    }
}

/// Composable nested coordinate transformation across:
/// `ScreenPoint` <-> `WindowPoint` <-> `WidgetPoint` <-> `CanvasPoint` <-> `MusicalPoint`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoordFrame {
    pub id: &'static str,
    pub window_origin: ScreenPoint,
    pub dpi: DpiScale,
    /// Outer panel/widget bounds in window logical coordinates.
    pub panel_bounds: LogicalRect,
    /// Canvas origin inside the widget (e.g. after track headers / keyboard / ruler).
    pub canvas_origin: WidgetPoint,
    /// Horizontal & vertical scroll offset inside canvas logical coordinates.
    pub scroll_px: (f64, f64),
    /// Horizontal & vertical zoom scale (e.g. pixels per tick, pixels per pitch/row).
    pub zoom: (f64, f64),
    /// Musical origin at scroll (0, 0) (e.g. `(start_tick, top_pitch_or_value)`).
    pub musical_origin: (f64, f64),
}

impl CoordFrame {
    pub fn new(id: &'static str, window_origin: ScreenPoint, dpi: DpiScale, panel_bounds: LogicalRect) -> Self {
        Self {
            id,
            window_origin,
            dpi,
            panel_bounds,
            canvas_origin: WidgetPoint::ZERO,
            scroll_px: (0.0, 0.0),
            zoom: (1.0, 1.0),
            musical_origin: (0.0, 0.0),
        }
    }

    pub fn with_canvas_origin(mut self, origin: WidgetPoint) -> Self {
        self.canvas_origin = origin;
        self
    }

    pub fn with_scroll_zoom(
        mut self,
        scroll_px: (f64, f64),
        zoom: (f64, f64),
        musical_origin: (f64, f64),
    ) -> Self {
        self.scroll_px = scroll_px;
        self.zoom = (zoom.0.max(1e-9), if zoom.1.abs() < 1e-9 { 1.0 } else { zoom.1 });
        self.musical_origin = musical_origin;
        self
    }

    /// Derive a nested child coordinate frame from a rectangle expressed in this parent's `WidgetPoint` space.
    pub fn child(
        &self,
        id: &'static str,
        bounds_in_parent_widget: LogicalRect,
        canvas_origin: WidgetPoint,
        scroll_px: (f64, f64),
        zoom: (f64, f64),
        musical_origin: (f64, f64),
    ) -> Self {
        let win_origin = self.widget_to_window(WidgetPoint::new(
            bounds_in_parent_widget.origin.x.0,
            bounds_in_parent_widget.origin.y.0,
        ));
        Self::new(
            id,
            self.window_origin,
            self.dpi,
            LogicalRect::new(win_origin.to_logical(), bounds_in_parent_widget.size),
        )
        .with_canvas_origin(canvas_origin)
        .with_scroll_zoom(scroll_px, zoom, musical_origin)
    }

    #[inline]
    pub fn screen_to_window(&self, p: ScreenPoint) -> WindowPoint {
        p.to_window(self.window_origin, self.dpi)
    }

    #[inline]
    pub fn window_to_screen(&self, p: WindowPoint) -> ScreenPoint {
        p.to_screen(self.window_origin, self.dpi)
    }

    #[inline]
    pub fn window_to_widget(&self, p: WindowPoint) -> WidgetPoint {
        WidgetPoint::new(
            p.x.0 - self.panel_bounds.origin.x.0,
            p.y.0 - self.panel_bounds.origin.y.0,
        )
    }

    #[inline]
    pub fn widget_to_window(&self, p: WidgetPoint) -> WindowPoint {
        WindowPoint::new(
            self.panel_bounds.origin.x.0 + p.x.0,
            self.panel_bounds.origin.y.0 + p.y.0,
        )
    }

    #[inline]
    pub fn widget_to_canvas(&self, p: WidgetPoint) -> CanvasPoint {
        CanvasPoint::new(
            p.x.0 - self.canvas_origin.x.0 + self.scroll_px.0,
            p.y.0 - self.canvas_origin.y.0 + self.scroll_px.1,
        )
    }

    #[inline]
    pub fn canvas_to_widget(&self, p: CanvasPoint) -> WidgetPoint {
        WidgetPoint::new(
            self.canvas_origin.x.0 + p.x.0 - self.scroll_px.0,
            self.canvas_origin.y.0 + p.y.0 - self.scroll_px.1,
        )
    }

    #[inline]
    pub fn window_to_canvas(&self, p: WindowPoint) -> CanvasPoint {
        self.widget_to_canvas(self.window_to_widget(p))
    }

    #[inline]
    pub fn canvas_to_window(&self, p: CanvasPoint) -> WindowPoint {
        self.widget_to_window(self.canvas_to_widget(p))
    }

    #[inline]
    pub fn canvas_to_musical(&self, p: CanvasPoint) -> MusicalPoint {
        MusicalPoint::new(
            self.musical_origin.0 + p.x.0 / self.zoom.0,
            self.musical_origin.1 + p.y.0 / self.zoom.1,
        )
    }

    #[inline]
    pub fn musical_to_canvas(&self, m: MusicalPoint) -> CanvasPoint {
        CanvasPoint::new(
            (m.tick - self.musical_origin.0) * self.zoom.0,
            (m.value - self.musical_origin.1) * self.zoom.1,
        )
    }

    #[inline]
    pub fn window_to_musical(&self, p: WindowPoint) -> MusicalPoint {
        self.canvas_to_musical(self.window_to_canvas(p))
    }

    #[inline]
    pub fn musical_to_window(&self, m: MusicalPoint) -> WindowPoint {
        self.canvas_to_window(self.musical_to_canvas(m))
    }

    #[inline]
    pub fn contains_window(&self, p: WindowPoint) -> bool {
        self.panel_bounds.contains(p.to_logical())
    }

    #[inline]
    pub fn canvas_bounds_window(&self) -> LogicalRect {
        let origin = self.widget_to_window(self.canvas_origin);
        let w = (self.panel_bounds.size.width.0 - self.canvas_origin.x.0).max(0.0);
        let h = (self.panel_bounds.size.height.0 - self.canvas_origin.y.0).max(0.0);
        LogicalRect::from_xywh(origin.x.0, origin.y.0, w, h)
    }
}

/// Compute non-overlapping left/center/right interactive zones strictly inside `[x, x + w]`.
/// Ensures very short objects still have unambiguous, non-inverted zones.
pub fn split_horizontal_zones(
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    edge_width: f64,
) -> (Option<LogicalRect>, LogicalRect, Option<LogicalRect>) {
    let w = w.max(1.0);
    let h = h.max(1.0);
    if w <= 6.0 {
        // Ultra-short object: reserve right edge for resize so dragging the right side resizes reliably.
        let rw = (w * 0.5).max(1.0);
        let cw = (w - rw).max(0.0);
        let center = rect(x, y, cw.max(1.0), h);
        let right = rect(x + w - rw, y, rw, h);
        return (None, center, Some(right));
    }
    let clamped_edge = edge_width.min(w / 3.0).max(2.0);
    let left = rect(x, y, clamped_edge, h);
    let right = rect(x + w - clamped_edge, y, clamped_edge, h);
    let center_w = (w - 2.0 * clamped_edge).max(1.0);
    let center = rect(x + clamped_edge, y, center_w, h);
    (Some(left), center, Some(right))
}

/// Active pointer capture snapshot.
#[derive(Clone, Copy, Debug)]
pub struct PointerCapture<Id = u64> {
    pub target_id: Id,
    pub action: InteractionAction,
    pub cursor: CursorKind,
    pub state: InteractionState,
    pub start_pos: LogicalPoint,
    pub current_pos: LogicalPoint,
    pub grab_offset: (f64, f64),
    pub zone_rect: LogicalRect,
    pub geometry_revision: u64,
    pub threshold_exceeded: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CaptureFinish {
    /// Mouse released before exceeding drag threshold (treat as click/selection, no drag undo).
    ClickOnly,
    /// Mouse released after an active drag (commit single Undo transaction).
    CommittedDrag,
    /// Cancelled via Escape, focus loss, or unexpected capture loss.
    Cancelled,
}

/// Centralized interaction state machine + pointer capture manager.
#[derive(Clone, Debug)]
pub struct InteractionEngine<Id = u64> {
    pub state: InteractionState,
    pub hover: Option<HitResult<Id>>,
    pub capture: Option<PointerCapture<Id>>,
    pub drag_threshold_px: f64,
    pub geometry_revision: u64,
    pub last_event: String,
    pub consume_next_click: bool,
}

impl<Id> Default for InteractionEngine<Id> {
    fn default() -> Self {
        Self::new()
    }
}

impl<Id> InteractionEngine<Id> {
    pub fn new() -> Self {
        Self {
            state: InteractionState::Idle,
            hover: None,
            capture: None,
            drag_threshold_px: DEFAULT_DRAG_THRESHOLD_PX,
            geometry_revision: 0,
            last_event: String::new(),
            consume_next_click: false,
        }
    }

    pub fn bump_geometry_revision(&mut self) {
        self.geometry_revision = self.geometry_revision.wrapping_add(1);
    }

    /// Update hover result only when no pointer capture is active.
    pub fn update_hover(&mut self, hit: Option<HitResult<Id>>) -> CursorKind {
        if let Some(cap) = &self.capture {
            return cap.cursor;
        }
        self.hover = hit;
        self.state = if self.hover.is_some() {
            InteractionState::Hovering
        } else {
            InteractionState::Idle
        };
        self.hover
            .as_ref()
            .map_or(CursorKind::Select, |h| h.cursor)
    }

    /// Begin a pointer-captured interaction from a resolved `HitResult`.
    pub fn begin_capture(
        &mut self,
        hit: HitResult<Id>,
        pos: LogicalPoint,
        grab_offset: (f64, f64),
    ) -> CursorKind
    where
        Id: Copy,
    {
        let immediate = matches!(
            hit.action,
            InteractionAction::Split | InteractionAction::Erase
        );
        let state = if immediate {
            InteractionState::from_action(hit.action)
        } else {
            InteractionState::PendingDrag
        };
        let cursor = hit.cursor;
        self.state = state;
        self.capture = Some(PointerCapture {
            target_id: hit.target_id,
            action: hit.action,
            cursor: hit.cursor,
            state: InteractionState::from_action(hit.action),
            start_pos: pos,
            current_pos: pos,
            grab_offset,
            zone_rect: hit.zone_rect,
            geometry_revision: hit.geometry_revision,
            threshold_exceeded: immediate,
        });
        self.last_event = format!("PointerDown({:?})", hit.action);
        cursor
    }

    /// Update pointer position during an active capture. Returns `true` once drag threshold is met.
    pub fn update_capture_move(&mut self, pos: LogicalPoint) -> bool {
        let Some(cap) = self.capture.as_mut() else {
            return false;
        };
        cap.current_pos = pos;
        if !cap.threshold_exceeded {
            let dx = pos.x.0 - cap.start_pos.x.0;
            let dy = pos.y.0 - cap.start_pos.y.0;
            if (dx * dx + dy * dy).sqrt() >= self.drag_threshold_px {
                cap.threshold_exceeded = true;
                self.state = cap.state;
            }
        }
        self.last_event = "PointerMoved".to_string();
        cap.threshold_exceeded
    }

    /// Finish pointer capture on `PointerUp`.
    pub fn end_capture(&mut self) -> Option<(PointerCapture<Id>, CaptureFinish)> {
        let cap = self.capture.take()?;
        let finish = if cap.threshold_exceeded {
            self.consume_next_click = true;
            CaptureFinish::CommittedDrag
        } else {
            CaptureFinish::ClickOnly
        };
        self.state = if self.hover.is_some() {
            InteractionState::Hovering
        } else {
            InteractionState::Idle
        };
        self.last_event = format!("PointerUp({finish:?})");
        Some((cap, finish))
    }

    /// Cancel active interaction (Escape, window focus loss, or OS capture loss).
    pub fn cancel_capture(&mut self, reason: &str) -> Option<PointerCapture<Id>> {
        let cap = self.capture.take()?;
        self.state = InteractionState::Idle;
        self.consume_next_click = false;
        self.last_event = format!("Cancelled({reason})");
        Some(cap)
    }

    pub fn active_cursor(&self) -> CursorKind {
        if let Some(cap) = &self.capture {
            cap.cursor
        } else if let Some(hit) = &self.hover {
            hit.cursor
        } else {
            CursorKind::Select
        }
    }
}

/// Snapshot fed to `paint_interaction_debug_overlay` when debug mode is enabled.
#[derive(Clone, Debug, Default)]
pub struct InteractionDebugSnapshot {
    pub enabled: bool,
    pub screen_pos: Option<ScreenPoint>,
    pub physical_pos: PhysicalPoint,
    pub logical_pos: LogicalPoint,
    pub widget_pos: Option<WidgetPoint>,
    pub canvas_pos: Option<CanvasPoint>,
    pub dpi: DpiScale,
    pub ui_scale: Option<f64>,
    pub component_bounds: Option<LogicalRect>,
    pub scroll_offset: Option<(f64, f64)>,
    pub zoom_factor: Option<(f64, f64)>,
    pub musical_tick: Option<u64>,
    pub musical_label: Option<String>,
    pub midi_pitch: Option<i32>,
    pub active_handler: Option<String>,
    pub preview_bounds: Option<LogicalRect>,
    pub target_id: Option<u64>,
    pub cursor: CursorKind,
    pub hover_action: InteractionAction,
    pub active_action: InteractionAction,
    pub capture_owner: Option<u64>,
    pub geometry_revision: u64,
    pub active_zone: Option<LogicalRect>,
    pub all_zones: Vec<(LogicalRect, CursorKind)>,
    pub last_event: String,
    pub hotspot_offset: (u16, u16),
    pub initial_size: Option<(f64, f64)>,
    pub current_size: Option<(f64, f64)>,
    pub conflict_reason: Option<String>,
    pub geometry_mismatch: Option<String>,
    pub top_layer: Option<String>,
    pub event_recipient: Option<String>,
    pub cursor_owner: Option<String>,
    pub pointer_capture_owner: Option<String>,
    pub modal_stack: Vec<String>,
    pub block_reason: Option<String>,
    pub extra_lines: Vec<String>,
}

/// Non-interactive diagnostic overlay drawn on `PaintLayer::Overlay`.
pub fn paint_interaction_debug_overlay(
    b: &mut PaintBuilder,
    text: &mut TextSystem,
    viewport: LogicalSize,
    snap: &InteractionDebugSnapshot,
) {
    if !snap.enabled {
        return;
    }
    b.set_layer(PaintLayer::Overlay);
    for (zone, kind) in &snap.all_zones {
        let color = match kind {
            CursorKind::ResizeLeft | CursorKind::ResizeRight => Color::rgba(255, 190, 72, 160),
            CursorKind::Move => Color::rgba(92, 200, 255, 110),
            CursorKind::Stretch => Color::rgba(216, 120, 255, 160),
            _ => Color::rgba(160, 180, 210, 90),
        };
        b.stroke_rect(*zone, color, 1.0, 0.0);
    }
    if let Some(comp) = snap.component_bounds {
        b.stroke_rect(comp, Color::rgba(116, 154, 232, 130), 1.0, 0.0);
    }
    if let Some(preview) = snap.preview_bounds {
        b.fill_rect(preview, Color::rgba(82, 224, 210, 42), 2.0);
        b.stroke_rect(preview, Color::rgba(82, 236, 220, 220), 1.5, 2.0);
    }
    if let Some(active) = snap.active_zone {
        b.fill_rect(active, Color::rgba(255, 215, 64, 52), 0.0);
        b.stroke_rect(active, Color::rgba(255, 220, 70, 240), 1.5, 0.0);
    }
    // Crosshair at exact hotspot logical coordinate
    let hx = snap.logical_pos.x.0;
    let hy = snap.logical_pos.y.0;
    b.fill_rect(rect(hx - 6.0, hy - 0.5, 12.0, 1.0), Color::rgba(255, 80, 120, 240), 0.0);
    b.fill_rect(rect(hx - 0.5, hy - 6.0, 1.0, 12.0), Color::rgba(255, 80, 120, 240), 0.0);

    let panel_w = 430.0_f64.min((viewport.width.0 - 16.0).max(220.0));
    let mut lines = vec![
        format!(
            "Interaction Debug  |  DPI: {:.2} ({}%){}",
            snap.dpi.get(),
            (snap.dpi.get() * 100.0).round() as u32,
            snap.ui_scale.map_or_else(String::new, |u| format!("  UIx{:.2}", u)),
        ),
        format!(
            "Screen: {}  |  WinPhys: ({:.0}, {:.0})  WinLog: ({:.1}, {:.1})",
            snap.screen_pos.map_or_else(|| "-".to_string(), |s| format!("({:.0}, {:.0})", s.x.0, s.y.0)),
            snap.physical_pos.x.0,
            snap.physical_pos.y.0,
            snap.logical_pos.x.0,
            snap.logical_pos.y.0,
        ),
        format!(
            "Widget: {}  |  Canvas: {}  |  Hotspot: ({}, {})",
            snap.widget_pos.map_or_else(|| "-".to_string(), |p| format!("({:.1}, {:.1})", p.x.0, p.y.0)),
            snap.canvas_pos.map_or_else(|| "-".to_string(), |p| format!("({:.1}, {:.1})", p.x.0, p.y.0)),
            snap.hotspot_offset.0,
            snap.hotspot_offset.1
        ),
    ];
    if snap.scroll_offset.is_some() || snap.zoom_factor.is_some() {
        lines.push(format!(
            "Scroll: {}  |  Zoom: {}",
            snap.scroll_offset.map_or_else(|| "-".to_string(), |(sx, sy)| format!("({:.1}, {:.1})", sx, sy)),
            snap.zoom_factor.map_or_else(|| "-".to_string(), |(zx, zy)| format!("({:.4}, {:.2})", zx, zy)),
        ));
    }
    if snap.musical_tick.is_some() || snap.midi_pitch.is_some() || snap.musical_label.is_some() {
        lines.push(format!(
            "Musical: {} (tick={})  |  Pitch: {}",
            snap.musical_label.as_deref().unwrap_or("-"),
            snap.musical_tick.map_or_else(|| "-".to_string(), |t| t.to_string()),
            snap.midi_pitch.map_or_else(|| "-".to_string(), |p| p.to_string()),
        ));
    }
    if let Some(comp) = snap.component_bounds {
        lines.push(format!(
            "Component Bounds: ({:.1}, {:.1}, {:.1}x{:.1})",
            comp.origin.x.0, comp.origin.y.0, comp.size.width.0, comp.size.height.0
        ));
    }
    if let Some(preview) = snap.preview_bounds {
        lines.push(format!(
            "Preview Bounds: ({:.1}, {:.1}, {:.1}x{:.1})",
            preview.origin.x.0, preview.origin.y.0, preview.size.width.0, preview.size.height.0
        ));
    }
    lines.push(format!(
        "Target: {:?}  |  Capture: {:?}  |  Handler: {}",
        snap.target_id,
        snap.capture_owner,
        snap.active_handler.as_deref().unwrap_or("-"),
    ));
    lines.push(format!(
        "Cursor: {}  |  Hover: {:?}  |  Active: {:?}  |  Rev: {}",
        snap.cursor.id(),
        snap.hover_action,
        snap.active_action,
        snap.geometry_revision
    ));
    if let (Some((iw, ih)), Some((cw, ch))) = (snap.initial_size, snap.current_size) {
        lines.push(format!(
            "Size: ({:.1}x{:.1}) -> ({:.1}x{:.1})",
            iw, ih, cw, ch
        ));
    }
    if let Some(reason) = &snap.conflict_reason {
        lines.push(format!("Conflict: {reason}"));
    }
    if let Some(mismatch) = &snap.geometry_mismatch {
        lines.push(format!("MISMATCH: {mismatch}"));
    }
    if let (Some(top), Some(recipient)) = (&snap.top_layer, &snap.event_recipient) {
        lines.push(format!("Layer: {top}  |  Recipient: {recipient}"));
    }
    if let Some(owner) = &snap.cursor_owner {
        lines.push(format!("Cursor Owner: {owner}"));
    }
    if let Some(cap) = &snap.pointer_capture_owner {
        lines.push(format!("Pointer Capture Owner: {cap}"));
    }
    if !snap.modal_stack.is_empty() {
        lines.push(format!("Modal Stack: [{}]", snap.modal_stack.join(" -> ")));
    } else {
        lines.push("Modal Stack: []".to_string());
    }
    if let Some(block) = &snap.block_reason {
        lines.push(format!("Blocked: {block}"));
    }
    lines.extend(snap.extra_lines.iter().cloned());
    lines.push(format!("Last Event: {}", snap.last_event));

    let panel_h = (16.0 + lines.len() as f64 * 22.0).max(120.0);
    let px = (viewport.width.0 - panel_w - 10.0).max(8.0);
    let py = 78.0;
    let border_color = if snap.geometry_mismatch.is_some() {
        Color::rgba(255, 86, 86, 235)
    } else {
        Color::rgba(96, 148, 255, 210)
    };
    b.fill_rect(rect(px, py, panel_w, panel_h), Color::rgba(14, 16, 22, 232), 6.0);
    b.stroke_rect(rect(px, py, panel_w, panel_h), border_color, 1.0, 6.0);

    for (idx, line) in lines.iter().enumerate() {
        let layout = text.shape(line, &TextStyle::default(), Some(crate::LogicalPx(panel_w - 16.0)));
        let color = if line.starts_with("MISMATCH:") {
            Color::rgba(255, 118, 118, 255)
        } else {
            Color::rgba(228, 234, 248, 255)
        };
        b.text(
            LogicalPoint::new(px + 8.0, py + 8.0 + idx as f64 * 22.0),
            Arc::new(layout),
            color,
        );
    }
    b.set_layer(PaintLayer::Content);
}

/// Supported resize handles and axis-locked resize modes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResizeEdge {
    Left,
    Right,
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Horizontal,
    Vertical,
}

impl ResizeEdge {
    pub const ALL: [Self; 10] = [
        Self::Left,
        Self::Right,
        Self::Top,
        Self::Bottom,
        Self::TopLeft,
        Self::TopRight,
        Self::BottomLeft,
        Self::BottomRight,
        Self::Horizontal,
        Self::Vertical,
    ];

    pub const fn to_action(self) -> InteractionAction {
        match self {
            Self::Left => InteractionAction::ResizeLeft,
            Self::Right | Self::Horizontal => InteractionAction::ResizeRight,
            Self::Top | Self::Bottom | Self::Vertical => InteractionAction::ResizeVertical,
            Self::TopLeft | Self::TopRight | Self::BottomLeft | Self::BottomRight => {
                InteractionAction::ResizeRight
            }
        }
    }

    pub const fn to_cursor(self) -> CursorKind {
        match self {
            Self::Left => CursorKind::ResizeLeft,
            Self::Right | Self::Horizontal => CursorKind::ResizeRight,
            Self::Top | Self::Bottom | Self::Vertical => CursorKind::ResizeVertical,
            Self::TopLeft | Self::BottomRight => CursorKind::ResizeLeft,
            Self::TopRight | Self::BottomLeft => CursorKind::ResizeRight,
        }
    }

    pub const fn adjusts_left(self) -> bool {
        matches!(self, Self::Left | Self::TopLeft | Self::BottomLeft)
    }

    pub const fn adjusts_right(self) -> bool {
        matches!(
            self,
            Self::Right | Self::TopRight | Self::BottomRight | Self::Horizontal
        )
    }

    pub const fn adjusts_top(self) -> bool {
        matches!(self, Self::Top | Self::TopLeft | Self::TopRight)
    }

    pub const fn adjusts_bottom(self) -> bool {
        matches!(
            self,
            Self::Bottom | Self::BottomLeft | Self::BottomRight | Self::Vertical
        )
    }
}

/// Configurable interactive zone parameters for an object in `LayoutSnapshot`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResizeZoneConfig {
    pub inner_px: f64,
    pub outer_px: f64,
    pub edge_priority: u8,
    pub min_center_px: f64,
    pub drag_threshold_px: f64,
    pub allow_left: bool,
    pub allow_right: bool,
    pub allow_top: bool,
    pub allow_bottom: bool,
}

impl Default for ResizeZoneConfig {
    fn default() -> Self {
        Self {
            inner_px: 6.0,
            outer_px: 0.0,
            edge_priority: 15,
            min_center_px: 6.0,
            drag_threshold_px: DEFAULT_DRAG_THRESHOLD_PX,
            allow_left: true,
            allow_right: true,
            allow_top: false,
            allow_bottom: false,
        }
    }
}

impl ResizeZoneConfig {
    /// Compute adaptive horizontal `(left, center, right)` zones that guarantee
    /// a movable center zone of at least `min_center_px` whenever object width permits.
    pub fn compute_horizontal_zones(
        self,
        x: f64,
        w: f64,
    ) -> (Option<LogicalRect>, LogicalRect, Option<LogicalRect>) {
        let w = w.max(0.0);
        let active_edges = usize::from(self.allow_left) + usize::from(self.allow_right);
        if active_edges == 0 {
            return (None, rect(x, 0.0, w, 0.0), None);
        }
        let max_edge_budget = (w - self.min_center_px).max(0.0) / active_edges as f64;
        let edge_w = self.inner_px.min(max_edge_budget);
        let left_w = if self.allow_left && edge_w >= 1.5 {
            edge_w
        } else {
            0.0
        };
        let right_w = if self.allow_right && edge_w >= 1.5 {
            edge_w
        } else {
            0.0
        };
        let center_w = (w - left_w - right_w).max(0.0);
        let left = (left_w > 0.0).then(|| rect(x - self.outer_px, 0.0, left_w + self.outer_px, 0.0));
        let right = (right_w > 0.0)
            .then(|| rect(x + w - right_w, 0.0, right_w + self.outer_px, 0.0));
        let center = rect(x + left_w, 0.0, center_w, 0.0);
        (left, center, right)
    }
}

/// Deterministic explanation of how a zone conflict was resolved.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConflictReason {
    DirectHit,
    EdgePriorityOverBody,
    ActiveToolOverride,
    TopMostZOrder,
    MinimumCenterPreserved,
    ClippedToViewport,
    StaleRevisionRejected,
    ActiveCaptureLocked,
}

/// Single geometry entry in `LayoutSnapshot`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutObject<Id> {
    pub id: Id,
    pub bounds: LogicalRect,
    pub visible_bounds: LogicalRect,
    pub clip_rect: Option<LogicalRect>,
    pub z_order: u32,
    pub zones: ResizeZoneConfig,
}

/// Unified geometry snapshot shared by rendering, hit testing, cursor resolution, and resize.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutSnapshot<Id> {
    pub viewport: LogicalRect,
    pub scroll: (f64, f64),
    pub scale: (f64, f64),
    pub dpi: DpiScale,
    pub revision: u64,
    pub objects: Vec<LayoutObject<Id>>,
}

impl<Id: Copy + Eq> LayoutSnapshot<Id> {
    pub fn new(
        viewport: LogicalRect,
        scroll: (f64, f64),
        scale: (f64, f64),
        dpi: DpiScale,
        revision: u64,
    ) -> Self {
        Self {
            viewport,
            scroll,
            scale,
            dpi,
            revision,
            objects: Vec::new(),
        }
    }

    pub fn needs_rebuild(
        &self,
        revision: u64,
        viewport: LogicalRect,
        scroll: (f64, f64),
        scale: (f64, f64),
        dpi: DpiScale,
    ) -> bool {
        self.revision != revision
            || self.viewport != viewport
            || self.scroll != scroll
            || self.scale != scale
            || self.dpi != dpi
    }

    pub fn push(&mut self, obj: LayoutObject<Id>) {
        self.objects.push(obj);
    }

    /// Resolve the topmost object and interactive zone at `pos`, respecting `clip_rect` and `viewport`.
    pub fn hit_test(&self, pos: LogicalPoint) -> Option<(HitResult<Id>, ConflictReason)> {
        if !self.viewport.contains(pos) {
            return None;
        }
        let mut best: Option<(u32, HitResult<Id>, ConflictReason)> = None;
        for obj in self.objects.iter().rev() {
            if let Some(clip) = obj.clip_rect {
                if !clip.contains(pos) {
                    continue;
                }
            }
            let x = obj.bounds.origin.x.0;
            let y = obj.bounds.origin.y.0;
            let w = obj.bounds.size.width.0;
            let h = obj.bounds.size.height.0;
            let outer = obj.zones.outer_px;
            let expanded = rect(x - outer, y - outer, w + outer * 2.0, h + outer * 2.0);
            if !expanded.contains(pos) {
                continue;
            }
            let (left_h, center_h, right_h) = obj.zones.compute_horizontal_zones(x, w);
            let top_band = (obj.zones.allow_top && obj.zones.inner_px > 0.0)
                .then(|| rect(x - outer, y - outer, w + outer * 2.0, obj.zones.inner_px + outer));
            let bottom_band = (obj.zones.allow_bottom && obj.zones.inner_px > 0.0).then(|| {
                rect(
                    x - outer,
                    y + h - obj.zones.inner_px,
                    w + outer * 2.0,
                    obj.zones.inner_px + outer,
                )
            });

            let px = pos.x.0;
            let py = pos.y.0;
            let in_left = left_h.is_some_and(|r| px >= r.origin.x.0 && px <= r.origin.x.0 + r.size.width.0);
            let in_right = right_h.is_some_and(|r| px >= r.origin.x.0 && px <= r.origin.x.0 + r.size.width.0);
            let in_top = top_band.is_some_and(|r| py >= r.origin.y.0 && py <= r.origin.y.0 + r.size.height.0);
            let in_bottom = bottom_band.is_some_and(|r| py >= r.origin.y.0 && py <= r.origin.y.0 + r.size.height.0);

            let (edge, zone_rect, reason) = if in_top && in_left {
                (
                    Some(ResizeEdge::TopLeft),
                    rect(x - outer, y - outer, obj.zones.inner_px + outer, obj.zones.inner_px + outer),
                    ConflictReason::EdgePriorityOverBody,
                )
            } else if in_top && in_right {
                (
                    Some(ResizeEdge::TopRight),
                    rect(x + w - obj.zones.inner_px, y - outer, obj.zones.inner_px + outer, obj.zones.inner_px + outer),
                    ConflictReason::EdgePriorityOverBody,
                )
            } else if in_bottom && in_left {
                (
                    Some(ResizeEdge::BottomLeft),
                    rect(x - outer, y + h - obj.zones.inner_px, obj.zones.inner_px + outer, obj.zones.inner_px + outer),
                    ConflictReason::EdgePriorityOverBody,
                )
            } else if in_bottom && in_right {
                (
                    Some(ResizeEdge::BottomRight),
                    rect(x + w - obj.zones.inner_px, y + h - obj.zones.inner_px, obj.zones.inner_px + outer, obj.zones.inner_px + outer),
                    ConflictReason::EdgePriorityOverBody,
                )
            } else if in_left {
                let r = left_h.unwrap();
                (
                    Some(ResizeEdge::Left),
                    rect(r.origin.x.0, y, r.size.width.0, h),
                    ConflictReason::EdgePriorityOverBody,
                )
            } else if in_right {
                let r = right_h.unwrap();
                (
                    Some(ResizeEdge::Right),
                    rect(r.origin.x.0, y, r.size.width.0, h),
                    ConflictReason::EdgePriorityOverBody,
                )
            } else if in_top {
                (Some(ResizeEdge::Top), top_band.unwrap(), ConflictReason::EdgePriorityOverBody)
            } else if in_bottom {
                (Some(ResizeEdge::Bottom), bottom_band.unwrap(), ConflictReason::EdgePriorityOverBody)
            } else if obj.bounds.contains(pos) {
                let r = rect(center_h.origin.x.0, y, center_h.size.width.0, h);
                let why = if w < obj.zones.inner_px * 2.0 + obj.zones.min_center_px {
                    ConflictReason::MinimumCenterPreserved
                } else {
                    ConflictReason::DirectHit
                };
                (None, r, why)
            } else {
                continue;
            };

            let (action, cursor, prio) = match edge {
                Some(e) => (e.to_action(), e.to_cursor(), obj.zones.edge_priority),
                None => (InteractionAction::Move, CursorKind::Move, 10),
            };
            let hit = HitResult::new(obj.id, action, zone_rect, self.revision)
                .with_cursor(cursor)
                .with_priority(prio);
            let final_reason = if best.is_some() {
                ConflictReason::TopMostZOrder
            } else {
                reason
            };
            if best.as_ref().is_none_or(|(z, _, _)| obj.z_order >= *z) {
                best = Some((obj.z_order, hit, final_reason));
            }
        }
        best.map(|(_, h, r)| (h, r))
    }
}

/// Constraints applied by `ResizeController` during a resize operation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResizeConstraints {
    pub min_size: (f64, f64),
    pub max_size: (f64, f64),
    pub aspect_ratio: Option<f64>,
    pub snap_step: Option<(f64, f64)>,
    pub lock_x: bool,
    pub lock_y: bool,
}

impl Default for ResizeConstraints {
    fn default() -> Self {
        Self {
            min_size: (4.0, 4.0),
            max_size: (f64::INFINITY, f64::INFINITY),
            aspect_ratio: None,
            snap_step: None,
            lock_x: false,
            lock_y: false,
        }
    }
}

/// Anchor-based universal resize controller (zero accumulated rounding drift).
#[derive(Clone, Debug, PartialEq)]
pub struct ResizeController<Id> {
    pub target_id: Id,
    pub initial_bounds: LogicalRect,
    pub current_bounds: LogicalRect,
    pub edge: ResizeEdge,
    pub start_pointer: LogicalPoint,
    pub grab_offset: (f64, f64),
    pub constraints: ResizeConstraints,
    pub geometry_revision: u64,
    pub active: bool,
}

impl<Id: Copy> ResizeController<Id> {
    pub fn begin(
        target_id: Id,
        initial_bounds: LogicalRect,
        edge: ResizeEdge,
        start_pointer: LogicalPoint,
        constraints: ResizeConstraints,
        geometry_revision: u64,
    ) -> Self {
        let grab_offset = (
            start_pointer.x.0 - initial_bounds.origin.x.0,
            start_pointer.y.0 - initial_bounds.origin.y.0,
        );
        Self {
            target_id,
            initial_bounds,
            current_bounds: initial_bounds,
            edge,
            start_pointer,
            grab_offset,
            constraints,
            geometry_revision,
            active: true,
        }
    }

    #[inline]
    fn snap_val(val: f64, step: Option<f64>) -> f64 {
        match step {
            Some(s) if s > 0.0 && s.is_finite() => (val / s).round() * s,
            _ => val,
        }
    }

    /// Recompute bounds strictly from `initial_bounds` and `(pointer - start_pointer)`.
    pub fn update(&mut self, pointer: LogicalPoint, bypass_snap: bool) -> LogicalRect {
        if !self.active {
            return self.current_bounds;
        }
        let dx = if self.constraints.lock_x {
            0.0
        } else {
            pointer.x.0 - self.start_pointer.x.0
        };
        let dy = if self.constraints.lock_y {
            0.0
        } else {
            pointer.y.0 - self.start_pointer.y.0
        };

        let mut x0 = self.initial_bounds.origin.x.0;
        let mut y0 = self.initial_bounds.origin.y.0;
        let mut x1 = x0 + self.initial_bounds.size.width.0;
        let mut y1 = y0 + self.initial_bounds.size.height.0;

        let min_w = self.constraints.min_size.0.max(1.0);
        let min_h = self.constraints.min_size.1.max(1.0);
        let max_w = self.constraints.max_size.0.max(min_w);
        let max_h = self.constraints.max_size.1.max(min_h);
        let snap_x = if bypass_snap { None } else { self.constraints.snap_step.map(|s| s.0) };
        let snap_y = if bypass_snap { None } else { self.constraints.snap_step.map(|s| s.1) };

        if self.edge.adjusts_left() {
            let candidate = if dx == 0.0 { x0 } else { Self::snap_val(x0 + dx, snap_x) };
            x0 = candidate.clamp(x1 - max_w, x1 - min_w);
        } else if self.edge.adjusts_right() {
            let candidate = if dx == 0.0 { x1 } else { Self::snap_val(x1 + dx, snap_x) };
            x1 = candidate.clamp(x0 + min_w, x0 + max_w);
        }

        if self.edge.adjusts_top() {
            let candidate = if dy == 0.0 { y0 } else { Self::snap_val(y0 + dy, snap_y) };
            y0 = candidate.clamp(y1 - max_h, y1 - min_h);
        } else if self.edge.adjusts_bottom() {
            let candidate = if dy == 0.0 { y1 } else { Self::snap_val(y1 + dy, snap_y) };
            y1 = candidate.clamp(y0 + min_h, y0 + max_h);
        }

        if let Some(ratio) = self.constraints.aspect_ratio.filter(|r| *r > 0.0 && r.is_finite()) {
            let w = (x1 - x0).max(min_w);
            let h = (w / ratio).clamp(min_h, max_h);
            if self.edge.adjusts_top() {
                y0 = y1 - h;
            } else {
                y1 = y0 + h;
            }
        }

        self.current_bounds = rect(x0, y0, (x1 - x0).max(min_w), (y1 - y0).max(min_h));
        self.current_bounds
    }

    pub fn cancel(&mut self) -> LogicalRect {
        self.active = false;
        self.current_bounds = self.initial_bounds;
        self.initial_bounds
    }

    pub fn commit(mut self) -> (Id, LogicalRect, LogicalRect) {
        self.active = false;
        (self.target_id, self.initial_bounds, self.current_bounds)
    }
}

#[cfg(test)]
mod resize_tests {
    use super::*;

    #[test]
    fn resize_controller_zero_drift_reversibility_and_clamp() {
        let initial = rect(100.0, 50.0, 200.0, 40.0);
        let constraints = ResizeConstraints {
            min_size: (20.0, 10.0),
            max_size: (350.0, 120.0),
            snap_step: Some((10.0, 5.0)),
            ..Default::default()
        };
        for edge in ResizeEdge::ALL {
            let mut ctrl = ResizeController::begin(
                7u64,
                initial,
                edge,
                LogicalPoint::new(200.0, 70.0),
                constraints,
                1,
            );
            // Oscillate pointer many times, then return to exact start -> must restore initial bounds
            for step in 1..=50 {
                let px = 200.0 + ((step % 7) as f64 - 3.0) * 13.7;
                let py = 70.0 + ((step % 5) as f64 - 2.0) * 9.3;
                let b = ctrl.update(LogicalPoint::new(px, py), false);
                assert!(b.size.width.0 >= 20.0 && b.size.width.0 <= 350.0);
                assert!(b.size.height.0 >= 10.0 && b.size.height.0 <= 120.0);
            }
            let restored = ctrl.update(LogicalPoint::new(200.0, 70.0), false);
            assert_eq!(restored, initial, "Edge {edge:?} drifted on return");

            // Extreme inward drag must clamp without flipping opposite edge
            let extreme = ctrl.update(LogicalPoint::new(-5000.0, -5000.0), true);
            assert!(extreme.size.width.0 >= 20.0);
            assert!(extreme.size.height.0 >= 10.0);
            assert_eq!(ctrl.cancel(), initial);
        }
    }

    #[test]
    fn layout_snapshot_resolves_short_objects_clipping_and_z_order() {
        let dpi = DpiScale::new(1.25).unwrap();
        let viewport = rect(0.0, 0.0, 1000.0, 600.0);
        let mut snap = LayoutSnapshot::new(viewport, (0.0, 0.0), (1.0, 1.0), dpi, 42);
        // Short object 10px wide: center Move zone must remain accessible
        snap.push(LayoutObject {
            id: 1u64,
            bounds: rect(100.0, 50.0, 10.0, 30.0),
            visible_bounds: rect(100.0, 50.0, 10.0, 30.0),
            clip_rect: Some(rect(50.0, 0.0, 900.0, 600.0)),
            z_order: 1,
            zones: ResizeZoneConfig::default(),
        });
        let (center_hit, reason) = snap.hit_test(LogicalPoint::new(105.0, 65.0)).unwrap();
        assert_eq!(center_hit.target_id, 1);
        assert_eq!(center_hit.action, InteractionAction::Move);
        assert_eq!(reason, ConflictReason::MinimumCenterPreserved);

        // Outside clip_rect -> None
        snap.push(LayoutObject {
            id: 2u64,
            bounds: rect(10.0, 50.0, 30.0, 30.0),
            visible_bounds: rect(10.0, 50.0, 30.0, 30.0),
            clip_rect: Some(rect(50.0, 0.0, 900.0, 600.0)),
            z_order: 2,
            zones: ResizeZoneConfig::default(),
        });
        assert!(snap.hit_test(LogicalPoint::new(20.0, 65.0)).is_none());
    }
}

/// Explicit input isolation policy for a panel or overlay layer.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum InputIsolationMode {
    /// Occludes all underlying layers within its bounds (including empty background).
    #[default]
    Block,
    /// Decorative/transparent overlay; events and hover pass through to underlying layers.
    PassThrough,
    /// Modal dialog/overlay; isolates the entire underlying UI from pointer & wheel input.
    Modal,
}

/// Interactive surface registered in `EventRouter`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InputSurface<Id> {
    pub id: Id,
    pub label: &'static str,
    pub bounds: LogicalRect,
    pub clip_rect: Option<LogicalRect>,
    pub z_order: u32,
    pub mode: InputIsolationMode,
    pub default_cursor: CursorKind,
}

/// Result of routing an input event through `EventRouter`.
#[derive(Clone, Debug, PartialEq)]
pub struct RouteOutcome<Id> {
    pub top_layer: &'static str,
    pub recipient: &'static str,
    pub owner_id: Option<Id>,
    pub mode: InputIsolationMode,
    pub cursor_owner: &'static str,
    pub cursor: CursorKind,
    pub blocked_reason: Option<String>,
    pub allows_underlying: bool,
}

/// Centralized Z-order + clipping + isolation router for EvertyUI panels and modals.
#[derive(Clone, Debug, Default)]
pub struct EventRouter<Id> {
    surfaces: Vec<InputSurface<Id>>,
}

impl<Id: Copy + Eq> EventRouter<Id> {
    pub fn new() -> Self {
        Self {
            surfaces: Vec::new(),
        }
    }

    pub fn push(&mut self, surface: InputSurface<Id>) {
        self.surfaces.push(surface);
    }

    pub fn surfaces(&self) -> &[InputSurface<Id>] {
        &self.surfaces
    }

    /// Route `pos` through registered surfaces in descending `z_order`.
    /// Active pointer capture always keeps its current owner until completion/cancellation.
    pub fn route(
        &self,
        pos: LogicalPoint,
        capture_owner: Option<(Id, &'static str, CursorKind)>,
    ) -> RouteOutcome<Id> {
        if let Some((owner_id, label, cursor)) = capture_owner {
            return RouteOutcome {
                top_layer: label,
                recipient: label,
                owner_id: Some(owner_id),
                mode: InputIsolationMode::Block,
                cursor_owner: label,
                cursor,
                blocked_reason: Some(format!("ActivePointerCapture({label})")),
                allows_underlying: false,
            };
        }

        let mut sorted: Vec<&InputSurface<Id>> = self.surfaces.iter().collect();
        sorted.sort_by(|a, b| b.z_order.cmp(&a.z_order));

        let mut top_layer = "Window";
        for surface in &sorted {
            if surface.mode == InputIsolationMode::Modal {
                let inside = surface.bounds.contains(pos);
                return RouteOutcome {
                    top_layer: surface.label,
                    recipient: surface.label,
                    owner_id: Some(surface.id),
                    mode: InputIsolationMode::Modal,
                    cursor_owner: surface.label,
                    cursor: surface.default_cursor,
                    blocked_reason: Some(if inside {
                        format!("ModalIsolation({})", surface.label)
                    } else {
                        format!("ModalBackdropIsolation({})", surface.label)
                    }),
                    allows_underlying: false,
                };
            }
            if !surface.bounds.contains(pos) {
                continue;
            }
            if let Some(clip) = surface.clip_rect {
                if !clip.contains(pos) {
                    continue;
                }
            }
            if top_layer == "Window" {
                top_layer = surface.label;
            }
            match surface.mode {
                InputIsolationMode::PassThrough => continue,
                InputIsolationMode::Block => {
                    return RouteOutcome {
                        top_layer,
                        recipient: surface.label,
                        owner_id: Some(surface.id),
                        mode: InputIsolationMode::Block,
                        cursor_owner: surface.label,
                        cursor: surface.default_cursor,
                        blocked_reason: None,
                        allows_underlying: false,
                    };
                }
                InputIsolationMode::Modal => unreachable!(),
            }
        }

        RouteOutcome {
            top_layer,
            recipient: "Window",
            owner_id: None,
            mode: InputIsolationMode::PassThrough,
            cursor_owner: "Window",
            cursor: CursorKind::Select,
            blocked_reason: None,
            allows_underlying: true,
        }
    }
}

#[cfg(test)]
mod routing_tests {
    use super::*;

    #[test]
    fn event_router_isolates_modal_occludes_panels_and_preserves_capture() {
        let mut router = EventRouter::new();
        router.push(InputSurface {
            id: 1u64,
            label: "Arrangement",
            bounds: rect(0.0, 74.0, 1200.0, 500.0),
            clip_rect: None,
            z_order: 10,
            mode: InputIsolationMode::Block,
            default_cursor: CursorKind::Draw,
        });
        router.push(InputSurface {
            id: 2u64,
            label: "MixerDock",
            bounds: rect(0.0, 420.0, 1200.0, 380.0),
            clip_rect: None,
            z_order: 50,
            mode: InputIsolationMode::Block,
            default_cursor: CursorKind::Select,
        });
        router.push(InputSurface {
            id: 3u64,
            label: "TooltipOverlay",
            bounds: rect(0.0, 0.0, 1200.0, 800.0),
            clip_rect: None,
            z_order: 90,
            mode: InputIsolationMode::PassThrough,
            default_cursor: CursorKind::Select,
        });

        // Over MixerDock empty area -> MixerDock owns event & cursor (never Arrangement Draw cursor!)
        let over_mixer = router.route(LogicalPoint::new(300.0, 480.0), None);
        assert_eq!(over_mixer.recipient, "MixerDock");
        assert_eq!(over_mixer.cursor, CursorKind::Select);

        // Over Arrangement above MixerDock -> Arrangement owns event & cursor
        let over_arr = router.route(LogicalPoint::new(300.0, 200.0), None);
        assert_eq!(over_arr.recipient, "Arrangement");
        assert_eq!(over_arr.cursor, CursorKind::Draw);

        // Active capture stays locked on Arrangement even when pointer crosses into MixerDock
        let captured = router.route(
            LogicalPoint::new(300.0, 520.0),
            Some((1, "Arrangement", CursorKind::ResizeRight)),
        );
        assert_eq!(captured.recipient, "Arrangement");
        assert_eq!(captured.cursor, CursorKind::ResizeRight);

        // Modal dialog isolates entire UI regardless of coordinates
        router.push(InputSurface {
            id: 4u64,
            label: "SettingsModal",
            bounds: rect(200.0, 100.0, 500.0, 400.0),
            clip_rect: None,
            z_order: 1000,
            mode: InputIsolationMode::Modal,
            default_cursor: CursorKind::Select,
        });
        let modal = router.route(LogicalPoint::new(50.0, 200.0), None);
        assert_eq!(modal.recipient, "SettingsModal");
        assert_eq!(modal.mode, InputIsolationMode::Modal);
        assert!(modal.blocked_reason.is_some());

        // Stacked nested modal at higher z_order becomes top recipient
        router.push(InputSurface {
            id: 5u64,
            label: "AutomationBrowserModal",
            bounds: rect(240.0, 140.0, 420.0, 320.0),
            clip_rect: None,
            z_order: 1001,
            mode: InputIsolationMode::Modal,
            default_cursor: CursorKind::Select,
        });
        let nested = router.route(LogicalPoint::new(50.0, 200.0), None);
        assert_eq!(nested.top_layer, "AutomationBrowserModal");
        assert_eq!(nested.recipient, "AutomationBrowserModal");
        assert!(!nested.allows_underlying);
    }

    #[test]
    fn coord_frame_roundtrips_across_nested_panels_fractional_dpi_and_negative_monitors() {
        // Multi-monitor negative coordinates + 125%/150%/175%/200% fractional DPI.
        let win_origin = ScreenPoint::new(-2560.0, -2400.0);
        for factor in [1.0, 1.25, 1.5, 1.75, 2.0] {
            let dpi = DpiScale::new(factor).unwrap();
            let root = CoordFrame::new(
                "MainWindow",
                win_origin,
                dpi,
                rect(0.0, 0.0, 1440.0, 900.0),
            );
            let dock = root.child(
                "LowerDock",
                rect(224.0, 480.0, 1000.0, 380.0),
                WidgetPoint::ZERO,
                (0.0, 0.0),
                (1.0, 1.0),
                (0.0, 0.0),
            );
            let piano_canvas = dock.child(
                "PianoRoll",
                rect(0.0, 28.0, 1000.0, 352.0),
                WidgetPoint::new(64.0, 38.0),
                (120.0, 450.0),
                (0.25, 18.0),
                (480.0, 0.0),
            );
            let musical = MusicalPoint::new(1920.0, 60.0);
            let win = piano_canvas.musical_to_window(musical);
            let scr = piano_canvas.window_to_screen(win);
            assert!(scr.x.0 < 0.0 && scr.y.0 < 0.0, "must preserve negative monitor space");
            let win_back = piano_canvas.screen_to_window(scr);
            assert!((win_back.x.0 - win.x.0).abs() < 1e-6);
            assert!((win_back.y.0 - win.y.0).abs() < 1e-6);
            let musical_back = piano_canvas.window_to_musical(win_back);
            assert!((musical_back.tick - musical.tick).abs() < 1e-6);
            assert!((musical_back.value - musical.value).abs() < 1e-6);
        }
    }
}

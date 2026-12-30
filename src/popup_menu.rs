//! Floating overlay popup menu for EvertyUI.
//!
//! Renders strictly in `PaintLayer::Popup` without ever altering layout,
//! viewport geometry, or underlying content dimensions.

use std::sync::Arc;

use crate::materials::SurfaceMaterial;
use crate::{
    anchored_placement, DesignTokens, FontFamily, FontWeight, HitRegion, IconId, InputEvent, Key,
    LogicalPoint, LogicalPx, LogicalRect, LogicalSize, MouseButton, PaintBuilder, PaintLayer,
    TextStyle, TextSystem, WidgetId,
};

pub const DEFAULT_POPUP_MENU_WIDTH: f64 = 264.0;
pub const POPUP_MENU_PADDING: f64 = 8.0;
pub const POPUP_MENU_ITEM_HEIGHT: f64 = 38.0;
pub const POPUP_MENU_SEPARATOR_HEIGHT: f64 = 9.0;
pub const POPUP_MENU_ICON_SIZE: f64 = 18.0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PopupMenuItem {
    Action {
        id: u32,
        label: String,
        icon: Option<IconId>,
        shortcut: Option<String>,
        active: bool,
        disabled: bool,
    },
    Separator,
}

impl PopupMenuItem {
    pub fn action(id: u32, label: impl Into<String>) -> Self {
        Self::Action {
            id,
            label: label.into(),
            icon: None,
            shortcut: None,
            active: false,
            disabled: false,
        }
    }

    pub fn with_icon(mut self, icon: IconId) -> Self {
        if let Self::Action { icon: slot, .. } = &mut self {
            *slot = Some(icon);
        }
        self
    }

    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        if let Self::Action { shortcut: slot, .. } = &mut self {
            *slot = Some(shortcut.into());
        }
        self
    }

    pub fn with_active(mut self, is_active: bool) -> Self {
        if let Self::Action { active, .. } = &mut self {
            *active = is_active;
        }
        self
    }

    pub fn with_disabled(mut self, is_disabled: bool) -> Self {
        if let Self::Action { disabled, .. } = &mut self {
            *disabled = is_disabled;
        }
        self
    }

    pub fn is_selectable(&self) -> bool {
        matches!(self, Self::Action { disabled: false, .. })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopupMenuEvent {
    None,
    Hovered(Option<usize>),
    Selected(u32),
    Dismissed,
}

#[derive(Clone, Debug, Default)]
pub struct PopupMenuState {
    pub open: bool,
    pub anchor: LogicalRect,
    pub highlighted: Option<usize>,
    pub pointer: LogicalPoint,
}

impl PopupMenuState {
    pub fn toggle(&mut self, anchor: LogicalRect) {
        if self.open {
            self.close();
        } else {
            self.open(anchor);
        }
    }

    pub fn open(&mut self, anchor: LogicalRect) {
        self.open = true;
        self.anchor = anchor;
        self.highlighted = None;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.highlighted = None;
    }
}

#[derive(Clone, Debug)]
pub struct PopupMenu {
    pub width: f64,
    pub items: Vec<PopupMenuItem>,
}

impl PopupMenu {
    pub fn new(items: Vec<PopupMenuItem>) -> Self {
        Self {
            width: DEFAULT_POPUP_MENU_WIDTH,
            items,
        }
    }

    pub fn with_width(mut self, width: f64) -> Self {
        self.width = width.clamp(250.0, 280.0);
        self
    }

    pub fn content_size(&self) -> LogicalSize {
        let mut height = POPUP_MENU_PADDING * 2.0;
        for item in &self.items {
            height += match item {
                PopupMenuItem::Action { .. } => POPUP_MENU_ITEM_HEIGHT,
                PopupMenuItem::Separator => POPUP_MENU_SEPARATOR_HEIGHT,
            };
        }
        LogicalSize::new(self.width, height)
    }

    pub fn menu_rect(&self, anchor: LogicalRect, viewport: LogicalSize) -> LogicalRect {
        anchored_placement(
            anchor,
            self.content_size(),
            LogicalRect::from_xywh(0.0, 0.0, viewport.width.0, viewport.height.0),
            4.0,
        )
    }

    pub fn item_rects(&self, menu_rect: LogicalRect) -> Vec<(usize, LogicalRect)> {
        let mut out = Vec::with_capacity(self.items.len());
        let mut y = menu_rect.top() + POPUP_MENU_PADDING;
        let inner_x = menu_rect.left() + POPUP_MENU_PADDING;
        let inner_w = (menu_rect.size.width.0 - POPUP_MENU_PADDING * 2.0).max(0.0);
        for (idx, item) in self.items.iter().enumerate() {
            let h = match item {
                PopupMenuItem::Action { .. } => POPUP_MENU_ITEM_HEIGHT,
                PopupMenuItem::Separator => POPUP_MENU_SEPARATOR_HEIGHT,
            };
            out.push((idx, LogicalRect::from_xywh(inner_x, y, inner_w, h)));
            y += h;
        }
        out
    }

    /// Handle input while the popup menu is open. Returns `(consumed, event)`.
    /// Local overlay events are always consumed when inside the menu or on Escape/outside-click,
    /// preventing input leakage to underlying content.
    pub fn handle_event(
        &self,
        state: &mut PopupMenuState,
        event: &InputEvent,
        viewport: LogicalSize,
    ) -> (bool, PopupMenuEvent) {
        if !state.open {
            return (false, PopupMenuEvent::None);
        }
        let rect = self.menu_rect(state.anchor, viewport);
        match event {
            InputEvent::WindowFocused(false) => {
                state.close();
                (true, PopupMenuEvent::Dismissed)
            }
            InputEvent::Key {
                key,
                pressed: true,
                ..
            } => match key {
                Key::Escape => {
                    state.close();
                    (true, PopupMenuEvent::Dismissed)
                }
                Key::ArrowDown => {
                    state.highlighted = self.step_selection(state.highlighted, 1);
                    (true, PopupMenuEvent::Hovered(state.highlighted))
                }
                Key::ArrowUp => {
                    state.highlighted = self.step_selection(state.highlighted, -1);
                    (true, PopupMenuEvent::Hovered(state.highlighted))
                }
                Key::Home => {
                    state.highlighted = self.first_selectable();
                    (true, PopupMenuEvent::Hovered(state.highlighted))
                }
                Key::End => {
                    state.highlighted = self.last_selectable();
                    (true, PopupMenuEvent::Hovered(state.highlighted))
                }
                Key::Enter | Key::Space => {
                    if let Some(idx) = state.highlighted {
                        if let Some(PopupMenuItem::Action {
                            id,
                            disabled: false,
                            ..
                        }) = self.items.get(idx)
                        {
                            let action_id = *id;
                            state.close();
                            return (true, PopupMenuEvent::Selected(action_id));
                        }
                    }
                    (true, PopupMenuEvent::None)
                }
                _ => (true, PopupMenuEvent::None),
            },
            InputEvent::PointerMoved(position) => {
                state.pointer = *position;
                if rect.contains(*position) {
                    let hit = self.hit_item(rect, *position);
                    if hit != state.highlighted {
                        state.highlighted = hit;
                        return (true, PopupMenuEvent::Hovered(hit));
                    }
                    (true, PopupMenuEvent::None)
                } else {
                    if state.highlighted.is_some() {
                        state.highlighted = None;
                        return (true, PopupMenuEvent::Hovered(None));
                    }
                    (true, PopupMenuEvent::None)
                }
            }
            InputEvent::PointerDown(MouseButton::Primary) => {
                let position = state.pointer;
                if !rect.contains(position) {
                    state.close();
                    return (true, PopupMenuEvent::Dismissed);
                }
                if let Some(idx) = self.hit_item(rect, position) {
                    if let Some(PopupMenuItem::Action {
                        id,
                        disabled: false,
                        ..
                    }) = self.items.get(idx)
                    {
                        let action_id = *id;
                        state.close();
                        return (true, PopupMenuEvent::Selected(action_id));
                    }
                }
                (true, PopupMenuEvent::None)
            }
            InputEvent::PointerCancel => {
                state.close();
                (true, PopupMenuEvent::Dismissed)
            }
            InputEvent::PointerDown(_) | InputEvent::PointerUp(_) | InputEvent::Wheel { .. }
            | InputEvent::Key { .. } | InputEvent::Text(_) | InputEvent::Ime(_)
            | InputEvent::ModifiersChanged(_) => (true, PopupMenuEvent::None),
            _ => (false, PopupMenuEvent::None),
        }
    }

    pub fn paint(
        &self,
        state: &PopupMenuState,
        viewport: LogicalSize,
        tokens: &DesignTokens,
        decorative_effects: bool,
        text_system: &mut TextSystem,
        builder: &mut PaintBuilder,
        hit_regions: &mut Vec<HitRegion>,
        base_widget_id: u64,
    ) {
        if !state.open {
            return;
        }
        let rect = self.menu_rect(state.anchor, viewport);
        builder.set_layer(PaintLayer::Popup);
        let order = builder.paint_order();
        hit_regions.push(HitRegion {
            id: WidgetId(base_widget_id),
            rect,
            layer: PaintLayer::Popup,
            paint_order: order,
            enabled: true,
            focusable: true,
            cursor: crate::CursorIcon::Default,
        });

        SurfaceMaterial::popup(tokens).paint(builder, rect, decorative_effects);

        let text_style = TextStyle {
            family: FontFamily::SansSerif,
            weight: FontWeight::Regular,
            italic: false,
            font_size: LogicalPx(13.5),
            line_height: LogicalPx(18.0),
        };
        let shortcut_style = TextStyle {
            family: FontFamily::SansSerif,
            weight: FontWeight::Regular,
            italic: false,
            font_size: LogicalPx(11.5),
            line_height: LogicalPx(16.0),
        };

        for (idx, item_rect) in self.item_rects(rect) {
            match &self.items[idx] {
                PopupMenuItem::Separator => {
                    let line_y = item_rect.top() + item_rect.size.height.0 * 0.5;
                    builder.fill_rect(
                        LogicalRect::from_xywh(
                            item_rect.left() + 6.0,
                            line_y,
                            (item_rect.size.width.0 - 12.0).max(0.0),
                            1.0,
                        ),
                        tokens.border_subtle,
                        0.0,
                    );
                }
                PopupMenuItem::Action {
                    label,
                    icon,
                    shortcut,
                    active,
                    disabled,
                    ..
                } => {
                    let hovered = state.highlighted == Some(idx) && !disabled;
                    if hovered {
                        builder.fill_rect(item_rect, tokens.surface_hover, 8.0);
                    } else if *active {
                        builder.fill_rect(item_rect, tokens.accent_deep.with_opacity(0.45), 8.0);
                    }

                    let fg = if *disabled {
                        tokens.text_muted
                    } else if *active {
                        tokens.accent_hover
                    } else {
                        tokens.text_primary
                    };

                    let mut text_x = item_rect.left() + 12.0;
                    if let Some(icon_id) = icon {
                        let icon_y =
                            item_rect.top() + (item_rect.size.height.0 - POPUP_MENU_ICON_SIZE) * 0.5;
                        builder.icon(
                            *icon_id,
                            LogicalRect::from_xywh(
                                text_x,
                                icon_y,
                                POPUP_MENU_ICON_SIZE,
                                POPUP_MENU_ICON_SIZE,
                            ),
                            fg,
                        );
                        text_x += POPUP_MENU_ICON_SIZE + 10.0;
                    }

                    let max_w = (item_rect.right() - text_x - 12.0).max(16.0);
                    let layout = Arc::new(text_system.shape(label, &text_style, Some(LogicalPx(max_w))));
                    let text_y =
                        item_rect.top() + (item_rect.size.height.0 - layout.metrics.size.height.0) * 0.5;
                    builder.text(LogicalPoint::new(text_x, text_y), layout, fg);

                    if let Some(sc) = shortcut {
                        let sc_layout =
                            Arc::new(text_system.shape(sc, &shortcut_style, Some(LogicalPx(80.0))));
                        let sc_x = item_rect.right() - 12.0 - sc_layout.metrics.size.width.0;
                        let sc_y = item_rect.top()
                            + (item_rect.size.height.0 - sc_layout.metrics.size.height.0) * 0.5;
                        builder.text(LogicalPoint::new(sc_x, sc_y), sc_layout, tokens.text_muted);
                    }
                }
            }
        }
    }

    fn hit_item(&self, menu_rect: LogicalRect, pos: LogicalPoint) -> Option<usize> {
        for (idx, rect) in self.item_rects(menu_rect) {
            if rect.contains(pos) && self.items[idx].is_selectable() {
                return Some(idx);
            }
        }
        None
    }

    fn first_selectable(&self) -> Option<usize> {
        self.items.iter().position(PopupMenuItem::is_selectable)
    }

    fn last_selectable(&self) -> Option<usize> {
        self.items.iter().rposition(PopupMenuItem::is_selectable)
    }

    fn step_selection(&self, current: Option<usize>, delta: i32) -> Option<usize> {
        if self.items.is_empty() {
            return None;
        }
        let len = self.items.len() as i32;
        let mut idx = match current {
            Some(c) => (c as i32 + delta).rem_euclid(len),
            None => {
                if delta >= 0 {
                    0
                } else {
                    len - 1
                }
            }
        };
        for _ in 0..self.items.len() {
            if self.items[idx as usize].is_selectable() {
                return Some(idx as usize);
            }
            idx = (idx + delta).rem_euclid(len);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Modifiers;

    fn sample_menu() -> PopupMenu {
        PopupMenu::new(vec![
            PopupMenuItem::action(1, "Главная"),
            PopupMenuItem::action(2, "Адресная книга"),
            PopupMenuItem::Separator,
            PopupMenuItem::action(3, "Настройки"),
        ])
    }

    #[test]
    fn keyboard_navigation_skips_separators_and_activates_on_enter() {
        let menu = sample_menu();
        let viewport = LogicalSize::new(1280.0, 800.0);
        let mut state = PopupMenuState::default();
        state.open(LogicalRect::from_xywh(12.0, 44.0, 160.0, 32.0));

        let (_, _) = menu.handle_event(
            &mut state,
            &InputEvent::Key {
                key: Key::ArrowDown,
                pressed: true,
                modifiers: Modifiers::default(),
            },
            viewport,
        );
        assert_eq!(state.highlighted, Some(0));

        let (_, _) = menu.handle_event(
            &mut state,
            &InputEvent::Key {
                key: Key::ArrowDown,
                pressed: true,
                modifiers: Modifiers::default(),
            },
            viewport,
        );
        assert_eq!(state.highlighted, Some(1));

        // Skips Separator at index 2 -> lands on index 3
        let (_, _) = menu.handle_event(
            &mut state,
            &InputEvent::Key {
                key: Key::ArrowDown,
                pressed: true,
                modifiers: Modifiers::default(),
            },
            viewport,
        );
        assert_eq!(state.highlighted, Some(3));

        let (consumed, ev) = menu.handle_event(
            &mut state,
            &InputEvent::Key {
                key: Key::Enter,
                pressed: true,
                modifiers: Modifiers::default(),
            },
            viewport,
        );
        assert!(consumed);
        assert_eq!(ev, PopupMenuEvent::Selected(3));
        assert!(!state.open);
    }

    #[test]
    fn outside_click_escape_and_focus_loss_dismiss_menu() {
        let menu = sample_menu();
        let viewport = LogicalSize::new(1280.0, 800.0);
        let mut state = PopupMenuState::default();

        // Escape
        state.open(LogicalRect::from_xywh(12.0, 44.0, 160.0, 32.0));
        let (consumed, ev) = menu.handle_event(
            &mut state,
            &InputEvent::Key {
                key: Key::Escape,
                pressed: true,
                modifiers: Modifiers::default(),
            },
            viewport,
        );
        assert!(consumed && ev == PopupMenuEvent::Dismissed && !state.open);

        // Outside click
        state.open(LogicalRect::from_xywh(12.0, 44.0, 160.0, 32.0));
        let _ = menu.handle_event(
            &mut state,
            &InputEvent::PointerMoved(LogicalPoint::new(900.0, 500.0)),
            viewport,
        );
        let (consumed, ev) = menu.handle_event(
            &mut state,
            &InputEvent::PointerDown(MouseButton::Primary),
            viewport,
        );
        assert!(consumed && ev == PopupMenuEvent::Dismissed && !state.open);

        // Focus loss
        state.open(LogicalRect::from_xywh(12.0, 44.0, 160.0, 32.0));
        let (consumed, ev) = menu.handle_event(
            &mut state,
            &InputEvent::WindowFocused(false),
            viewport,
        );
        assert!(consumed && ev == PopupMenuEvent::Dismissed && !state.open);
    }
}

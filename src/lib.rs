//! Small, cross-platform UI foundation for Everty desktop products.
//!
//! This crate deliberately contains no session, protocol, filesystem, settings,
//! or product business logic. The initial foundation provides unit-aware
//! geometry, centralized logical/physical conversion, and shared visual tokens.
//! Platform integration and widgets are added in later, separately verified
//! layers.

#![forbid(unsafe_code)]

pub mod cursor;
pub mod decorative_assets;
pub mod dialog;
pub mod dpi;
pub mod geometry;
mod highlight;
pub mod input;
pub mod interaction;
pub mod item_scrollbar;
pub mod layout;
pub mod materials;
pub mod platform;
pub mod popup;
pub mod popup_menu;
pub mod renderer;
pub mod scroll;
pub mod semantics;
pub mod split_pane;
pub mod text;
pub mod text_field;
pub mod theme;
pub mod tooltip;
pub mod virtual_list;
pub mod widgets;
pub mod window;
pub mod workspace_chrome;

pub use cursor::{CursorKind, CursorSizeBucket};
pub use decorative_assets::{
    CachedDecorativeTexture, DecorativeAssetCache, DecorativeAssetId, MAX_DECORATIVE_CACHE_BYTES,
};
pub use dialog::{ConfirmChoice, ConfirmationDialog, Dialog, DialogAction};
pub use dpi::{DpiScale, DpiScaleError};
pub use geometry::{
    CanvasPoint, Constraints, Insets, LogicalPoint, LogicalPx, LogicalRect, LogicalSize,
    MusicalPoint, PhysicalPoint, PhysicalPx, PhysicalRect, PhysicalSize, ScreenPoint, ScreenRect,
    WidgetPoint, WindowPoint,
};
pub use highlight::ItemHighlights;
pub use input::{
    resolve_cursor, ClickTracker, FocusManager, HitRegion, ImeEvent, InputEvent, InputState, Key,
    Modifiers, MouseButton, RoutedEvent, WidgetId,
};
pub use interaction::{
    paint_interaction_debug_overlay, split_horizontal_zones, CaptureFinish, ConflictReason,
    CoordFrame, EventRouter, HitResult, InputIsolationMode, InputSurface, InteractionAction,
    InteractionDebugSnapshot, InteractionEngine, InteractionState, LayoutObject, LayoutSnapshot,
    PointerCapture, ResizeConstraints, ResizeController, ResizeEdge, ResizeZoneConfig,
    RouteOutcome, ViewportTransform, DEFAULT_DRAG_THRESHOLD_PX,
};
pub use item_scrollbar::ItemScrollbar;
pub use layout::{
    layout, Alignment, FlexChild, LayoutBox, LayoutId, LayoutKind, LayoutNode, LayoutResult,
    MainAxis,
};
pub use materials::{GradientDirection, LinearGradient, SoftGlassParams, SurfaceMaterial};
pub use popup::{
    anchored_placement, PopupEventResult, PopupId, PopupManager, PopupPointerResult, PopupState,
};
pub use popup_menu::{
    PopupMenu, PopupMenuEvent, PopupMenuItem, PopupMenuState, DEFAULT_POPUP_MENU_WIDTH,
    POPUP_MENU_ICON_SIZE, POPUP_MENU_ITEM_HEIGHT, POPUP_MENU_PADDING,
};
pub use renderer::{
    logical_viewport, raster_rect, BitmapIcon, IconId, LogicalPxValue, PaintBuilder, PaintCommand,
    PaintError, PaintLayer, PaintList, PaintOp, Renderer, Rgba8Renderer,
};
pub use scroll::{
    scrollbar_thumb, ScrollAction, ScrollArea, ScrollAreaLayout, ScrollAxis, ScrollbarController,
    ScrollState,
};
pub use semantics::{SemanticNode, SemanticRole, SemanticTree};
pub use split_pane::{SplitPane, SplitPaneLayout};
pub use text::{
    FontFamily, FontUsage, FontWeight, GlyphCacheStats, GlyphImage, PositionedGlyph, TextLayout,
    TextMetrics, TextStyle, TextSystem,
};
pub use text_field::{
    caret_visible, Clipboard, Movement, TextDisplayMode, TextEdit, TextField,
};
pub use theme::{Color, DesignTokens, Theme, ThemeColors, ThemeMetrics, TypographyScale};
pub use tooltip::{TooltipManager, TooltipPlacement, TooltipTarget};
pub use virtual_list::{ItemId, KeyedSelection, VirtualList};
pub use widgets::{
    step_hover_transition, Button, ButtonState, ButtonVariant, CheckState, Checkbox,
    HorizontalTextAlign, IconButton, Label, ParameterAction, ParameterControlKind,
    ParameterControlSpec, ParameterControlState, ParameterGesture, Switch, TabBar, TabEvent, TabItem, WidgetEvent,
};
pub use window::{
    CloseStage, CursorIcon, UiClock, UiWindow, WindowCloseHandler, WindowId, WindowMetricsChange,
    WindowRegistry, WindowState,
};
pub use workspace_chrome::{
    ComputedTabRect, SessionIndicator, TabBarLayout, TitleBarAction, TitleBarDragOutcome,
    TitleBarDragTracker, TitleBarLayout, WorkspacePlatform, WorkspaceTabBar, WorkspaceTabId,
    WorkspaceTabKind, WorkspaceTabSpec, WorkspaceTitleBar, MACOS_TRAFFIC_LIGHT_INSET,
    WORKSPACE_TAB_CLOSE_HIT_SIZE, WORKSPACE_TAB_GAP, WORKSPACE_TAB_HEIGHT,
    WORKSPACE_TAB_HOME_WIDTH, WORKSPACE_TAB_MIN_WIDTH, WORKSPACE_TAB_PREFERRED_WIDTH,
    WORKSPACE_TITLEBAR_HEIGHT,
};
pub use platform::runner::{
    compose_rgba_over_rgb, AppHandler, AppRunner, AppWindowContext, SoftPresenter, WindowConfig,
};
pub use platform::titlebar::{system_double_click_action, TitleBarDoubleClickAction};

/// Current crate version, useful to Gallery diagnostics without importing
/// package metadata at runtime.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Keep the shared toolkit independent of product code and OS-specific UI
/// branches. Native implementations, when needed, belong under `src/platform`.
#[cfg(test)]
mod boundary_tests {
    use std::path::{Path, PathBuf};

    fn rust_sources(directory: &Path, result: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(directory).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            let file_type = entry.file_type().unwrap();
            if file_type.is_dir() {
                rust_sources(&path, result);
            } else if file_type.is_file() && path.extension().is_some_and(|ext| ext == "rs") {
                result.push(path);
            }
        }
    }

    #[test]
    fn shared_source_has_no_product_dependencies_or_platform_conditionals() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let manifest = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
        assert!(!manifest.contains("evertydesk-core"));
        assert!(!manifest.contains("evertydesk-desktop-next"));
        // The toolkit stays independent of the retained GUI stack, the GPU
        // backend and the media/transport layers.
        for forbidden in [
            ["ic", "ed"].concat(),
            ["wg", "pu"].concat(),
            ["ev", "rt"].concat(),
            ["vali", "ure"].concat(),
            ["hb", "bu"].concat(),
        ] {
            assert!(
                !manifest.to_ascii_lowercase().contains(&forbidden),
                "everty-ui manifest must not mention {forbidden}"
            );
        }

        let source_root = root.join("src");
        let mut files = Vec::new();
        rust_sources(&source_root, &mut files);
        let os_marker = ["target", "_os"].concat();
        let family_marker = ["target", "_family"].concat();
        let core_crate = ["evertydesk", "_core"].concat();
        let desktop_crate = ["evertydesk", "_desktop_next"].concat();
        let transport_markers = [
            ["ev", "rt"].concat(),
            ["vali", "ure"].concat(),
            ["hb", "bu"].concat(),
        ];
        for file in files {
            let relative = file.strip_prefix(&source_root).unwrap();
            if relative
                .components()
                .next()
                .is_some_and(|component| component.as_os_str() == "platform")
            {
                continue;
            }

            let source = std::fs::read_to_string(&file).unwrap();
            assert!(
                !source.contains(&os_marker) && !source.contains(&family_marker),
                "platform conditional leaked into shared UI module: {}",
                relative.display()
            );
            assert!(
                !source.contains(&core_crate) && !source.contains(&desktop_crate),
                "product dependency leaked into shared UI module: {}",
                relative.display()
            );
            let lowered = source.to_ascii_lowercase();
            for marker in &transport_markers {
                assert!(
                    !lowered.contains(marker.as_str()),
                    "transport/codec dependency '{marker}' leaked into: {}",
                    relative.display()
                );
            }
        }
    }
}

//! Standalone software-rendered component gallery.
//! cargo run --example gallery
use everty_ui::*;
use std::sync::Arc;

struct Gallery {
    dark: bool,
    effects: bool,
    hovered: Option<WidgetId>,
    menu: PopupMenu,
    popup: PopupMenuState,
    value: f64,
    gesture: ParameterGesture,
    drag_start: f64,
    menu_anchor: LogicalRect,
    slider: LogicalRect,
}

const SPEC: ParameterControlSpec = ParameterControlSpec {
    kind: ParameterControlKind::Slider, min_value: 0.0, max_value: 100.0,
    default_value: 50.0, step: 5.0, fine_step: 1.0, reset_on_double_click: true,
};

fn rect(x: f64, y: f64, w: f64, h: f64) -> LogicalRect {
    LogicalRect::from_xywh(x, y, w.max(0.0), h.max(0.0))
}
fn text(b: &mut PaintBuilder, t: &mut TextSystem, x: f64, y: f64, s: &str, size: f64, color: Color) {
    let style = TextStyle { font_size: LogicalPx(size), line_height: LogicalPx(size * 1.35), ..TextStyle::default() };
    b.text(LogicalPoint::new(x, y), Arc::new(t.shape(s, &style, None)), color);
}
fn button(b: &mut PaintBuilder, t: &mut TextSystem, id: u64, r: LogicalRect, name: &str,
          theme: Theme, hovered: Option<WidgetId>) -> HitRegion {
    let button = Button::new(WidgetId(id), name);
    let order = b.paint_order();
    button.paint(r, ButtonState { hovered: hovered == Some(WidgetId(id)), pressed: false,
        focused: false, enabled: true }, t, theme, b);
    button.hit_region(r, PaintLayer::Content, order)
}
impl Gallery {
    fn apply(&mut self, action: ParameterAction) -> bool {
        match action {
            ParameterAction::Changed(v) | ParameterAction::ResetToDefault(v)
            | ParameterAction::Committed(v) | ParameterAction::Cancelled(v) => { self.value = v; true }
            _ => false,
        }
    }
}
impl AppHandler for Gallery {
    type UserEvent = ();
    fn on_input(&mut self, event: &InputEvent, ctx: &mut AppWindowContext<'_>) -> bool {
        self.hovered = ctx.input.hovered;
        if self.popup.open {
            let (consumed, outcome) = self.menu.handle_event(&mut self.popup, event, ctx.state.logical_size);
            match outcome {
                PopupMenuEvent::Selected(1) => self.dark = !self.dark,
                PopupMenuEvent::Selected(2) => self.effects = !self.effects,
                PopupMenuEvent::Selected(3) => self.value = SPEC.default_value,
                _ => {}
            }
            if consumed { return true; }
        }
        let point = ctx.input.pointer;
        let action = match event {
            InputEvent::PointerDown(MouseButton::Primary) => {
                match self.hovered {
                    Some(WidgetId(1)) => { self.dark = !self.dark; return true; }
                    Some(WidgetId(2)) => { self.effects = !self.effects; return true; }
                    Some(WidgetId(3)) => { self.popup.open(self.menu_anchor); self.popup.pointer = point; return true; }
                    Some(WidgetId(4)) => {
                        self.drag_start = point.x.0;
                        ctx.input.capture_pointer(WidgetId(4));
                        self.gesture.pointer_down(&SPEC, self.value, point.x.0, ctx.input.modifiers, false, false)
                    }
                    _ => return false,
                }
            }
            InputEvent::PointerMoved(_) if self.gesture.is_dragging() =>
                self.gesture.pointer_move(&SPEC, point.x.0 - self.drag_start, self.slider.size.width.0, ctx.input.modifiers.shift),
            InputEvent::PointerUp(MouseButton::Primary) => self.gesture.pointer_up(),
            InputEvent::PointerCancel | InputEvent::WindowFocused(false)
            | InputEvent::Key { key: Key::Escape, pressed: true, .. } => self.gesture.escape_cancel(),
            InputEvent::Wheel { delta, .. } if self.hovered == Some(WidgetId(4)) =>
                self.gesture.wheel(&SPEC, self.value, -delta.1.0.signum(), ctx.input.modifiers.shift),
            _ => return false,
        };
        self.apply(action)
    }

    fn paint(&mut self, b: &mut PaintBuilder, t: &mut TextSystem, _: &Theme, viewport: LogicalRect) -> Vec<HitRegion> {
        let theme = if self.dark { Theme::EVERTY_DARK } else { Theme::EVERTY_LIGHT };
        let tokens = if self.dark { DesignTokens::DARK } else { DesignTokens::LIGHT };
        let w = viewport.size.width.0;
        b.set_layer(PaintLayer::Background);
        b.fill_rect(viewport, tokens.background_base, 0.0);
        b.set_layer(PaintLayer::Content);
        let mut hits = Vec::new();
        text(b,t,20.0,18.0,"EvertyUI Gallery",26.0,tokens.text_primary);
        text(b,t,20.0,58.0,"Software renderer · DPI-aware · independent Rust toolkit",13.0,tokens.text_secondary);
        let width = (w - 40.0).max(0.0);
        let top = rect(20.0,94.0,width,152.0);
        SurfaceMaterial::card(&tokens, 12.0).paint(b, top, self.effects);
        text(b,t,36.0,109.0,"Design system / Система оформления",18.0,tokens.text_primary);
        let button_width = ((width - 48.0) / 3.0).max(0.0);
        let y=148.0;
        for (i,name) in ["Toggle theme","Toggle effects","Open menu"].iter().enumerate() {
            let r=rect(36.0+i as f64*(button_width+8.0),y,button_width,36.0);
            if i==2 { self.menu_anchor=r; }
            hits.push(button(b,t,(i+1) as u64,r,name,theme,self.hovered));
        }
        b.fill_gradient_rect(rect(36.0,200.0,(width-32.0).max(0.0),24.0),
            LinearGradient::horizontal(tokens.accent_primary,tokens.accent_secondary),8.0);
        let lower=rect(20.0,264.0,width,176.0);
        SurfaceMaterial::card(&tokens,12.0).paint(b,lower,self.effects);
        text(b,t,36.0,279.0,"Parameter gesture",18.0,tokens.text_primary);
        text(b,t,36.0,311.0,&format!("{:.1}%  |  Drag · Shift fine · Ctrl+click reset",self.value),13.0,tokens.text_secondary);
        self.slider=rect(36.0,350.0,(width-32.0).max(0.0),28.0);
        b.fill_rect(self.slider,tokens.background_base,7.0);
        b.fill_rect(rect(self.slider.left(),self.slider.top(),self.slider.size.width.0*self.value/100.0,28.0),tokens.accent_primary,7.0);
        hits.push(HitRegion { id:WidgetId(4),rect:self.slider,layer:PaintLayer::Content,paint_order:b.paint_order(),
            enabled:true,focusable:false,cursor:CursorIcon::ResizeHorizontal });
        text(b,t,36.0,397.0,"Esc cancels a drag; release commits.",13.0,tokens.text_secondary);
        let clip=rect(20.0,458.0,width,60.0);
        b.panel(clip,20.0,458.0,|p| {
            p.fill_rect(rect(0.0,0.0,width,60.0),tokens.background_elevated,8.0);
            p.stroke_path(vec![LogicalPoint::new(12.0,45.0),LogicalPoint::new(width*0.45,12.0),
                LogicalPoint::new(width-12.0,43.0)],tokens.accent_primary,2.0);
        });
        self.menu.paint(&self.popup,viewport.size,&tokens,self.effects,t,b,&mut hits,100);
        hits
    }
}
fn main() -> Result<(), String> {
    let app=Gallery { dark:true,effects:true,hovered:None,popup:PopupMenuState::default(),
        menu:PopupMenu::new(vec![PopupMenuItem::action(1,"Toggle theme"),PopupMenuItem::action(2,"Toggle effects"),
            PopupMenuItem::Separator,PopupMenuItem::action(3,"Reset value"),PopupMenuItem::action(4,"Disabled").with_disabled(true)]),
        value:50.0,gesture:ParameterGesture::default(),drag_start:0.0,
        menu_anchor:LogicalRect::default(),slider:LogicalRect::default() };
    AppRunner::new(WindowConfig { title:"EvertyUI Gallery".into(),width:760.0,height:560.0,..Default::default() },app).with_system_fonts().run()
}

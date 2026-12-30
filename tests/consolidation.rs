use everty_ui::*;

#[test]
fn nested_panel_translates_gradient_and_restores_clip_and_layer() {
    let outer = LogicalRect::from_xywh(0.0, 0.0, 100.0, 100.0);
    let bounds = LogicalRect::from_xywh(10.0, 20.0, 30.0, 40.0);
    let mut builder = PaintBuilder::with_viewport(outer);
    builder.panel(bounds, 10.0, 20.0, |b| {
        assert_eq!(b.pop_clip(), Err(PaintError::ClipStackUnderflow));
        b.set_layer(PaintLayer::Popup);
        b.fill_gradient_rect(LogicalRect::from_xywh(0.0, 0.0, 30.0, 40.0),
            LinearGradient::vertical(Color::rgba(0,0,0,255),Color::rgba(255,255,255,255)), 0.0);
        b.push_clip(LogicalRect::from_xywh(0.0,0.0,2.0,2.0));
    });
    builder.fill_rect(outer,Color::rgba(2,3,4,255),0.0);
    let mut paint=builder.finish();
    paint.map_colors(|_| Color::rgba(10,20,30,255));
    let cmds=paint.commands();
    assert_eq!(cmds[0].clip,Some(bounds));
    match &cmds[0].op {
        PaintOp::FillGradientRect {rect,gradient,..} => {
            assert_eq!(*rect,bounds);
            assert_eq!(gradient.start,Color::rgba(10,20,30,255));
            assert_eq!(gradient.end,Color::rgba(10,20,30,255));
        }
        _ => panic!("gradient command expected"),
    }
    assert_eq!(cmds[1].clip,Some(outer));
    assert_ne!(cmds[1].layer,PaintLayer::Popup);
}

#[test]
fn popup_isolates_input_and_skips_disabled_actions() {
    let menu=PopupMenu::new(vec![PopupMenuItem::action(1,"Disabled").with_disabled(true),
        PopupMenuItem::Separator,PopupMenuItem::action(2,"Enabled")]);
    let mut state=PopupMenuState::default();
    let viewport=LogicalSize::new(500.0,500.0);
    state.open(LogicalRect::from_xywh(10.0,10.0,100.0,30.0));
    assert!(menu.handle_event(&mut state,&InputEvent::Text("x".into()),viewport).0);
    let key=|key| InputEvent::Key {key,pressed:true,modifiers:Modifiers::default()};
    assert_eq!(menu.handle_event(&mut state,&key(Key::Home),viewport),
        (true,PopupMenuEvent::Hovered(Some(2))));
    assert_eq!(menu.handle_event(&mut state,&key(Key::Enter),viewport),
        (true,PopupMenuEvent::Selected(2)));
    assert!(!state.open);
}

#[test]
fn screen_coordinates_roundtrip_fractional_dpi_and_negative_origin() {
    let scale=DpiScale::new(1.25).unwrap();
    let screen=ScreenPoint::new(-900.0,300.0);
    let origin=ScreenPoint::new(-1200.0,100.0);
    assert_eq!(screen.to_window(origin,scale).to_screen(origin,scale),screen);
}

#[test]
fn item_scrollbar_reaches_last_page_and_rejects_empty_track() {
    assert!(ItemScrollbar::new(LogicalRect::ZERO,100,10,0).is_none());
    let track=LogicalRect::from_xywh(0.0,20.0,8.0,300.0);
    let bar=ItemScrollbar::new(track,100,10,90).unwrap();
    assert_eq!(bar.offset_at(10000.0),90);
    assert_eq!(bar.offset_at(-10000.0),0);
    assert!((bar.thumb.bottom()-track.bottom()).abs()<0.001);
}

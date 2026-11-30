use ratatui::style::Color;

use crate::Preset;

#[test]
fn metadata_style_is_optional_and_uses_existing_theme_overrides() {
	for light in [false, true] {
		let theme = Preset::theme(light).unwrap();
		assert!(theme.mgr.linemode.is_none());
		let theme = theme.deserialize_over("[mgr]\nlinemode = { fg = '#8a8a8a' }").unwrap();
		let style = theme.mgr.linemode.unwrap();
		assert_eq!(style.fg, Some(Color::Rgb(138, 138, 138)));
		assert_eq!(style.bg, None);
		assert_eq!(style.reversed, None);
		assert!(Preset::theme(light).unwrap()
			.deserialize_over("[mgr]\nlinemode = { fg = 'invalid-color' }").is_err());
	}
}

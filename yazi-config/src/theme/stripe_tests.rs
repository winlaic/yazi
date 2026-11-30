use ratatui::style::{Color, Style};

use crate::Preset;

#[test]
fn stripes_are_optional_and_follow_theme_overrides() {
	for light in [false, true] {
		let theme = Preset::theme(light).unwrap();
		assert!(theme.mgr.stripe.is_none());
		let cwd = Style::from(theme.mgr.cwd);
		let indicator = Style::from(theme.indicator.current);
		let theme = theme.deserialize_over("[mgr]\nstripe = { bg = '#303030' }").unwrap();
		let stripe = theme.mgr.stripe.unwrap();
		assert_eq!(stripe.bg, Some(Color::Rgb(48, 48, 48)));
		assert_eq!(stripe.fg, None);
		assert_eq!(stripe.reversed, None);
		assert_eq!(Style::from(theme.mgr.cwd), cwd);
		assert_eq!(Style::from(theme.indicator.current), indicator);
		let theme = theme.deserialize_over("[mgr]\nstripe = { bg = '#eeeeee' }").unwrap();
		assert_eq!(theme.mgr.stripe.unwrap().bg, Some(Color::Rgb(238, 238, 238)));
		assert!(
			Preset::theme(light)
				.unwrap()
				.deserialize_over("[mgr]\nstripe = { bg = 'invalid-color' }")
				.is_err()
		);
		assert!(Preset::theme(light).unwrap().deserialize_over("[mgr]\nstripe = false").is_err());
	}
}

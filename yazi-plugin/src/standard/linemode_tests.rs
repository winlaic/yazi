use mlua::{Lua, Table, Value};
use ratatui::{buffer::Buffer, layout::Rect, style::{Color, Modifier}};
use yazi_binding::elements::render_once;

use super::stage_1;

fn render_row(
	display: &str,
	hovered: bool,
	default_colors: bool,
	themed: bool,
	mode: &str,
) -> Buffer {
	let lua = Lua::new();
	stage_1(&lua).unwrap();
	for (key, value) in [("hovered", hovered), ("default_colors", default_colors), ("themed", themed)] {
		lua.globals().set(key, value).unwrap();
	}
	lua.globals().set("display", display).unwrap();
	lua.globals().set("mode", mode).unwrap();
	let widgets = lua.load(r#"
		rt = { mgr = { filename_display = display } }
		th = {
			mgr = { linemode = themed and ui.Style():fg('#8a8a8a') or nil },
			indicator = { current = ui.Style():reverse(), padding = { open = '', close = '' } },
		}
		cx = { active = { pref = { linemode = mode } } }
		local file = {
			is_hovered = hovered, in_current = true,
			style = function()
				return default_colors and ui.Style() or ui.Style():fg('blue'):bg('black')
			end,
			size = function() return 1536 end,
			cha = { mtime = 1700000000, btime = 1700000000, perm = function() return '-rw-r--r--' end },
		}
		local area = ui.Rect { w = 48, h = 1 }
		return {
			ui.Line('filename'):style(Entity:new(file):style()):area(area),
			ui.Text { Linemode:new(file):redraw() }:area(area):align(ui.Align.RIGHT),
		}
	"#).eval().unwrap();
	let area = Rect::new(0, 0, 48, 1);
	let mut buffer = Buffer::empty(area);
	render_once(widgets, &mut buffer, |_| area);
	buffer
}

fn visual_colors(
	cell: &ratatui::buffer::Cell,
) -> (Color, Color) {
	if cell.modifier.contains(Modifier::REVERSED) { (cell.bg, cell.fg) } else { (cell.fg, cell.bg) }
}

#[test]
fn fixed_metadata_color_preserves_filename_and_selected_background() {
	let mut results = Vec::new();
	for display in ["truncate", "wrap"] {
		for hovered in [false, true] {
			for default_colors in [false, true] {
				for mode in ["size", "btime", "mtime", "permissions"] {
					let buffer = render_row(display, hovered, default_colors, true, mode);
					let name = &buffer[(0, 0)];
					let metadata = &buffer[(46, 0)];
					assert_eq!(name.fg, if default_colors { Color::Reset } else { Color::Blue });
					assert_eq!(name.modifier.contains(Modifier::REVERSED), hovered);
					results.push((display, hovered, default_colors, mode, visual_colors(metadata),
						visual_colors(name).1, metadata.modifier));
				}
			}
		}
	}
	assert!(results.iter().all(|r| r.4.0 == Color::Rgb(138, 138, 138) && r.4.1 == r.5),
		"metadata color and inherited background: {results:?}");
}

#[test]
fn missing_metadata_theme_preserves_inherited_style() {
	for display in ["truncate", "wrap"] {
		for hovered in [false, true] {
			let buffer = render_row(display, hovered, false, false, "size");
			assert_eq!(buffer[(46, 0)].fg, buffer[(0, 0)].fg);
			assert_eq!(buffer[(46, 0)].bg, buffer[(0, 0)].bg);
			assert_eq!(buffer[(46, 0)].modifier, buffer[(0, 0)].modifier);
		}
	}
}

#[test]
fn styling_helpers_are_private_and_unknown_labels_keep_legacy_fallback() {
	let lua = Lua::new();
	stage_1(&lua).unwrap();
	let linemode: Table = lua.globals().get("Linemode").unwrap();
	for label in ["custom", "styled", "apply_metadata_style"] {
		assert!(linemode.get::<Value>(label).unwrap().is_nil(), "{label} must not be a property generator");
		let buffer = render_row("wrap", false, false, true, label);
		let start = 48 - label.len() as u16 - 2;
		let text: String = (start..48).map(|x| buffer[(x, 0)].symbol()).collect();
		assert_eq!(text, format!(" {label} "));
		assert_eq!(visual_colors(&buffer[(46, 0)]).0, Color::Rgb(138, 138, 138));
	}
}

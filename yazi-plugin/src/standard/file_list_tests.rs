use mlua::Lua;
use ratatui::{buffer::Buffer, layout::Rect, style::Color};
use yazi_binding::elements::render_once;

use super::stage_1;

fn render_list(
	display: &str,
	stripe: &str,
	panel: &str,
	start: usize,
	hovered: usize,
	area: Rect,
) -> Buffer {
	let lua = Lua::new();
	stage_1(&lua).unwrap();
	for (key, value) in [("display", display), ("stripe", stripe), ("panel", panel)] {
		lua.globals().set(key, value).unwrap();
	}
	lua.globals().set("start", start).unwrap();
	lua.globals().set("hovered", hovered).unwrap();
	lua.globals().set("width", area.width).unwrap();
	lua.globals().set("height", area.height).unwrap();
	lua.globals().set("x", area.x).unwrap();
	lua.globals().set("y", area.y).unwrap();
	let widgets = lua.load(
		r#"
		rt = { mgr = { filename_display = display, filename_max_lines = 2 } }
		local indicator = ui.Style():reverse()
		th = {
			mgr = { linemode = ui.Style():fg('#8a8a8a') },
			indicator = { current = indicator, parent = indicator, preview = indicator,
				padding = { open = '', close = '' } },
		}
		if stripe == 'enabled' then th.mgr.stripe = ui.Style():bg('#303030') end
		if stripe == 'nil' then th.mgr.stripe = nil end
		local files, window = {}, {}
		for i = 1, 5 do
			files[i] = {
				idx = i, name = i % 2 == 0 and 'abcdefghijklmnopqrstuvwxyz.txt' or 'short.txt',
				is_hovered = i == hovered, in_current = panel == 'current',
				in_preview = panel == 'preview', url = { ext = 'txt' }, cha = { is_dir = false },
				style = function() return ui.Style():fg('blue') end,
				icon = function() return nil end, prefix = function() return nil end,
				highlights = function() return nil end, found = function() return nil end,
				size = function() return 1536 end,
			}
			if i >= start and #window < height then window[#window + 1] = files[i] end
		end
		local folder = { files = files, window = window }
		function folder:layout(opts, measure)
			local rows, y = {}, 1
			for i = start, #files do
				if y > opts.area.h then break end
				local height = math.min(measure(files[i]), opts.area.h - y + 1)
				rows[#rows + 1] = { index = i, y = y, height = height }
				y = y + height
			end
			return rows, start - 1
		end
		cx = { active = { pref = { linemode = 'size' }, preview = { folder = folder } } }
		local area = ui.Rect { x = x, y = y, w = width, h = height }
		if panel == 'current' then return Current:new(area, { current = folder }):redraw() end
		if panel == 'parent' then return Parent:new(area, { parent = folder }):redraw() end
		local elements
		ya.preview_widget = function(_, widgets) elements = widgets end
		Marker.redraw = function() return {} end
		folder.cwd = 'preview-directory'
		preview:peek { area = area, skip = start - 1, file = { url = folder.cwd } }
		return elements
	"#,
	);
	let preview: mlua::Table = lua.load(yazi_macro::plugin_preset!("plugins/folder")).eval().unwrap();
	lua.globals().set("preview", preview).unwrap();
	let widgets = widgets.eval().unwrap();
	let mut buffer = Buffer::empty(Rect::new(0, 0, area.right() + 1, area.bottom() + 1));
	render_once(widgets, &mut buffer, |_| area);
	buffer
}

#[test]
fn alternating_backgrounds_cover_whole_entries_in_every_panel() {
	let area = Rect::new(2, 1, 16, 6);
	for display in ["truncate", "wrap"] {
		for panel in ["current", "parent", "preview"] {
			let plain = render_list(display, "missing", panel, 1, 0, area);
			let striped = render_list(display, "enabled", panel, 1, 0, area);
			let rows = if display == "wrap" { vec![1, 2, 4, 5] } else { vec![1, 3] };
			for y in 0..striped.area.height {
				for x in 0..striped.area.width {
					let mut expected = plain[(x, y)].clone();
					if area.contains((x, y).into()) && rows.contains(&(y - area.y)) {
						expected.bg = Color::Rgb(48, 48, 48);
					}
					assert_eq!(striped[(x, y)], expected, "{display}/{panel} cell ({x}, {y})");
				}
			}
		}
	}
}

#[test]
fn entry_parity_survives_scrolling_and_partial_rows() {
	for display in ["truncate", "wrap"] {
		for panel in ["current", "parent", "preview"] {
			let area = Rect::new(1, 2, 16, 1);
			let striped = render_list(display, "enabled", panel, 2, 0, area);
			for x in area.left()..area.right() {
				assert_eq!(striped[(x, area.y)].bg, Color::Rgb(48, 48, 48));
			}
			assert_eq!(striped[(area.right(), area.y)].bg, Color::Reset);
		}
	}
}

#[test]
fn disabled_stripes_and_hovered_entries_preserve_original_cells() {
	let area = Rect::new(0, 0, 16, 6);
	for display in ["truncate", "wrap"] {
		for panel in ["current", "parent", "preview"] {
			let plain = render_list(display, "missing", panel, 1, 2, area);
			assert_eq!(render_list(display, "nil", panel, 1, 2, area), plain);
			let striped = render_list(display, "enabled", panel, 1, 2, area);
			let height = if display == "wrap" { 2 } else { 1 };
			for y in 1..1 + height {
				for x in area.left()..area.right() {
					assert_eq!(striped[(x, y)], plain[(x, y)], "{display}/{panel} hovered cell ({x}, {y})");
				}
			}
		}
	}
}

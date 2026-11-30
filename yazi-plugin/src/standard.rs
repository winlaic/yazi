use anyhow::{Context, Result};
use futures::executor::block_on;
use mlua::Lua;
use yazi_binding::{Runtime, runtime_scope};
use yazi_boot::BOOT;
use yazi_macro::plugin_preset as preset;
use yazi_shared::RoCell;

pub static LUA: RoCell<Lua> = RoCell::new();

pub(super) fn standard_lua() -> Result<Lua> {
	let lua = Lua::new();

	stage_1(&lua).context("Lua setup failed")?;
	stage_2(&lua).context("Lua runtime failed")?;

	Ok(lua)
}

fn stage_1(lua: &Lua) -> Result<()> {
	lua.set_app_data(Runtime::default());

	// Base
	let globals = lua.globals();
	globals.raw_set("ui", crate::elements::compose())?;
	globals.raw_set("ya", crate::utils::compose(false))?;
	globals.raw_set("fs", crate::fs::compose())?;
	globals.raw_set("ps", crate::pubsub::compose())?;
	globals.raw_set("rt", crate::runtime::compose())?;
	globals.raw_set("th", crate::theme::compose())?;

	yazi_binding::Error::install(lua)?;
	yazi_binding::Cha::install(lua)?;
	yazi_binding::process::install(lua)?;
	yazi_binding::File::install(lua)?;
	yazi_binding::Url::install(lua)?;
	yazi_binding::Path::install(lua)?;
	yazi_runner::loader::install(lua)?;

	// Addons
	lua.load(preset!("ya")).set_name("ya.lua").exec()?;

	// Components
	lua.load(preset!("components/current")).set_name("current.lua").exec()?;
	lua.load(preset!("components/entity")).set_name("entity.lua").exec()?;
	lua.load(preset!("components/file_list")).set_name("file_list.lua").exec()?;
	lua.load(preset!("components/header")).set_name("header.lua").exec()?;
	lua.load(preset!("components/linemode")).set_name("linemode.lua").exec()?;

	lua.load(preset!("components/marker")).set_name("marker.lua").exec()?;
	lua.load(preset!("components/modal")).set_name("modal.lua").exec()?;
	lua.load(preset!("components/parent")).set_name("parent.lua").exec()?;
	lua.load(preset!("components/preview")).set_name("preview.lua").exec()?;
	lua.load(preset!("components/progress")).set_name("progress.lua").exec()?;
	lua.load(preset!("components/rail")).set_name("rail.lua").exec()?;
	lua.load(preset!("components/root")).set_name("root.lua").exec()?;
	lua.load(preset!("components/status")).set_name("status.lua").exec()?;
	lua.load(preset!("components/tab")).set_name("tab.lua").exec()?;
	lua.load(preset!("components/tabs")).set_name("tabs.lua").exec()?;
	lua.load(preset!("components/tasks")).set_name("tasks.lua").exec()?;

	Ok(())
}

fn stage_2(lua: &Lua) -> mlua::Result<()> {
	lua.load(preset!("setup")).set_name("setup.lua").exec()?;
	lua.load(preset!("compat")).set_name("compat.lua").exec()?;

	if let Ok(b) = std::fs::read(BOOT.config_dir.join("init.lua")) {
		runtime_scope!(lua, "init", block_on(lua.load(b).set_name("init.lua").exec_async()))?;
	}

	Ok(())
}

#[cfg(test)]
mod linemode_tests;

#[cfg(test)]
mod file_list_tests;

#[cfg(test)]
mod tests {
	use ratatui::{buffer::Buffer, layout::Rect};
	use yazi_binding::elements::render_once;

	use super::*;

	#[test]
	fn shared_file_list_renders_measured_rows_and_first_row_metadata() {
		let lua = Lua::new();
		stage_1(&lua).unwrap();
		let widgets = lua.load(r#"
			rt = { mgr = { filename_display = 'wrap', filename_max_lines = 2 } }
			th = { mgr = {} }
			Entity = {
				_children = { { id = 1, width = 1 }, { id = 2, width = 2 }, { id = 4, width = 0 } },
				new = function(self, f) return setmetatable({ _file = f }, { __index = self }) end,
				redraw = function(self) return ui.Line(' @ ' .. self._file.name) end,
				ellipsis = function() return '….txt' end,
			}
			Linemode = {
				new = function(self) return self end,
				redraw = function() return ui.Line(' 9K') end,
			}
			local files = {
				{ idx = 1, name = 'a' }, { idx = 2, name = 'abcdefghijklm.txt' }, { idx = 3, name = 'b' },
			}
			local folder = { window = files }
			function folder:layout(opts, measure)
				assert(measure(files[1]) == 1)
				assert(measure(files[2]) == 2)
				assert(measure(files[3]) == 1)
				return {
					{ index = 1, y = 1, height = 1 }, { index = 2, y = 2, height = 2 },
					{ index = 3, y = 4, height = 1 },
				}, 0
			end
			local list = FileList:new(ui.Rect { w = 12, h = 4 }, folder)
			return list:redraw()
		"#).eval().unwrap();
		let area = Rect::new(0, 0, 12, 4);
		let mut buf = Buffer::empty(area);
		render_once(widgets, &mut buf, |_| area);
		let rows: Vec<String> = (0..4).map(|y| (0..12).map(|x| buf[(x, y)].symbol()).collect()).collect();
		assert_eq!(rows, [" @ a      9K", " @ abcdef 9K", "   g….txt   ", " @ b      9K"]);
	}

	#[test]
	fn selection_marker_covers_both_rows() {
		let lua = Lua::new();
		stage_1(&lua).unwrap();
		let widgets = lua.load(r#"
			rt = { mgr = { filename_display = 'wrap' } }
			th = { mgr = { marker_symbol = '▌' } }
			local style = ui.Style():fg('red')
			Marker.style = function(self, file) return file.idx == 2 and style or nil end
			local folder = { window = { { idx = 1 }, { idx = 2 }, { idx = 3 } } }
			function folder:row(index)
				return ({ { 1, 1 }, { 2, 2 }, { 4, 1 } })[index]
			end
			return Marker:new(ui.Rect { x = 1, w = 12, h = 4 }, folder):redraw()
		"#).eval().unwrap();
		let area = Rect::new(0, 0, 13, 4);
		let mut buf = Buffer::empty(area);
		render_once(widgets, &mut buf, |_| area);
		assert_eq!((buf[(0, 1)].symbol(), buf[(0, 2)].symbol()), ("▌", "▌"));
		assert_eq!((buf[(0, 0)].symbol(), buf[(0, 3)].symbol()), (" ", " "));
	}

	#[test]
	fn wrapping_uses_square_padding_in_all_file_panels() {
		let lua = Lua::new();
		stage_1(&lua).unwrap();
		for display in ["truncate", "wrap"] {
			lua.globals().set("display", display).unwrap();
			let lines: Vec<mlua::UserDataRef<yazi_binding::elements::Line>> = lua.load(r#"
				rt = { mgr = { filename_display = display } }
				local style = ui.Style():bg('blue')
				th = { indicator = { current = style, parent = style, preview = style,
					padding = { open = '', close = '' } } }
				local lines = {}
				for _, panel in ipairs { 'current', 'parent', 'preview' } do
					local file = { is_hovered = true, in_current = panel == 'current',
						in_preview = panel == 'preview', style = function() return ui.Style() end }
					lines[#lines + 1] = ui.Line { Entity:new(file):padding() }
					lines[#lines + 1] = ui.Line { Linemode:new(file):padding() }
				end
				return lines
			"#).eval().unwrap();
			let symbols: Vec<String> = lines.iter()
				.map(|line| line.spans.iter().map(|span| span.content.as_ref()).collect()).collect();
			let expected = if display == "wrap" { vec![" "; 6] } else { vec!["", "", "", "", "", ""] };
			assert_eq!(symbols, expected, "padding in {display} mode");
			assert!(lines.iter().all(|line| line.width() == 1));
		}
	}
}

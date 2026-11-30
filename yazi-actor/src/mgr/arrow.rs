use anyhow::Result;
use mlua::{ObjectLike, Table};
use yazi_config::{LAYOUT, YAZI, mgr::FilenameDisplay};
use yazi_macro::{act, render, succ};
use yazi_parser::ArrowForm;
use yazi_plugin::LUA;
use yazi_shared::data::Data;
use yazi_widgets::Step;

use crate::{Actor, Ctx};

pub struct Arrow;

impl Actor for Arrow {
	type Form = ArrowForm;

	const NAME: &str = "arrow";

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data> {
		let mut step = form.step;
		if let Step::Percent(n) = step
			&& YAZI.mgr.filename_display == FilenameDisplay::Wrap
		{
			let index = crate::lives::Lives::scope(cx.core, || {
				let area = yazi_binding::elements::Rect::from(LAYOUT.get().current);
				let tab: mlua::AnyUserData = LUA.globals().get::<mlua::AnyUserData>("cx")?.get("active")?;
				let folder: mlua::AnyUserData = tab.get("current")?;
				let list =
					LUA.globals().get::<Table>("FileList")?.call_method::<Table>("new", (area, folder))?;
				list.call_method::<usize>(
					"step",
					(cx.current().cursor, n as isize * LAYOUT.get().folder_limit() as isize / 100),
				)
			})?;
			step = Step::Offset(index as isize - cx.current().cursor as isize);
		}
		let tab = cx.tab_mut();
		if !tab.current.arrow(step) {
			succ!();
		}

		// Retrace
		tab.current.retrace();

		// Visual selection
		if let Some((start, items)) = tab.mode.visual_mut() {
			let end = tab.current.cursor;
			*items = (start.min(end)..=end.max(start)).collect();
		}

		act!(mgr:hover, cx)?;
		act!(mgr:peek, cx)?;
		act!(mgr:watch, cx)?;

		cx.tasks.scheduler.behavior.reset();
		succ!(render!());
	}
}

use mlua::{Function, Table, UserDataMethods};
use yazi_binding::elements::Rect;
use yazi_config::YAZI;
use yazi_core::tab::FolderViewport;

use super::{File, Folder};

pub(super) fn add_methods<M: UserDataMethods<Folder>>(methods: &mut M) {
	methods.add_method("layout", |lua, me, (opts, measure): (Table, Function)| {
		let Rect(area) = opts.raw_get("area")?;
		let explicit: Option<usize> = opts.raw_get("offset")?;
		let previous = me.viewport.lock().clone();
		let offset = explicit.unwrap_or(
			if previous.revision != me.files.revision || previous.rows.is_empty() { me.offset } else { previous.offset }
		);
		let anchor = opts.raw_get::<Option<bool>>("anchor")?.unwrap_or(true).then_some(me.cursor);
		let mut viewport = FolderViewport::resolve(
			area,
			me.files.len(),
			offset,
			anchor,
			YAZI.mgr.scrolloff.get() as usize,
			|i| measure.call::<usize>(File::make(i, me, &me.tab)?),
		)?;
		viewport.revision = me.files.revision;
		let rows = lua.create_table()?;
		for (i, row) in viewport.rows.iter().enumerate() {
			rows.raw_set(
				i + 1,
				lua.create_table_from([
					("index", row.index + 1),
					("y", row.y as usize + 1),
					("height", row.height as usize),
				])?,
			)?;
		}
		let offset = viewport.offset;
		*me.viewport.lock() = viewport;
		Ok((rows, offset))
	});
	methods.add_method("at_row", |_, me, row: u16| {
		let viewport = me.viewport.lock();
		if viewport.revision != me.files.revision { return Ok(None); }
		viewport.at_row(row).map(|i| File::make(i, me, &me.tab)).transpose()
	});
	methods.add_method("row", |lua, me, index: usize| {
		let viewport = me.viewport.lock();
		if viewport.revision != me.files.revision { return Ok(None); }
		let Some(row) = viewport.rows.iter().find(|r| r.index + 1 == index) else { return Ok(None) };
		Ok(Some(lua.create_sequence_from([row.y as usize + 1, row.height as usize])?))
	});
	methods.add_method("step", |_, me, (cursor, rows, measure): (usize, isize, Function)| {
		FolderViewport::step(cursor, me.files.len(), rows, |i| {
			measure.call::<usize>(File::make(i, me, &me.tab)?)
		})
	});
}

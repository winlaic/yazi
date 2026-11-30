use mlua::{FromLua, Table, UserDataMethods, Value};
use ratatui::text::{Line as RawLine, Span};
use unicode_width::UnicodeWidthStr;
use yazi_shim::ratatui::LineIter;

use super::Line;

pub(super) fn add_methods<M: UserDataMethods<Line>>(methods: &mut M) {
	methods.add_method("wrap", |lua, me, opts: Table| {
		let max: usize = opts.raw_get("max")?;
		let indent = opts.raw_get::<Option<usize>>("indent")?.unwrap_or_default();
		let lines = opts.raw_get::<Option<usize>>("max_lines")?.unwrap_or(2).max(1);
		let ellipsis = match opts.raw_get::<Value>("ellipsis")? {
			Value::Nil => Span::raw("…"),
			value => super::Span::from_lua(value, lua)?.0,
		};
		let mut wrapped = wrap(&me.inner, max, indent, lines);
		let last = wrapped.last_mut().unwrap();
		if last.width() > max {
			let suffix = prefix(&RawLine::from(ellipsis), max);
			let mut head = prefix(last, max.saturating_sub(suffix.width()));
			head.spans.extend(suffix.spans);
			*last = head;
		}
		Ok(wrapped.into_iter().map(Line::from).collect::<Vec<_>>())
	});
}

fn prefix(source: &RawLine<'_>, width: usize) -> RawLine<'static> {
	let mut result = RawLine::default().style(source.style);
	let mut used = 0;
	let mut iter = LineIter::parsed(std::slice::from_ref(source), 0);
	if let Some((graphemes, _)) = iter.next() {
		for g in graphemes {
			used += g.symbol.width();
			if used > width { break; }
			result.spans.push(Span::styled(g.symbol.to_owned(), g.style));
		}
	}
	result
}

// The final line retains the remainder so callers can apply their own ellipsis policy.
fn wrap(
	source: &RawLine<'_>,
	width: usize,
	indent: usize,
	max_lines: usize,
) -> Vec<RawLine<'static>> {
	if width == 0 {
		return vec![RawLine::default().style(source.style)];
	}
	let indent = indent.min(width.saturating_sub(1));
	let mut lines = vec![RawLine::default().style(source.style)];
	let mut used = 0;
	let mut wrapping = true;
	let mut iter = LineIter::parsed(std::slice::from_ref(source), 0);
	let Some((graphemes, _)) = iter.next() else { return lines };
	for g in graphemes {
		let size = g.symbol.width();
		if used + size > width && wrapping {
			if used > 0 && lines.len() < max_lines && size <= width - indent {
				lines.push(RawLine::from(" ".repeat(indent)).style(source.style));
				used = indent;
			} else {
				wrapping = false;
			}
		}
		let line = lines.last_mut().unwrap();
		if let Some(span) = line.spans.last_mut()
			&& span.style == g.style
		{
			span.content.to_mut().push_str(g.symbol);
		} else {
			line.spans.push(Span::styled(g.symbol.to_owned(), g.style));
		}
		used += size;
	}
	lines
}

#[cfg(test)]
mod tests {
	use ratatui::style::{Color, Style};

	use super::*;

	fn contents(lines: &[RawLine<'_>]) -> Vec<String> {
		lines.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect()).collect()
	}

	#[test]
	fn preserves_graphemes_and_spaces() {
		assert_eq!(contents(&wrap(&"你好e\u{301} world".into(), 5, 1, 2)), ["你好e\u{301}", "  world"]);
		assert_eq!(contents(&wrap(&"a👩‍💻bc".into(), 3, 0, 3)), ["a👩‍💻", "bc"]);
	}

	#[test]
	fn bounds_lines_and_preserves_remainder() {
		assert_eq!(contents(&wrap(&"abcdefghijk".into(), 4, 2, 2)), ["abcd", "  efghijk"]);
		assert_eq!(contents(&wrap(&"abcd".into(), 4, 2, 2)), ["abcd"]);
		assert_eq!(contents(&wrap(&"你好".into(), 0, 2, 2)), [""]);
	}

	#[test]
	fn keeps_highlight_and_line_style() {
		let source = RawLine::from(vec![Span::raw("abc"), Span::styled("def", Color::Red)])
			.style(Style::new().bg(Color::Blue));
		let lines = wrap(&source, 4, 1, 2);
		assert_eq!(contents(&lines), ["abcd", " ef"]);
		assert_eq!(lines[1].spans.last().unwrap().style.fg, Some(Color::Red));
		assert_eq!(lines[1].style.bg, Some(Color::Blue));
	}

	#[test]
	fn lua_wrap_caps_width_without_splitting_emoji() {
		let lua = mlua::Lua::new();
		lua.globals().set("Line", Line::compose(&lua).unwrap()).unwrap();
		let lines: Vec<mlua::UserDataRef<Line>> = lua.load(
			"return Line('a👩‍💻bc👩‍💻def.txt'):wrap { max = 4, indent = 1, max_lines = 2, ellipsis = '…' }"
		).eval().unwrap();
		assert_eq!(lines.len(), 2);
		assert_eq!(contents(&[lines[0].inner.clone(), lines[1].inner.clone()]), ["a👩‍💻b", " c…"]);
		assert!(lines.iter().all(|line| line.width() <= 4));
	}

	#[test]
	fn narrow_columns_never_overflow_a_grapheme() {
		let lua = mlua::Lua::new();
		lua.globals().set("Line", Line::compose(&lua).unwrap()).unwrap();
		let lines: Vec<mlua::UserDataRef<Line>> = lua.load(
			"return Line('你好a'):wrap { max = 1, indent = 0, max_lines = 2 }"
		).eval().unwrap();
		let widths: Vec<_> = lines.iter().map(|line| line.width()).collect();
		assert!(widths.iter().all(|&width| width <= 1), "rendered widths: {widths:?}");
	}
}

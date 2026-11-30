use ratatui::layout::Rect;

#[derive(Clone, Debug, Default)]
pub struct FolderViewport {
	pub revision: u64,
	pub area: Rect,
	pub offset: usize,
	pub rows: Vec<FolderRow>,
}

#[derive(Clone, Copy, Debug)]
pub struct FolderRow {
	pub index: usize,
	pub y: u16,
	pub height: u16,
}

impl FolderViewport {
	pub fn resolve<E>(
		area: Rect,
		total: usize,
		offset: usize,
		anchor: Option<usize>,
		scrolloff: usize,
		mut measure: impl FnMut(usize) -> Result<usize, E>,
	) -> Result<Self, E> {
		let height = area.height as usize;
		let mut result = Self { area, ..Default::default() };
		if total == 0 || height == 0 || area.width == 0 {
			return Ok(result);
		}

		// Each item occupies at least one row; only offsets near the end can leave a gap.
		let near_end = total.saturating_sub(height);
		let bottom = if offset >= near_end || anchor.is_some_and(|i| i >= near_end) {
			Self::backward(total - 1, height.saturating_sub(measure(total - 1)?.max(1)), &mut measure)?
		} else {
			total - 1
		};
		let mut start = offset.min(bottom);
		if let Some(cursor) = anchor.map(|i| i.min(total - 1)) {
			let size = measure(cursor)?.max(1).min(height);
			let margin = scrolloff.min(height.saturating_sub(size) / 2);
			let mut y = 0;
			for i in start..cursor {
				y += measure(i)?.max(1);
				if y >= height {
					break;
				}
			}
			if cursor < start || (start > 0 && y < margin) {
				start = Self::backward(cursor, margin, &mut measure)?;
			} else if y + size > height - margin {
				start = Self::backward(cursor, height - size - margin, &mut measure)?;
			}
			start = start.min(bottom);
		}

		result.offset = start;
		let mut y = 0;
		for index in start..total {
			if y >= height {
				break;
			}
			let size = measure(index)?.max(1).min(height - y);
			result.rows.push(FolderRow { index, y: y as u16, height: size as u16 });
			y += size;
		}
		Ok(result)
	}

	pub fn at_row(&self, y: u16) -> Option<usize> {
		self.rows.iter().find(|r| y >= r.y && y < r.y + r.height).map(|r| r.index)
	}

	pub fn rect(&self, index: usize) -> Option<Rect> {
		let row = self.rows.iter().find(|r| r.index == index)?;
		Some(Rect { y: self.area.y + row.y, height: row.height, ..self.area })
	}

	pub fn step<E>(
		cursor: usize,
		total: usize,
		rows: isize,
		mut measure: impl FnMut(usize) -> Result<usize, E>,
	) -> Result<usize, E> {
		let mut index = cursor.min(total.saturating_sub(1));
		let mut remaining = rows.unsigned_abs();
		while remaining > 0 && total > 0 {
			let next = if rows > 0 { index + 1 } else { index.saturating_sub(1) };
			if next == index || next >= total {
				break;
			}
			remaining = remaining.saturating_sub(measure(if rows > 0 { index } else { next })?.max(1));
			index = next;
		}
		Ok(index)
	}

	fn backward<E>(
		mut index: usize,
		mut budget: usize,
		measure: &mut impl FnMut(usize) -> Result<usize, E>,
	) -> Result<usize, E> {
		while index > 0 {
			let size = measure(index - 1)?.max(1);
			if size > budget {
				break;
			}
			budget -= size;
			index -= 1;
		}
		Ok(index)
	}
}

#[cfg(test)]
mod tests {
	use std::convert::Infallible;

	use super::*;

	fn layout(sizes: &[usize], height: u16, start: usize, cursor: Option<usize>) -> FolderViewport {
		FolderViewport::resolve(Rect::new(10, 5, 20, height), sizes.len(), start, cursor, 1, |i| {
			Ok::<_, Infallible>(sizes[i])
		})
		.unwrap()
	}

	#[test]
	fn maps_both_lines_and_popup_rect() {
		let v = layout(&[1, 2, 1, 2], 5, 0, Some(0));
		assert_eq!((v.at_row(1), v.at_row(2)), (Some(1), Some(1)));
		assert_eq!(v.rect(1), Some(Rect::new(10, 6, 20, 2)));
		assert_eq!(v.rows.last().unwrap().height, 1);
		assert_eq!(v.at_row(5), None);
	}

	#[test]
	fn keeps_anchor_visible_after_resize_and_jumps() {
		for height in 1..8 {
			for cursor in 0..8 {
				let v = layout(&[2; 8], height, 0, Some(cursor));
				let rect = v.rect(cursor).unwrap();
				assert_eq!(rect.height, height.min(2));
				assert!(rect.bottom() <= v.area.bottom());
			}
		}
		assert_eq!(layout(&[2; 8], 5, 6, Some(1)).offset, 1);
	}

	#[test]
	fn fills_bottom_and_steps_by_screen_rows() {
		let v = layout(&[1, 2, 1, 2], 5, 3, None);
		assert_eq!(v.offset, 1);
		assert_eq!(FolderViewport::step(0, 4, 3, |i| Ok::<_, Infallible>([1, 2, 1, 2][i])).unwrap(), 2);
		assert_eq!(
			FolderViewport::step(3, 4, -3, |i| Ok::<_, Infallible>([1, 2, 1, 2][i])).unwrap(),
			1
		);
	}

	#[test]
	fn measurement_work_is_bounded_by_screen_height() {
		let mut calls = 0;
		let v = FolderViewport::resolve(Rect::new(0, 0, 30, 20), 1_000_000, 0, Some(900_000), 5,
			|_| { calls += 1; Ok::<_, Infallible>(2) }).unwrap();
		assert!(v.rect(900_000).is_some());
		assert!(calls < 60, "measured {calls} entries");
	}
}

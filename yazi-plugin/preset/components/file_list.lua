FileList = {}

function FileList:new(area, folder)
	return setmetatable({ _area = area, _folder = folder, _entries = {} }, { __index = self })
end

function FileList:entry(file)
	local cached = self._entries[file.idx]
	if cached then
		return cached
	end

	local entity = Entity:new(file)
	local line, right = entity:redraw(), Linemode:new(file):redraw()
	local max = math.max(0, self._area.w - right:width())
	local indent = 0
	for _, child in ipairs(entity._children) do
		if child.id == 4 then
			break
		end
		indent = indent + child.width
	end

	local lines = line:wrap {
		max = max,
		indent = indent,
		max_lines = rt.mgr.filename_max_lines,
		ellipsis = entity:ellipsis(max),
	}
	cached = { lines = lines, right = right, height = #lines }
	self._entries[file.idx] = cached
	return cached
end

function FileList:layout(offset, anchor)
	self._rows, self._offset = self._folder:layout({ area = self._area, offset = offset, anchor = anchor }, function(f)
		return self:entry(f).height
	end)
	return self._rows, self._offset
end

function FileList:step(cursor, rows)
	return self._folder:step(cursor, rows, function(f) return self:entry(f).height end)
end

function FileList:redraw(offset, anchor)
	local elements = rt.mgr.filename_display == "wrap" and self:wrap(offset, anchor) or self:truncate()
	if not th.mgr.stripe then
		return elements
	end

	return ya.list_merge(self:backgrounds(), elements)
end

function FileList:backgrounds()
	local elements, style = {}, th.mgr.stripe
	local function add(file, y, height)
		if file.idx % 2 ~= 0 or file.is_hovered then
			return
		end
		elements[#elements + 1] = ui.Text(""):style(style):area(ui.Rect {
			x = self._area.x,
			y = self._area.y + y - 1,
			w = self._area.w,
			h = height,
		})
	end

	if self._rows then
		for _, row in ipairs(self._rows) do
			add(self._folder.files[row.index], row.y, row.height)
		end
	else
		for y, file in ipairs(self._folder.window) do
			add(file, y, 1)
		end
	end
	return elements
end

function FileList:wrap(offset, anchor)
	local left, right = {}, {}
	for _, row in ipairs(self:layout(offset, anchor)) do
		local entry = self._entries[row.index]
		for i = 1, row.height do
			left[#left + 1] = entry.lines[i]
			right[#right + 1] = i == 1 and entry.right or ""
		end
	end
	return {
		ui.Text(left):area(self._area),
		ui.Text(right):area(self._area):align(ui.Align.RIGHT),
	}
end

function FileList:truncate()
	local left, right = {}, {}
	for _, f in ipairs(self._folder.window) do
		local entity = Entity:new(f)
		left[#left + 1], right[#right + 1] = entity:redraw(), Linemode:new(f):redraw()
		local max = math.max(0, self._area.w - right[#right]:width())
		left[#left]:truncate { max = max, ellipsis = entity:ellipsis(max) }
	end
	return {
		ui.List(left):area(self._area),
		ui.Text(right):area(self._area):align(ui.Align.RIGHT),
	}
end

function FileList:at_row(y)
	if rt.mgr.filename_display == "wrap" then
		return self._folder:at_row(y - 1)
	else
		return self._folder.window[y]
	end
end

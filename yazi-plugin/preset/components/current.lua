Current = {
	_id = "current",
}

function Current:new(area, tab)
	return setmetatable({
		_area = area,
		_tab = tab,
		_folder = tab.current,
	}, { __index = self })
end

function Current:empty()
	local s
	if self._folder.files.filter then
		s = "No filter results"
	else
		local done, err = self._folder.stage()
		s = not done and "Loading..." or not err and "No items" or string.format("Error: %s", err)
	end

	return {
		ui.Text(s):area(self._area):align(ui.Align.CENTER):wrap(ui.Wrap.YES),
	}
end

function Current:reflow() return { self } end

function Current:redraw()
	local files = rt.mgr.filename_display == "wrap" and self._folder.files or self._folder.window
	if #files == 0 then
		return self:empty()
	end

	return FileList:new(self._area, self._folder):redraw()
end

-- Mouse events
function Current:click(event, up)
	local y = event.y - self._area.y + 1
	local file = FileList:new(self._area, self._folder):at_row(y)
	if file then
		Entity:new(file):click(event, up)
	end
end

function Current:scroll(event, step) ya.emit("arrow", { step }) end

function Current:touch(event, step) end

Parent = {
	_id = "parent",
}

function Parent:new(area, tab)
	return setmetatable({
		_area = area,
		_tab = tab,
		_folder = tab.parent,
	}, { __index = self })
end

function Parent:reflow() return { self } end

function Parent:redraw()
	if not self._folder then
		return {}
	end

	return FileList:new(self._area, self._folder):redraw()
end

-- Mouse events
function Parent:click(event, up)
	local y = event.y - self._area.y + 1
	local file = self._folder and FileList:new(self._area, self._folder):at_row(y)
	if file then
		Entity:new(file):click(event, up)
	elseif not up and event.is_left then
		ya.emit("leave", {})
	end
end

function Parent:scroll(event, step) end

function Parent:touch(event, step) end

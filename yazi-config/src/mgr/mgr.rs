use anyhow::{Result, bail};
use serde::Deserialize;
use yazi_codegen::DeserializeOver2;
use yazi_fs::{SortBy, SortFallback};
use yazi_shared::SyncCell;

use super::{FilenameDisplay, MgrRatio, MouseEvents};

#[derive(Debug, Deserialize, DeserializeOver2)]
pub struct Mgr {
	pub ratio: SyncCell<MgrRatio>,

	// Sorting
	pub sort_by:        SyncCell<SortBy>,
	pub sort_sensitive: SyncCell<bool>,
	pub sort_reverse:   SyncCell<bool>,
	pub sort_dir_first: SyncCell<bool>,
	pub sort_translit:  SyncCell<bool>,
	pub sort_fallback:  SyncCell<SortFallback>,

	// Display
	#[serde(default)]
	pub filename_display: FilenameDisplay,
	#[serde(default = "default_filename_max_lines")]
	pub filename_max_lines: u8,

	pub linemode:     String,
	pub show_hidden:  SyncCell<bool>,
	pub show_symlink: SyncCell<bool>,
	pub scrolloff:    SyncCell<u8>,
	pub mouse_events: SyncCell<MouseEvents>,
}

impl Mgr {
	pub(crate) fn reshape(self) -> Result<Self> {
		if self.filename_max_lines == 0 {
			bail!("[mgr].filename_max_lines must be greater than zero.");
		}
		if self.linemode.is_empty() || self.linemode.len() > 20 {
			bail!("[mgr].linemode must be between 1 and 20 characters.");
		}

		Ok(self)
	}
}

fn default_filename_max_lines() -> u8 {
	2
}

#[cfg(test)]
mod tests {
	use super::*;

	fn preset() -> Mgr {
		crate::Preset::yazi().unwrap().mgr
	}

	#[test]
	fn old_configs_keep_truncation() {
		let old = yazi_macro::config_preset!("yazi")
			.lines()
			.filter(|line| !line.starts_with("filename_"))
			.collect::<Vec<_>>()
			.join("\n");
		let config: crate::Yazi = toml::from_str(&old).unwrap();
		assert_eq!(config.mgr.filename_display, FilenameDisplay::Truncate);
		assert_eq!(config.mgr.filename_max_lines, 2);
		let config =
			crate::Preset::yazi().unwrap().deserialize_over("[mgr]\nlinemode = 'size'").unwrap();
		assert_eq!(config.mgr.filename_display, FilenameDisplay::Truncate);
	}

	#[test]
	fn validates_display_strategy_and_height() {
		let config = crate::Preset::yazi()
			.unwrap()
			.deserialize_over("[mgr]\nfilename_display = 'wrap'\nfilename_max_lines = 2")
			.unwrap();
		assert_eq!(config.mgr.filename_display, FilenameDisplay::Wrap);
		assert!(config.mgr.reshape().is_ok());
		assert!(
			crate::Preset::yazi()
				.unwrap()
				.deserialize_over("[mgr]\nfilename_display = 'invalid'")
				.is_err()
		);
		let mut config = preset();
		config.filename_max_lines = 0;
		assert!(config.reshape().is_err());
	}
}

use crate::output::keyboard::VirtualKeyboard;
use crate::output::mouse::VirtualMouse;
use crate::output::pad::VirtualPad;

/// Report a device write failure once per 5 s (repeats suppressed, hot-loop safe).
pub(crate) fn report(device: &str, result: Result<(), String>) {
	if let Err(e) = result {
		crate::style::err_once(&format!("uinput-{device}"), &format!("{device} output error: {e}"));
	}
}

pub struct OutputDevices {
	pub mouse: Option<VirtualMouse>,
	pub kbd: Option<VirtualKeyboard>,
	pub pad: Option<VirtualPad>,
	/// Last forwarded pad axes (lx, ly, rx, ry, lt, rt); used to zero an axis
	/// once when its stick/trigger leaves `virtual` mode.
	pub(crate) pad_last: [Option<f64>; 6],
}

impl OutputDevices {
	fn scroll(&mut self, dir: i32) {
		if let Some(m) = self.mouse.as_mut() {
			report("mouse", m.scroll(dir));
		}
	}

	pub fn move_mouse(&mut self, dx: f64, dy: f64) {
		if let Some(m) = self.mouse.as_mut() {
			report("mouse", m.move_mouse(dx, dy));
		}
	}

	/// Forward stick/trigger axes to the virtual controller. `None` means the
	/// axis is not in `virtual` mode; it is zeroed once if it was forwarded
	/// previously, then left alone.
	/// Sticks are in Lua space (Y positive = up); triggers are 0..255.
	pub fn set_pad_axes(
		&mut self,
		lx: Option<f64>,
		ly: Option<f64>,
		rx: Option<f64>,
		ry: Option<f64>,
		lt: Option<f64>,
		rt: Option<f64>,
	) {
		let incoming = [lx, ly, rx, ry, lt, rt];
		let mut eff = [None; 6];
		let mut sticks = false;
		let mut triggers = false;
		for i in 0..6 {
			eff[i] = match incoming[i] {
				Some(v) => Some(v),
				// axis left virtual mode -> write 0 once
				None if self.pad_last[i].is_some() => Some(0.0),
				None => None,
			};
			self.pad_last[i] = incoming[i];
			if eff[i].is_some() {
				if i < 4 { sticks = true } else { triggers = true }
			}
		}
		if let Some(pad) = self.pad.as_mut() {
			if sticks {
				report("pad", pad.set_sticks(
					(eff[0].unwrap_or(0.0), eff[1].unwrap_or(0.0)),
					(eff[2].unwrap_or(0.0), eff[3].unwrap_or(0.0)),
				));
			}
			if triggers {
				report("pad", pad.set_triggers(eff[4].unwrap_or(0.0), eff[5].unwrap_or(0.0)));
			}
		}
	}

	pub fn apply(&mut self, key: &str, press: bool) {
		// Virtual controller buttons/triggers live in the "pad:" namespace.
		if let Some(name) = key.strip_prefix("pad:") {
			if let Some(pad) = self.pad.as_mut() {
				report("pad", if press { pad.press(name) } else { pad.release(name) });
			}
			return;
		}
		match key {
			"wheel_up" if press => self.scroll(1),
			"wheel_down" if press => self.scroll(-1),
			"wheel_up" | "wheel_down" => {}  // no-op on release
			"left_mouse" | "right_mouse" | "middle_mouse" => {
				if let Some(ref mut kbd) = self.kbd {
					let n = match key { "left_mouse" => 1, "right_mouse" => 2, _ => 3 };
					report("keyboard", if press { kbd.press_mouse(n) } else { kbd.release_mouse(n) });
				}
			}
			_ => {
				if let Some(ref mut kbd) = self.kbd {
					report("keyboard", if press { kbd.press(key) } else { kbd.release(key) });
				}
			}
		}
	}

	pub fn synchronize_all(&mut self) {
		if let Some(ref mut m) = self.mouse { report("mouse", m.synchronize()); }
		if let Some(ref mut k) = self.kbd { report("keyboard", k.synchronize()); }
		if let Some(ref mut p) = self.pad { report("pad", p.synchronize()); }
	}
}

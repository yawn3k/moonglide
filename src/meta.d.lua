---@meta moonglide

--- Controller buttons — physical buttons, stick directions, ring zones.
---@class con_table
---@field a string
---@field b string
---@field x string
---@field y string
---@field dpad_up string
---@field dpad_down string
---@field dpad_left string
---@field dpad_right string
---@field left_shoulder string
---@field right_shoulder string
---@field left_stick string
---@field right_stick string
---@field start string
---@field back string
---@field guide string
---@field left_trigger string
---@field right_trigger string
---@field touchpad_click string
---@field touchpad_touch string
---@field touchpad_touch_left string
---@field touchpad_touch_right string
---@field misc_1 string
---@field paddle_1 string
---@field paddle_2 string
---@field paddle_3 string
---@field paddle_4 string
---@field left_stick_up string
---@field left_stick_down string
---@field left_stick_left string
---@field left_stick_right string
---@field right_stick_up string
---@field right_stick_down string
---@field right_stick_left string
---@field right_stick_right string
---@field left_ring_inner string
---@field left_ring_outer string
---@field right_ring_inner string
---@field right_ring_outer string
con = {}

--- Keyboard keys — letters, modifiers, navigation, function keys.
---@class key_table
---@field esc string
---@field ['1'] string
---@field ['2'] string
---@field ['3'] string
---@field ['4'] string
---@field ['5'] string
---@field ['6'] string
---@field ['7'] string
---@field ['8'] string
---@field ['9'] string
---@field ['0'] string
---@field minus string
---@field equal string
---@field backspace string
---@field tab string
---@field q string
---@field w string
---@field e string
---@field r string
---@field t string
---@field y string
---@field u string
---@field i string
---@field o string
---@field p string
---@field leftbrace string
---@field rightbrace string
---@field enter string
---@field left_control string
---@field a string
---@field s string
---@field d string
---@field f string
---@field g string
---@field h string
---@field j string
---@field k string
---@field l string
---@field semicolon string
---@field apostrophe string
---@field grave string
---@field left_shift string
---@field backslash string
---@field z string
---@field x string
---@field c string
---@field v string
---@field b string
---@field n string
---@field m string
---@field comma string
---@field dot string
---@field slash string
---@field right_shift string
---@field left_alt string
---@field space string
---@field caps_lock string
---@field f1 string
---@field f2 string
---@field f3 string
---@field f4 string
---@field f5 string
---@field f6 string
---@field f7 string
---@field f8 string
---@field f9 string
---@field f10 string
---@field f11 string
---@field f12 string
---@field num_lock string
---@field scroll_lock string
---@field right_control string
---@field sysrq string
---@field right_alt string
---@field home string
---@field up string
---@field page_up string
---@field left string
---@field right string
---@field end string
---@field down string
---@field page_down string
---@field insert string
---@field delete string
---@field left_meta string
---@field right_meta string
---@field zero string
---@field one string
---@field two string
---@field three string
---@field four string
---@field five string
---@field six string
---@field seven string
---@field eight string
---@field nine string
key = {}

--- Mouse buttons and scroll wheel.
---@class mouse_table
---@field left string
---@field right string
---@field middle string
---@field wheel_up string
---@field wheel_down string
mouse = {}

--- Gyro sensitivity configuration (global `gyro` table; rebinding deep-merges).
---@class gyro_config
---@field sensitivity? number|number[]
---@field gyro_sens? number|number[]
---@field calibration? number
---@field in_game_sens? number
---@field deadzone? number
---@field space? string
--- Acceleration curve: receives post-space 2D output speed (deg/s) and returns a multiplier.
---@field acceleration? fun(speed_dps: number): number

--- Gyro configuration table.
---@type gyro_config
gyro = {}

--- Start gyro calibration (collect bias samples).
function gyro_calibrate_start() end
--- Stop gyro calibration and apply bias.
function gyro_calibrate_stop() end
--- Clear the calibration bias and any in-progress calibration samples.
--- This is the only function that resets calibration.
function gyro_calibrate_reset() end

--- Enable gyro (from a binding callback).
function gyro_enable() end
--- Disable gyro (from a binding callback).
function gyro_disable() end
--- Toggle gyro on/off (from a binding callback).
function gyro_toggle() end
--- Enable gyro while the current binding's button is held.
function gyro_hold() end

--- Current gyro bias (rad/s), as set by calibration.
---@return number x
---@return number y
---@return number z
function gyro_get_bias() end

--- Current gyro activation state.
---@return boolean active
---@return string space
---@return number deadzone
function gyro_get_state() end

--- Reset all gyro settings and runtime state to defaults.
--- Calibration bias is preserved; use gyro_calibrate_reset() to clear it.
function gyro_reset() end

--- Clear gyro runtime state (activation, accumulation, fusion, gravity, orientation).
--- Settings and calibration bias are preserved; use gyro_reset() to restore defaults.
function _gyro_clear_state() end

--- Clear all bindings and release held keys.
function reset() end

--- Reset to defaults, then re-load the CLI config file from disk.
function reload() end

--- Yield for N seconds (non-blocking).
---@param seconds number
function wait(seconds) end

--- Log a message at the given level.
---@param level integer
---@param msg string
function log(level, msg) end

--- Hold an output down while the binding button is held.
--- A `key`/`mouse` ref presses a keyboard/mouse output; a `con` ref presses
--- the matching virtual controller button (Linux only).
---@param key string
function press(key) end

--- Tap an output (press then release).
---@param key string
---@param opts? {press_time?: integer}
function instant(key, opts) end

--- Release a previously pressed output.
---@param key string
function release(key) end

--- Toggle an output between held and released.
---@param key string
function toggle(key) end

--- Check if a button is currently held.
---@param button string
---@return boolean
function held(button) end

--- The button that triggered the current binding callback.
---@type string
_current_btn = ""

--- @class binding_opts
--- @field delay? integer ms delay for hold bindings

--- @class double_press_opts
--- @field window? integer ms window for double-press

--- @class bind_table
--- @field press fun(button: string, action: string|fun())
--- @field tap fun(button: string, action: string|fun())
--- @field hold fun(button: string, action: string|fun(), opts?: binding_opts)
--- @field release fun(button: string, action: string|fun())
--- @field chord fun(buttons: string[], action: string|fun())
--- @field double_press fun(button: string, action: string|fun(), opts?: double_press_opts)
--- @field modeshift fun(modifiers: string[], button: string, action: string|fun())
bind = {}

--- @class unbind_table
--- @field press fun(button: string)
--- @field release fun(button: string)
--- @field tap fun(button: string)
--- @field hold fun(button: string)
unbind = {}

--- Gyro acceleration curve helpers.
---@class curve_table
---@field precision fun(config?: curve_precision_config): fun(speed_dps: number): number
---@field linear fun(config?: curve_linear_config): fun(speed_dps: number): number

---@class curve_precision_config
---@field threshold? number  -- dps at which factor reaches 1.0 (default 5)
---@field min_factor? number -- multiplier at 0 dps (default 0)

---@class curve_linear_config
---@field threshold? number -- dps at which factor reaches max (default 20)
---@field min? number       -- multiplier at 0 dps (default 1)
---@field max? number       -- multiplier at threshold (default 2)
curve = {}

---@type integer
log_level = 0
---@type integer
hold_press_time = 400
---@type integer
instant_press_time = 40
---@type integer
double_press_window = 200

--- Stick processing configuration: global defaults with per-stick overrides.
---@class sticks_config
---@field mode? string             -- "movement" (default) or "virtual" (forward to the virtual controller)
---@field diagonal_angle? number
---@field inner_deadzone? number|number[]
---@field outer_deadzone? number|number[]
---@field ring_position? number
---@field undeadzone? number     -- virtual mode: remap normalized output to [undeadzone, 1]
--- Acceleration: receives the post-deadzone/post-undeadzone magnitude (0–1) and
--- returns a multiplier for the portion above `undeadzone` (`nil` = 1).
---@field acceleration? fun(magnitude: number): number

--- Per-stick override table for the left/right stick.
---@class sticks_per_stick
---@field mode? string
---@field diagonal_angle? number
---@field inner_deadzone? number|number[]
---@field outer_deadzone? number|number[]
---@field ring_position? number
---@field undeadzone? number
---@field acceleration? fun(magnitude: number): number   -- per-stick override

---@type sticks_config
sticks = {
	mode = "movement",
	diagonal_angle = 22.5,
	inner_deadzone = 0.15,
	outer_deadzone = 1.0,
	ring_position = 0.8,
	undeadzone = 0,
	left = {},
	right = {},
}

--- Per-trigger override table for the left/right trigger.
---@class triggers_per_trigger
---@field mode? string          -- "binary" or "virtual"
---@field threshold? integer

--- Trigger processing configuration: global defaults with per-trigger overrides.
---@class triggers_config
---@field mode? string                   -- "binary" (default) or "virtual" (forward analog to the virtual controller)
---@field threshold? integer             -- axis value that counts as pressed (binary mode)
---@field left? triggers_per_trigger
---@field right? triggers_per_trigger

---@type triggers_config
triggers = {
	mode = "binary",
	threshold = 3000,
	left = {},
	right = {},
}

---@type boolean
_touchpad_touching = false
---@type number
_touchpad_x = 0
---@type number
_touchpad_y = 0
---@type number
_touchpad_pressure = 0
---@type table<integer, {x: number, y: number, pressure: number}>
_touchpad_fingers = {}

--- Per-axis gyro calibration bias (rad/s); persists across reset()/reload(),
--- gyro_reset(), and controller reconnects. Only gyro_calibrate_reset() clears it.
---@type number
_gyro_bias_x = 0
---@type number
_gyro_bias_y = 0
---@type number
_gyro_bias_z = 0

--- Latest raw gyro sample (rad/s, before bias subtraction).
---@type {x: number, y: number, z: number}
_gyro_raw = {}

--- Latest raw accelerometer sample (m/s²).
---@type {x: number, y: number, z: number}
_accel_raw = {}

--- Estimated gravity direction; frozen unless the gyro space is player/world.
---@type {x: number, y: number, z: number}
_gravity = {}

--- Current orientation quaternion; frozen unless the gyro space is player/world.
---@type {x: number, y: number, z: number, w: number}
_orientation = {}

---@class frame_events
---@field pressed string[]
---@field released string[]
---@field pad? { lx?: number, ly?: number, rx?: number, ry?: number, lt?: number, rt?: number }

--- Per-frame stick, ring, and trigger processing for one controller.
--- `movement` sticks emit direction/ring buttons; `virtual` sticks forward their
--- deadzone-processed axis to the virtual controller (rings still fire, no cross-gate).
---@param which integer controller instance id
---@param lx number left stick X (raw axis value)
---@param ly number left stick Y (raw axis value, positive = up)
---@param rx number right stick X (raw axis value)
---@param ry number right stick Y (raw axis value, positive = up)
---@param lt number left trigger (raw axis value)
---@param rt number right trigger (raw axis value)
---@return frame_events
function process_sticks(which, lx, ly, rx, ry, lt, rt) end

--- Per-frame touchpad zone processing for one controller.
---@param id integer controller instance id
---@return frame_events
function process_touchpad(id) end

--- Per-frame gyro processing; returns sub-pixel movement for this frame.
---@param gx number raw gyro X (rad/s)
---@param gy number raw gyro Y (rad/s)
---@param gz number raw gyro Z (rad/s)
---@param dt number frame time in seconds
---@return {dx?: integer, dy?: integer}
function process_gyro(gx, gy, gz, dt) end

--- Called once per frame with the latest gyro + accelerometer sample.
---@param gx number raw gyro X (rad/s)
---@param gy number raw gyro Y (rad/s)
---@param gz number raw gyro Z (rad/s)
---@param ax number raw accelerometer X (m/s²)
---@param ay number raw accelerometer Y (m/s²)
---@param az number raw accelerometer Z (m/s²)
---@param dt number frame time in seconds
---@param is_gyro boolean
function on_sensor_event(gx, gy, gz, ax, ay, az, dt, is_gyro) end

--- Called when a button, stick direction, trigger, or touchpad zone goes down.
---@param name string
function on_btn_down(name) end

--- Called when a button, stick direction, trigger, or touchpad zone goes up.
---@param name string
function on_btn_up(name) end

--- Called once per frame after input processing; override to run per-frame logic.
function on_update() end

--- User per-frame callback, invoked from on_update(). Keys pressed with press()
--- are released on the next frame unless pressed again.
function update() end

--- Clear per-controller stick, trigger, and touchpad state on disconnect.
---@param id integer controller instance id
function cleanup_controller(id) end

--- Register a callback to run after reset()/reload() restores the core and DSL.
---@param fn fun()
function on_reset(fn) end

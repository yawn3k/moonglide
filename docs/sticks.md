# Analog Inputs

## Sticks

Analog sticks can produce virtual directional buttons and ring buttons based on deflection.

## Stick direction buttons

Virtual buttons that fire when the stick is pushed in a direction through a cross-gate:

| Button | Direction |
|--------|-----------|
| `con.left_stick_up` | Left stick pushed up |
| `con.left_stick_down` | Left stick pushed down |
| `con.left_stick_left` | Left stick pushed left |
| `con.left_stick_right` | Left stick pushed right |
| `con.right_stick_up` | Right stick pushed up |
| `con.right_stick_down` | Right stick pushed down |
| `con.right_stick_left` | Right stick pushed left |
| `con.right_stick_right` | Right stick pushed right |

```lua
bind.press(con.left_stick_up, key.w)
bind.press(con.left_stick_down, key.s)
bind.press(con.left_stick_left, key.a)
bind.press(con.left_stick_right, key.d)
```

### Cross-gate detection

Directions are computed from the deadzone-processed stick position using a cross-gate. Each quadrant is split into three zones by `sticks.diagonal_angle` (default 22.5°), the half-width of the diagonal band:

| Zone (angle off the nearest cardinal axis) | Directions |
|---------------------------------------------|------------|
| Below `45° − sticks.diagonal_angle` (e.g. < 22.5°) | Cardinal only (e.g. `left_stick_left`) |
| Within the diagonal band (e.g. 22.5°–67.5°) | Both adjacent (e.g. `left_stick_left` + `left_stick_up`) |
| Above `45° + sticks.diagonal_angle` (e.g. > 67.5°) | The other cardinal only (e.g. `left_stick_up`) |

Nothing fires while the stick is inside the deadzone. To suppress diagonal bindings, use chords with an empty callback:

```lua
bind.chord({con.left_stick_up, con.left_stick_right}, "")
bind.chord({con.left_stick_up, con.left_stick_left}, "")
bind.chord({con.left_stick_down, con.left_stick_right}, "")
bind.chord({con.left_stick_down, con.left_stick_left}, "")
```

## Deadzones

Deadzones control the analog-to-digital threshold for stick direction buttons. All stick settings live under the `sticks` config table (global defaults with per-stick overrides).

```lua
sticks = {
	mode = "movement",
	diagonal_angle = 22.5,
	inner_deadzone = 0.15,
	outer_deadzone = 1.0,
	ring_position = 0.8,
}
```

Assigning `sticks = { ... }` deep-merges into the built-in defaults, so partial tables are fine — only the keys you set are overridden. Per-stick overrides live at `sticks.left.*` / `sticks.right.*` and survive rebinding.

| Setting | Default | Description |
|---------|---------|-------------|
| `sticks.mode` | `"movement"` | Stick processing mode: `"movement"` (direction buttons + rings) or `"virtual"` (forward the stick to the virtual controller). |
| `sticks.left.mode` | `"movement"` | Left stick override: `"movement"` or `"virtual"`. |
| `sticks.right.mode` | `"movement"` | Right stick override: `"movement"` or `"virtual"`. |
| `sticks.diagonal_angle` | 22.5 | Half-angle (degrees) of the diagonal band. Lower = diagonals require a steeper tilt. |
| `sticks.inner_deadzone` | 0.15 | Fraction of full deflection (0–1). Number = circular deadzone (JSM-style, applied to the stick magnitude); `{h, v}` table = per-axis cross/square. |
| `sticks.outer_deadzone` | 1.0 | Fraction of full deflection (0–1). Stick at or above this produces full output: full direction in movement mode, full axis value in virtual mode. Beyond it stays full. |
| `sticks.undeadzone` | 0 | Virtual stick only: remap the normalized output to `[undeadzone, 1]` to skip a game's built-in deadzone (0–0.99; values are clamped with an error). |
| `sticks.acceleration` | nil | Virtual stick only: function `(magnitude) -> multiplier` applied after the undeadzone remap. It scales only the portion above `undeadzone`; the result is clamped to full deflection. See [acceleration notes](#acceleration-notes). |
| `sticks.left.diagonal_angle` | 22.5 | Left stick override. |
| `sticks.left.inner_deadzone` | 0.15 | Left stick override. |
| `sticks.left.outer_deadzone` | 1.0 | Left stick override. |
| `sticks.right.diagonal_angle` | 22.5 | Right stick override. |
| `sticks.right.inner_deadzone` | 0.15 | Right stick override. |
| `sticks.right.outer_deadzone` | 1.0 | Right stick override. |
| `sticks.left.undeadzone` / `sticks.right.undeadzone` | 0 | Per-stick undeadzone override. |
| `sticks.left.acceleration` / `sticks.right.acceleration` | nil | Per-stick acceleration override. |

### Processing

A scalar `sticks.inner_deadzone` uses a **circular** deadzone (JSM-style):

1. If the stick's magnitude ≤ inner threshold → zeroed (nothing fires)
2. If magnitude is between inner and outer → radially rescaled from 0–1 over the band, angle preserved
3. If magnitude ≥ outer → capped at the outer radius

A `{h, v}` table uses a **per-axis** (cross/square) deadzone:

1. Per axis: if |value| ≤ that axis's threshold → zeroed
2. Per axis: if between inner and outer → linearly rescaled from 0–1 over the band
3. Per axis: if ≥ outer → full deflection (1 or −1)

```lua
sticks.inner_deadzone = 0.3   -- ignore stick until 30% (circular)
sticks.outer_deadzone = 1.0   -- max direction at full tilt
```

### Cross/square deadzones

Pass a `{horizontal, vertical}` table to `sticks.inner_deadzone` for a per-axis (cross/square) deadzone — each axis is zeroed independently until it crosses its own threshold:

```lua
sticks.inner_deadzone = { 0.05, 0.2 }  -- horizontal 5%, vertical 20%
```

Here a strafe with a vertical tilt below 20% snaps to pure horizontal, so UP/DOWN only fires once the vertical axis genuinely crosses 0.2. Each surviving axis is linearly rescaled from its threshold to its full-deflection threshold. A scalar (e.g. `0.15`) instead uses the circular deadzone above.

### Harder diagonals

By default a direction pair fires once the stick tilts ≥22.5° off the nearest cardinal axis. Lower `sticks.diagonal_angle` to require a steeper tilt before the second axis joins — useful when strafing (A/D) accidentally triggers W/S:

```lua
sticks.diagonal_angle = 12   -- UP/DOWN only joins at ≥33° tilt
```

With `12`, a strafe tilted 26° fires pure `left_stick_left`; only deliberate 33°+ tilts produce `left_stick_left` + `left_stick_up`. The default `22.5` matches the original behavior. The angle is measured on the deadzone-processed position: the circular (scalar) deadzone preserves the stick angle, so it maps 1:1 to the raw tilt, while a per-axis table's rescale shifts angles, so the effective diagonal threshold moves slightly with the `{h, v}` values.

## Virtual stick mode

Set a stick's mode to `"virtual"` to forward its position to the virtual controller (Linux only):

```lua
sticks.mode = "virtual"        -- both sticks
sticks.left.mode = "virtual"   -- or per stick
sticks.right.mode = "movement" -- the other keeps direction buttons
```

In `"virtual"` mode:

- **No cross-gate direction buttons** are produced for that stick.
- **Ring buttons still fire** (`con.left_ring_inner` / `con.left_ring_outer` etc.), so ring bindings such as autosprint keep working.
- The stick is forwarded as a **deadzone-normalized** analog value: the same inner/outer deadzone processing as movement mode, scaled to the virtual controller's axis range (`outer_deadzone` = full axis). Y is forwarded as up = positive.
- **Non-uniform deadzones** (`{h, v}`) are not supported for forwarding: a warning is printed once and the first (horizontal) value is used as a scalar deadzone.
- **Undeadzone** pre-compensates a game's built-in deadzone: the normalized magnitude `n` is forwarded as `u + n × (1 − u)`, so a game deadzone of `u` is skipped. At rest the stick stays centered (no direction); the first movement past your deadzone jumps to ≈ `u`. Values above 0.99 are clamped with an error message.
- **Acceleration** is an optional function `(magnitude) -> multiplier` that runs **after** the undeadzone remap — with `undeadzone = 0.5` its input starts at 0.5 instead of 0. It scales only the portion above the undeadzone (`out = u + (m − u) × multiplier`), so the baseline stays at `u` and the curve shapes the movement above it. The multiplier is applied radially (direction preserved) and the result is clamped to full deflection. Its input units are 0–1, not the gyro curve units.

```lua
sticks.left.mode = "virtual"
sticks.left.inner_deadzone = 0.05
sticks.left.outer_deadzone = 1.0
```

Compensate for a game that applies a 0.25 deadzone of its own:

```lua
sticks.right.mode = "virtual"
sticks.right.undeadzone = 0.25
```

Shape the response with a custom function (input and output are 0–1):

```lua
sticks.right.acceleration = function(magnitude)
    return 0.6 + 0.4 * magnitude   -- finer near the deadzone, full at full tilt
end
```

Combine both — skip a game's 0.25 deadzone, then shape the growth above it
(the undeadzone baseline is preserved):

```lua
sticks.right.mode = "virtual"
sticks.right.undeadzone = 0.25
sticks.right.acceleration = function(magnitude)
    return 0.8 + 0.2 * magnitude
end
```

#### Acceleration notes

- The function is called **once per stick per frame**, only for `virtual` sticks, and only while the stick is outside the deadzone — it is never called at rest.
- A non-function value is reported once and ignored (no acceleration).
- Returning `nil` is treated as a multiplier of `1`; any other return value must be a number.
- The input is the post-deadzone/post-undeadzone magnitude (0–1). Don't pass the gyro curve helpers (`curve.precision` / `curve.linear`) directly — their thresholds are in deg/s (defaults 5 and 20), which is the wrong scale for sticks.

## Ring buttons

Ring buttons are virtual buttons based on stick deflection. The ring radius is the physical `sqrt(x² + y²)` in 0–1 measured from raw (pre-deadzone) values, so the threshold compares against the stick's actual position regardless of the deadzone shape. However, no ring button fires until the stick is pushed past the deadzone — a stick resting inside the deadzone produces no ring state.

| Button | Description |
|--------|-------------|
| `con.left_ring_inner` | Left stick past the deadzone but below the position threshold |
| `con.left_ring_outer` | Left stick past the deadzone and at or above the position threshold |
| `con.right_ring_inner` | Right stick past the deadzone but below the position threshold |
| `con.right_ring_outer` | Right stick past the deadzone and at or above the position threshold |

| Setting | Default | Description |
|---------|---------|-------------|
| `sticks.left.ring_position` | 0.8 | Fraction of full deflection (0–1). Inner ring below this, outer ring above. |
| `sticks.right.ring_position` | 0.8 | Same for right stick |

```lua
sticks.ring_position = 0.8
bind.press(con.left_ring_outer, key.r)
bind.press(con.left_ring_inner, key.left_shift)
```

The ring is suppressed while the stick is inside the deadzone (deadzone-processed position is zero), then uses the raw radius (0–1):

- **Inner** ring: active when `past_deadzone and raw_radius < position`
- **Outer** ring: active when `past_deadzone and raw_radius > position`

## Triggers

Analog triggers can act as digital buttons via a threshold, or be forwarded
analog to the virtual controller.

### Trigger configuration

```lua
triggers = {
	mode = "binary",       -- "binary" (default) or "virtual"
	threshold = 3000,      -- axis value (0–32767) that counts as pressed
	left = {},             -- per-trigger overrides
	right = {},
}
```

The old global `trigger_threshold` was replaced by `triggers.threshold` — update
configs that still set it.

Per-trigger settings fall back to the global value, like `sticks`:

```lua
triggers.left.mode = "virtual"    -- only the left trigger forwards analog
triggers.right.threshold = 1000   -- right trigger presses earlier
```

| Setting | Default | Description |
|---------|---------|-------------|
| `triggers.mode` | `"binary"` | `"binary"` = digital press/release at the threshold; `"virtual"` = forward the analog value to the virtual controller (Linux only) and emit no press events. |
| `triggers.threshold` | 3000 | Axis value (0–32767) that must be exceeded to count as "pressed" in binary mode. |
| `triggers.left.mode` / `triggers.right.mode` | — | Per-trigger mode override. |
| `triggers.left.threshold` / `triggers.right.threshold` | — | Per-trigger threshold override. |

In `"virtual"` mode the trigger value is forwarded as 0–255 (the virtual
controller's trigger range); it produces no `con.left_trigger` /
`con.right_trigger` press events.

### Usage

Trigger names: `con.left_trigger`, `con.right_trigger`

Triggers generate press/release events like physical buttons (debounced at 50 ms):

```lua
bind.press(con.left_trigger, function()
    press(key.left_control)
end)
bind.release(con.left_trigger, function()
    instant(key.four)
end)
```

With `triggers.threshold = 3000`, the trigger must be pressed past ~9% (3000/32767) to activate. Increase the threshold for a stiffer activation point.

## Touchpad

The DualSense touchpad is polled every frame. Position data is exposed via Lua globals, and zone buttons fire through the normal `handle_btn_down/up` pipeline.

### Position globals

Updated every frame:

| Global | Type | Range | Description |
|--------|------|-------|-------------|
| `_touchpad_touching` | bool | — | Any finger on touchpad |
| `_touchpad_x` | float | 0–1 | Primary finger X position (0=left, 1=right) |
| `_touchpad_y` | float | 0–1 | Primary finger Y position (0=top, 1=bottom) |
| `_touchpad_pressure` | float | 0–1 | Primary finger pressure |
| `_touchpad_fingers` | table | — | `{ [finger_id] = { x, y, pressure } }` for multitouch |

### Zone buttons

| Button | Condition |
|--------|-----------|
| `con.touchpad_touch` | Any finger on any zone |
| `con.touchpad_touch_left` | Any finger with x < 0.5 |
| `con.touchpad_touch_right` | Any finger with x ≥ 0.5 |

```lua
bind.press(con.touchpad_touch_right, gyro_hold)
```

### Overriding `process_touchpad()`

The default implementation checks both halves of the touchpad and emits press/release events for the three zone buttons. Override it for custom zone layouts:

```lua
local builtin_touchpad = process_touchpad
function process_touchpad(id)
    local result = builtin_touchpad(id)
    -- add custom logic (e.g. trackpad clicks)
    return result
end
```

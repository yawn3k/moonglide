# Bindings & Actions

Bindings map controller buttons to actions. Each binding has a **button name**, an **event type** (when it fires), and an **action** (function or string shorthand).

## Binding syntax

```lua
bind.event(button, action, opts?)
```

- `button` — a button name from the `con` table (see [keys.md](keys.md))
- `action` — a function, or a reference from `key`/`mouse` (auto-wrapped, see below)
- `opts` — optional table with per-binding settings

Use the built-in tables for autocomplete-friendly names:

| Table | What it holds |
|-------|--------------|
| `con` | Controller buttons, stick directions, ring zones |
| `key` | Keyboard keys |
| `mouse` | Mouse buttons |

String literals like `"a"` or `"space"` are **not** accepted — you must use the table syntax (`con.a`, `key.space`, `mouse.left`). This gives you autocomplete in editors with LuaLS support.

## Event types

### `bind.press(button, action)`

Fires when the button is pressed down. If the action uses `press(key)`, that key stays held until the button is released.

```lua
bind.press(con.a, key.space)              -- string shorthand
bind.press(con.b, function()              -- function
    press(key.left_control)
    press(key.left_shift)
end)
```

### `bind.tap(button, action)`

Fires on quick press-release (held < default hold_delay or 180 ms). Ignores longer holds so tap and hold can coexist on the same button. When both `bind.tap` and `bind.hold` exist on the same button, the tap window matches the hold delay to eliminate dead zone gap.

```lua
bind.tap(con.x, mouse.left)
bind.tap(con.y, function()
    instant(key.e, { press_time = 20 })
end)
```

String shorthand auto-wraps as `instant(...)`:

```lua
bind.tap(con.x, key.e)  -- same as → function() instant(key.e) end
```

### `bind.hold(button, action, opts?)`

Fires after the button is held for a delay. Default delay is `hold_press_time` (400 ms). Override per-binding with `{delay = ms}`.

```lua
bind.hold(con.x, function()
    press(key.r)      -- reload
end, { delay = 800 })
```

Does **not** fire on taps (< 180 ms), so tap and hold can coexist on the same button.

String shorthand auto-wraps as `press(...)`:

```lua
bind.hold(con.x, key.r)  -- same as → function() press(key.r) end
```

### `bind.release(button, action)`

Fires when the button is released.

```lua
bind.release(con.left_shoulder, function()
    release(key.q)
end)
bind.release(con.b, function()
    instant(key.left_alt)
end)
```

String shorthand auto-wraps as `instant(...)`:

```lua
bind.release(con.b, key.left_alt)  -- same as → function() instant(key.left_alt) end
```

### `bind.chord({buttons}, action)`

Fires when **all** specified buttons are held simultaneously. Individual button press and release bindings for the chorded buttons are suppressed while the chord is active.

```lua
bind.chord({con.left_shoulder, con.right_shoulder}, key.f)
```

When a chord fires, its members' individual press/release outputs are retroactively handled: earlier members' presses are superseded by the chord, and if a member is released while the chord is still holding the remaining members, the chord key is released and surviving members re-fire their individual presses.

String shorthand auto-wraps as `press(...)`:

```lua
bind.chord({con.left_shoulder, con.right_shoulder}, key.f)  -- same as → function() press(key.f) end
```

### `bind.double_press(button, action, opts?)`

Fires when the button is pressed twice within the window. Default window is `double_press_window` (200 ms). Override with `{window = ms}`.

If the same button also has a `bind.tap`, a lone tap is deferred until the window expires: a second press within the window fires the double-press instead, otherwise the tap fires.

```lua
bind.double_press(con.b, function()
    instant(key.tab)
end, { window = 300 })
```

String shorthand auto-wraps as `instant(...)`:

```lua
bind.double_press(con.b, key.tab)  -- same as → function() instant(key.tab) end
```

### `bind.modeshift({modifiers}, action_button, fn)`

**Modeshift** — fires `fn` when **all** `modifiers` are held and `action_button` is pressed. The press is consumed: `bind.release` for `action_button` is suppressed on release, and press bindings for `action_button` are skipped while the modeshift is active.

If the modifier is pressed *after* the action button is already held, the held button is retroactively consumed so its `bind.release` is also suppressed.

```lua
bind.modeshift({con.left_trigger, con.right_trigger}, con.a, function()
    press(key.left_control)
    instant(key.z)   -- ctrl+z (undo)
end)
```

String shorthand auto-wraps as `press(...)`:

```lua
bind.modeshift({con.left_shoulder}, con.x, key.f)  -- same as → function() press(key.f) end
```

## Virtual controller output

On Linux, a virtual Xbox 360 controller is created at startup. Games and SDL
see it as an Xbox 360 controller; its raw evdev name is `Moonglide Controller`
(visible in tools like `evtest`). It is **Linux only** — on Windows the
bindings compile but the virtual pad is unavailable — and rumble/force feedback
is not implemented yet.

A `con.*` ref used as an **action** targets that controller instead of the
keyboard/mouse:

```lua
bind.press(con.x, con.b)          -- physical X holds virtual B
bind.tap(con.b, con.a)            -- physical B taps virtual A
bind.press(con.a, function()
    press(con.left_shoulder)      -- same dispatch inside callbacks
end)
```

This works anywhere an action is accepted: `bind.press`, `bind.release`,
`bind.tap`, `bind.hold`, `bind.double_press`, `bind.chord`, `bind.modeshift`,
and the `press` / `release` / `instant` / `toggle` helpers.

Available outputs are the Xbox 360 controls: `a`, `b`, `x`, `y`,
`left_shoulder`, `right_shoulder`, `left_trigger`, `right_trigger` (digital:
press = fully pressed axis), `back`, `start`, `guide`, `left_stick`,
`right_stick` (stick clicks), and `dpad_up` / `dpad_down` / `dpad_left` /
`dpad_right`. Everything else on the input side — stick directions, rings,
touchpad, paddles, `misc_1` — is input-only and is ignored as an output.

Sticks and triggers can also be forwarded continuously via
`sticks.<side>.mode = "virtual"` and `triggers.<side>.mode = "virtual"` — see
[sticks.md](sticks.md).

## Action helpers

Helpers callable inside binding callbacks to manipulate keyboard, mouse, and virtual controller output.

Inside any callback, the read-only variable `_current_btn` holds the button name that triggered the binding:

```lua
bind.press(con.a, function()
    print("triggered by: " .. _current_btn)
end)
```

### `press(key)`

Hold a key down while the binding button is held. The key is automatically released when the button comes up.

```lua
bind.press(con.dpad_up, function()
    press(key.w)
end)
```

### `instant(key, opts?)`

Tap a key — press and release after `instant_press_time` ms (default 40). Pass `{press_time = N}` for a per-key override.

```lua
bind.tap(con.x, function()
    instant(mouse.left, { press_time = 20 })
end)
```

### `release(key)`

Release a key that was previously pressed. Typically used in `bind.release` handlers.

```lua
bind.press(con.dpad_left, function()
    press(key.a)
end)
bind.release(con.dpad_left, function()
    release(key.a)
end)
```

### `toggle(key)`

Alternate a key between held and released on each press.

```lua
bind.tap(con.start, function()
    toggle(key.left_meta)
end)
```

### `held(button)`

Check if a button is currently held down. Returns `true`/`false`. Useful for conditional logic inside callbacks.

```lua
bind.press(con.touchpad_touch, function()
    if held(con.left_shoulder) then
        -- ADS + gyro: use different sensitivity
        gyro_enable()
    else
        gyro_disable()
    end
end)
```

### Calibration

```lua
bind.press(con.b, function()
    gyro_calibrate_start()
    wait(2)
    gyro_calibrate_stop()
end)
```

## Per-frame callback

Define `function update()` to run logic every frame (~1000 Hz). Inside `update()`, `held()`, `press()`, `release()`, `gyro_enable()`, etc. all work with live controller state.

Keys pressed via `press()` inside `update()` are automatically released on the next frame if `press()` is not called again — no explicit `release()` needed.

```lua
function update()
    -- gyro on touchpad touch
    if held(con.touchpad_touch) then
        gyro_enable()
    else
        gyro_disable()
    end

    -- movement keys
    if held(con.left_stick_up) then press(key.w) end
    if held(con.left_stick_left) then press(key.a) end
    if held(con.left_stick_down) then press(key.s) end
    if held(con.left_stick_right) then press(key.q) end
end
```

`bind.*` and `update()` coexist — use `bind.press`/`chord`/`modeshift` for event-driven actions, `update()` for stateful conditional logic.

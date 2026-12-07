# Configuration & CLI

## Loading a config

```bash
moonglide [config.lua]
```

- **No arguments** — starts with defaults, no bindings loaded
- **`config.lua`** — load the given Lua config file on startup

The entire script runs on startup. Bindings, gyro config, and globals are all set via Lua globals and function calls.

## Generating editor autocomplete definitions

```bash
moonglide --gen-meta [path]
```

Writes a `moonglide.d.lua` definition file that LuaLS uses for autocomplete and hover docs on all tables (`con.*`, `key.*`, `mouse.*`, `bind.*`) and config globals. Defaults to `moonglide.d.lua` in the current directory.

Add the path to your editor's `Lua.workspace.library` for autocomplete in any project:

```json
{
  "Lua.workspace.library": ["/path/to/moonglide.d.lua"]
}
```

## REPL (read-eval-print loop)

While Moonglide is running, type Lua expressions at the terminal. Each expression is evaluated immediately.

```lua
> sticks.inner_deadzone = 0.25
> ok
> bind.press(con.guide, key.esc)
> ok
```

After each REPL command, the following globals are re-read and applied immediately:

- `log_level`
- `triggers.mode`, `triggers.threshold`
- `triggers.left.*`, `triggers.right.*`
- `instant_press_time`
- `double_press_window`
- `sticks.mode`, `sticks.left.mode`, `sticks.right.mode`
- `sticks.undeadzone`, `sticks.left.undeadzone`, `sticks.right.undeadzone`
- `sticks.acceleration`, `sticks.left.acceleration`, `sticks.right.acceleration`
- `sticks.inner_deadzone`, `sticks.outer_deadzone`
- `sticks.left.inner_deadzone`, `sticks.left.outer_deadzone`
- `sticks.right.inner_deadzone`, `sticks.right.outer_deadzone`
- `sticks.diagonal_angle`
- `sticks.left.diagonal_angle`, `sticks.right.diagonal_angle`
- `sticks.ring_position`, `sticks.left.ring_position`, `sticks.right.ring_position`
- Any `bind.*` calls
- `reset()`, `reload()`, `gyro_*` calls

Only `hold_press_time` is read at config load only (not re-read from REPL).

### REPL commands

| Command | Effect |
|---------|--------|
| `reset()` | Clear all bindings, gyro state, stick state, trigger state, config globals; release all held keys. Gyro calibration bias (`_gyro_bias_x/y/z`) is preserved — use `gyro_calibrate_reset()` to clear it. Cached modules are dropped so `require()` re-executes plugins; plugins can register `on_reset(fn)` hooks that run after the core + DSL restore. |
| `reload()` | Same as `reset()`, then re-load the CLI config file from disk |
| `gyro_enable()` / `gyro_disable()` | Toggle gyro on/off |
| `gyro_calibrate_start()` / `gyro_calibrate_stop()` | Run gyro bias calibration |
| `gyro_calibrate_reset()` | Clear the gyro calibration bias |

## `require()` — loading additional files

The config directory is automatically added to Lua's `package.path`. Put helper modules next to your config and require them:

```lua
-- my_config.lua
local gyro_curve = require("gyro_curve")
local stick_overrides = require("special_sticks")
```

```lua
-- gyro_curve.lua (in the same directory)
return {
    sensitivity = 2.0,
    smoothing = 0.3,
}
```

## `reset()` — resetting to defaults

```lua
reset()         -- clears all bindings, gyro, sticks, triggers, config globals; releases all held keys
```

Clears everything set by the config back to defaults. Used from the REPL to load a different config:

```lua
> reset()
> ok
> dofile("./new_config.lua")
> ok
```

Or as a panic button:

```lua
bind.press(con.guide, function()
    reset()
    print("everything cleared")
end)
```

## `reload()` — reset and re-load CLI config

```lua
reload()        -- same as reset(), then re-reads the CLI config file from disk
```

Convenience function that combines `reset()` with re-loading the config specified on the command line (`moonglide ./config.lua`). Useful after editing your config without restarting:

```lua
> reload()
> ok
```

A no-op (just reset) if no config was specified at launch.

## Timing globals

Set these in your config or from the REPL:

| Global | Default | Description |
|--------|---------|-------------|
| `hold_press_time` | 400 | Default ms delay for `bind.hold` (overridable per-binding with `{delay=N}`). Read at config load only, not re-read from REPL. |
| `instant_press_time` | 40 | How long `instant(key)` holds the key before releasing (ms) |
| `double_press_window` | 200 | Default ms window for `bind.double_press` (overridable with `{window=N}`) |

### `wait(seconds)`

Yield a binding's coroutine for `seconds` (non-blocking — other bindings still fire during the wait). Useful for timed sequences.

```lua
bind.press(con.y, function()
    press(key.f)
    wait(0.5)
    instant(key.e)
end)
```

## `_current_btn`

Inside binding callbacks, the read-only variable `_current_btn` holds the button name that triggered the binding:

```lua
bind.press(con.a, function()
    print("pressed: " .. _current_btn)  -- prints "pressed: a"
end)
```

## Logging

| Global | Default | Description |
|--------|---------|-------------|
| `log_level` | 0 | 0 = errors/info only, 1 = controller buttons, triggers, calibration progress |

Use `log(level, "msg")` inside binding functions for custom log messages:

```lua
bind.press(con.guide, function()
    log(1, "guide button pressed")
end)
```

## Exit

Press `Ctrl+C` to quit Moonglide.

## Output styling

Console output uses ANSI escape codes:

| Style | Used for |
|-------|----------|
| Bold green | Config loaded, calibration events, controller found |
| Bold yellow | Warnings (no config, config errors) |
| Bold red | Errors (SDL/init failures, REPL errors) |
| Dim | Instruction text, log messages, calibration progress |
| Green | REPL `> ok` |
| Yellow | Controller disconnected |

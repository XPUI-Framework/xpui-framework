# Documentation

[`../README.md`](../README.md) is the front page. Every document in this
repository, and what each is for:

| | |
|---|---|
| [reference.md](reference.md) | the whole of the public API, by area |
| [reference/lists.md](reference/lists.md) | lists, rows, sections and dividers |
| [reference/navigation.md](reference/navigation.md) | opening and closing screens, the two screen roots, and button hints |
| [reference/screens.md](reference/screens.md) | the `Screen` trait |
| [reference/views.md](reference/views.md) | the `View` trait, boxing and measuring |
| [reference/stacks.md](reference/stacks.md) | stacks, the stack macros and alignment |
| [reference/layout.md](reference/layout.md) | spacers, padding and scrolling |
| [reference/modifiers.md](reference/modifiers.md) | taps, frames and flexible space on any view |
| [reference/text.md](reference/text.md) | text and fonts |
| [reference/images.md](reference/images.md) | bitmaps and icons |
| [reference/controls.md](reference/controls.md) | how a value control is driven, and sliders |
| [reference/steppers.md](reference/steppers.md) | steppers |
| [reference/dialogs.md](reference/dialogs.md) | modal dialogs and scrims |
| [reference/indicators.md](reference/indicators.md) | progress bars |
| [reference/boards.md](reference/boards.md) | boards of cells: one view and one interaction for many targets |
| [reference/input.md](reference/input.md) | buttons, swipes, touch, and how input reaches a screen |
| [reference/key-rows.md](reference/key-rows.md) | the keys along the bottom edge |
| [reference/interactions.md](reference/interactions.md) | how a view declares where it can be touched and focused |
| [reference/triggers.md](reference/triggers.md) | what an interaction produces when it fires |
| [reference/theme.md](reference/theme.md) | the theme, its metrics, and what a control shows the keys will do |
| [reference/renderer.md](reference/renderer.md) | the renderer, the screen chrome, the clock and repaints |
| [reference/geometry.md](reference/geometry.md) | points, sizes, rectangles and insets |
| [reference/backend-contract.md](reference/backend-contract.md) | the `Host` object, input, the clock, and how a host is installed |
| [reference/canvas-and-chrome.md](reference/canvas-and-chrome.md) | the traits a host draws with: canvas, text metrics and chrome |
| [reference/testing.md](reference/testing.md) | the fake host, what it counted and its metrics |
| [reference/driving.md](reference/driving.md) | driving a screen in a test, and feeding the fake input |
| [reference/recording.md](reference/recording.md) | recording draw calls, the draw accessors and snapshots |
| [reference/toggles.md](reference/toggles.md) | toggles and icon toggles |
| [reference/app.md](reference/app.md) | `App` and the runtime that drives a screen |
| [orientation.md](orientation.md) | what XPUI is, the ten repositories, how to clone them, and a clean machine |
| [tutorial.md](tutorial.md) | from an empty file to a screen |
| [a-second-screen.md](a-second-screen.md) | lists, navigation, scrolling, and where to go for a widget of your own |
| [architecture.md](architecture.md) | the three conversations, and how a frame runs |
| [design.md](design.md) | the arguments behind choices the code states in one sentence |
| [host.md](host.md) | the contract a backend implements |
| [writing-a-backend.md](writing-a-backend.md) | implementing the five traits, and proving the result |
| [writing-a-component.md](writing-a-component.md) | building a screen out of small components, each a `View` with a `body` |
| [../skills/xpui-components/SKILL.md](../skills/xpui-components/SKILL.md) | the agent skill: the rules of `writing-a-component.md` as a checklist, for an agent writing UI on XPUI |
| [../skills/xpui-components/waiting-and-lists.md](../skills/xpui-components/waiting-and-lists.md) | the skill's second half: waiting for a result, a popup over work that blocks, `ProgressView`, `LazyVStack` with `on_appear`, `default_focus` |
| [writing-a-widget.md](writing-a-widget.md) | adding a primitive to the framework itself, with the `engine` feature |
| [testing.md](testing.md) | the four layers, and driving a screen the way a person does |
| [contributing.md](contributing.md) | building it, the gate, the five review steps, how a commit is written, and the traps |

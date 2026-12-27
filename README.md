# study-core

The shared types of the [ts-script](https://github.com/plotwick/ts-script) and [pn-script](https://github.com/plotwick/pn-script) interpreters: bars, time frames, inputs, diagnostics, and study output. It has no dependencies.

To add a language, implement `ScriptEngine`. To supply bars to a script, implement `DataContext`, or use `LoadedData`.

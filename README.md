# study-core

The shared types of the [thinkscript](https://github.com/plotwick/thinkscript) and [pinescript](https://github.com/plotwick/pinescript) interpreters: bars, time frames, inputs, diagnostics, and study output. It has no dependencies.

To add a language, implement `ScriptEngine`. To supply bars to a script, implement `DataContext`, or use `LoadedData`.

# study-core

The shared types of the [ts-script](https://github.com/plotwick/ts-script) and [pn-script](https://github.com/plotwick/pn-script) interpreters: bars, time frames, inputs, diagnostics, and study output. It has no dependencies.

Use `LoadedData::set_instrument` to set the price increment and IANA exchange zone for a symbol. Without metadata, the default increment is 0.01 and the default zone is America/New_York. A host with a custom `DataContext` can supply the same information.

`CompiledScript::warnings` returns nonfatal diagnostics. `start_live` optionally creates a runner that retains state between updates on the study thread. Send historical batches through `run`. The host renders custom bars and anchored tables from `StudyOutput`.

## Live alerts

Check `CompiledScript::has_alerts()` to find studies that need every update. Supply a new `LiveBar.sequence` for each primary feed update. Run a stateful script with its live runner. For a script without a runner, call `run` with the same live data.

Read `StudyOutput::alerts` only after a successful live update. Keep one `AlertTracker` per study instance. Pass each candidate to `accept` with the newest bar's timestamp and the update. Deliver the accepted events once. A redraw, a correction to an old bar or a new set of historical bars must never replay the events. Drop the tracker on a change to the script or its inputs.

To add a language, implement `ScriptEngine`. To supply bars to a script, implement `DataContext`, or use `LoadedData`.

## License

This project uses the [MIT License](LICENSE.txt).

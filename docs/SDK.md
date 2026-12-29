# Rust filter SDK v1

The tabbi-sdk crate builds local, declarative filter programs. Generate the example with `cargo run -p tabbi-sdk --example steady` or use [examples/steady.json](../examples/steady.json). With Advanced controls on, import it under [Filters → Plugins](guide/FILTERS.md#sdk) in the active profile. A new plugin starts disabled. Enable it, adjust its percentage, preview its placement in the ordered chain and apply. Import a higher version with the same id to replace it in that profile. Review the replacement first. It keeps the enabled state and amount. Delete its filter row to remove it. Exports include the program.

A program declares api 1, an ASCII id of 1 to 48 letters, digits, dot, dash or underscore, a positive u32 version, and one to eight single-operation steps. The only capability is transforming the current sample. No DLL, process or network access is granted.

| Step | Argument | Meaning |
|---|---|---|
| damp | 0 to 0.98 | Suppress this fraction of motion |
| snap | 0 to 2 mm | Ignore smaller per-axis displacements |
| limit | 0.01 to 100 mm | Limit vector length per report |
| power | 0.25 to 4 | Exponent for normalized pressure |

The runtime uses displacement from the previous output of this stage, zero at a new stroke. After the steps it blends the displacement and pressure by the filter strength. The tip threshold uses original pressure. Position state resets on proximity loss or timeout. Validate with Plugin::valid or Plugin::encode. Tests cover invalid versions, non-finite parameters, mapping and the GUI import. SDK v1 has no general-purpose executable ABI and cannot load OTD assemblies.

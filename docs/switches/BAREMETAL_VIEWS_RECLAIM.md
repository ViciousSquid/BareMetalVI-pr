# `BAREMETAL_VIEWS_RECLAIM`

Frees the descriptor view table's entries of memory views and constant buffer views that no view heap names any more.

## Default

Unset: off. An experiment (#53), expires 14 days after merge.

## Values

Set and not `0`: on.

## What it does

The view table keeps one entry for each distinct view the title makes. Views of a resource object are freed when the title releases the object. Memory views and constant buffer views have no object, so without this switch they stay for the run. In the world they grow the table by about 10,000 entries a second (`BAREMETAL_TRACE_MEMORY`, "Measured").

With the switch on, a sweep runs after each 65,536 new entries of these kinds, at most once every 2 seconds. It copies the records in every live view heap with the kernel's checked copy (`vm_read_overwrite`). It frees the entries that two sweeps in a row found unnamed and that were not written between them. A freed entry takes a new generation, so a record the sweeps missed reads as a null view, never as another view.

Guess (#53): the title keeps the records it binds in view heaps. The `view table` line of `BAREMETAL_TRACE_MEMORY` counts the memory and constant views written outside every view heap. If that count is not near zero, check the picture for missing (null) views.

Code: `crates/baremetal-gpu/src/descriptor/reclaim.rs`.

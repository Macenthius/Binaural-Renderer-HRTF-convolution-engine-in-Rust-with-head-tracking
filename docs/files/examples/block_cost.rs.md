# `examples/block_cost.rs`

[Diagram](../../diagrams/examples/block_cost.rs.md)

**Job:** measure the time one block takes.

The head turns steadily, so every block needs new filters: the most work possible.

A computer interrupts programs at random. An empty loop on this PC showed pauses of over 1 ms. To separate the two, the same turn is repeated 30 times:

- **Engine alone** takes the quickest repeat of each block.
- **With interruptions** shows what really happened. The live audio thread has a higher priority than this example.

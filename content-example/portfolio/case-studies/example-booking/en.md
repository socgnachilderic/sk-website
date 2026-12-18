## Context

Sales opened at a fixed time, and **two customers** sometimes got the same seat.

## Architecture

![The service and its database](flow.svg "The seat is held in the transaction that sells it")

```rust
let seat = repository.reserve(seat_id, customer).await?;
```

## What I keep from it

- A database constraint beats an application lock.
- Measure before optimising.

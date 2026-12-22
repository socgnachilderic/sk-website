## Contexte

Les ventes s'ouvraient à heure fixe et **deux clients** obtenaient parfois la même place.

## Architecture

![Le service et sa base](flow.svg "La place est réservée dans la transaction qui la vend")

```rust
let seat = repository.reserve(seat_id, customer).await?;
```

## Côté client {.restricted}

Montré aux seuls recruteurs connectés : un titre `{.restricted}` retire toute
sa section au public, `{.private}` à tous sauf au propriétaire.

## Ce que j'en retiens

- Une contrainte en base vaut mieux qu'un verrou applicatif.
- Mesurer avant d'optimiser.

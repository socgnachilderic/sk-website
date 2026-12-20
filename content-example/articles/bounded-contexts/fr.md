## Le principe

Un contexte métier se découpe en trois crates : `domain`, `application` et
`infrastructure`. Le domaine ne connaît **aucune** base de données.

## Ce que vérifie le compilateur

- le domaine ne dépend que du noyau partagé ;
- l'application dépend du domaine ;
- l'infrastructure implémente les ports du domaine.

```rust
pub trait ArticleRepository: Send + Sync {
    fn save(&self, article: &Article) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}
```

> Une dépendance interdite ne compile pas : la règle n'a pas besoin d'être relue.

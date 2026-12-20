## The idea

A business context splits into three crates: `domain`, `application` and
`infrastructure`. The domain knows **no** database.

## What the compiler checks

- the domain depends on the shared kernel only;
- the application depends on the domain;
- the infrastructure implements the domain's ports.

```rust
pub trait ArticleRepository: Send + Sync {
    fn save(&self, article: &Article) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}
```

> A forbidden dependency does not compile: nobody needs to review the rule.

use sk_kernel::Slug;

use crate::SiteError;

/// Which way a thing moves in its list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Towards {
    /// Closer to the top.
    Start,
    /// Closer to the bottom.
    End,
}

/// Moves the item `at` finds by one place; at the edge, it stays.
pub(super) fn shift<T>(
    items: &mut [T],
    slug: &Slug,
    at: impl Fn(&T) -> &Slug,
    towards: Towards,
) -> Result<(), SiteError> {
    let from = items
        .iter()
        .position(|item| at(item) == slug)
        .ok_or_else(|| SiteError::Unknown(slug.to_string()))?;

    let to = match towards {
        Towards::Start => from.saturating_sub(1),
        Towards::End => (from + 1).min(items.len() - 1),
    };

    items.swap(from, to);
    Ok(())
}

/// A slug made from `title` that `taken` does not hold.
pub(super) fn free_slug(title: &str, taken: impl Fn(&Slug) -> bool) -> Result<Slug, SiteError> {
    let slug = Slug::from_title(title).ok_or(SiteError::Nameless)?;

    let mut free = slug.clone();
    let mut number = 2;

    while taken(&free) {
        free = slug.numbered(number);
        number += 1;
    }

    Ok(free)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slugs(names: &[&str]) -> Vec<Slug> {
        names
            .iter()
            .map(|name| name.parse().expect("a slug"))
            .collect()
    }

    #[test]
    fn a_thing_moves_by_one_and_stops_at_the_edges() {
        let mut items = slugs(&["a", "b", "c"]);
        let b = items[1].clone();

        shift(&mut items, &b, |slug| slug, Towards::Start).expect("moved");
        assert_eq!(items, slugs(&["b", "a", "c"]));
        shift(&mut items, &b, |slug| slug, Towards::Start).expect("stays");
        assert_eq!(items, slugs(&["b", "a", "c"]));
        let nowhere: Slug = "z".parse().expect("a slug");
        assert!(shift(&mut items, &nowhere, |slug| slug, Towards::End).is_err());
    }

    #[test]
    fn a_slug_already_taken_is_numbered() {
        let taken = slugs(&["le-cache", "le-cache-2"]);
        let slug = free_slug("Le cache", |slug| taken.contains(slug)).expect("a slug");

        assert_eq!(slug.as_str(), "le-cache-3");
        assert!(matches!(
            free_slug("???", |_| false),
            Err(SiteError::Nameless)
        ));
    }
}

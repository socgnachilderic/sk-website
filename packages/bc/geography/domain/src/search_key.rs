use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// What a name is searched by: lowercase, without accents, with its spaces
/// and dashes folded into single spaces, so that `Ngaoundéré`, `ngaoundere`
/// and `NGAOUNDERE` meet, as do `Saint-Louis` and `saint louis`.
pub fn search_key(text: &str) -> String {
    let folded: String = text
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .map(|c| {
            if c == '-' || c == '\'' || c == '’' {
                ' '
            } else {
                c
            }
        })
        .collect();
    folded.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accents_case_and_dashes_do_not_matter() {
        assert_eq!(search_key("Ngaoundéré"), "ngaoundere");
        assert_eq!(search_key("  Saint-Louis "), "saint louis");
        assert_eq!(search_key("L’Haÿ-les-Roses"), "l hay les roses");
        assert_eq!(search_key("Côte d'Ivoire"), "cote d ivoire");
    }
}

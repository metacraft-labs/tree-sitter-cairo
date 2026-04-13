//! Cairo grammar for tree-sitter.
use tree_sitter_language::LanguageFn;

extern "C" {
    fn tree_sitter_cairo() -> *const ();
}

/// The tree-sitter [`LanguageFn`] for Cairo.
pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_cairo) };

#[cfg(test)]
mod tests {
    #[test]
    fn test_can_load_grammar() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::LANGUAGE.into())
            .expect("Error loading Cairo grammar");
    }
}

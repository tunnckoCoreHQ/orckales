use orckales_core::work;

/// The slug of `input`: its runs of ASCII letters and digits, in lower case,
/// joined by single hyphens.
pub fn slugify(input: &str) -> String {
    if is_slug(input) {
        return input.to_string();
    }

    let mut slug = String::with_capacity(input.len());
    let mut hyphen_owed = false;
    for character in input.chars() {
        work::tick();

        if !character.is_ascii_alphanumeric() {
            hyphen_owed = !slug.is_empty();
            continue;
        }
        if hyphen_owed {
            slug.push('-');
            hyphen_owed = false;
        }
        slug.push(character.to_ascii_lowercase());
    }

    slug
}

/// Whether `input` is its own slug. It is the fast path of `slugify`, which
/// then reads no character a second time.
fn is_slug(input: &str) -> bool {
    !input.starts_with('-')
        && !input.ends_with('-')
        && !input.contains("--")
        && input
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

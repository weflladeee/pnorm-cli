use crate::error::NormalizeError;

/// Collapse lexical path segments without touching the filesystem.
///
/// Absolute paths keep a leading slash. Relative paths that try to move
/// above their starting point return [`NormalizeError::Traversal`].
pub fn normalize(input: &str) -> Result<String, NormalizeError> {
    if input.is_empty() {
        return Err(NormalizeError::EmptyPath);
    }

    let absolute = input.starts_with('/');
    let mut segments: Vec<&str> = Vec::new();

    for (index, raw) in input.split('/').enumerate() {
        match raw {
            "" | "." => {}
            ".." => {
                if segments.pop().is_none() {
                    return Err(NormalizeError::Traversal { component: index });
                }
            }
            component => segments.push(component),
        }
    }

    if segments.is_empty() {
        return Ok(if absolute { "/".to_string() } else { ".".to_string() });
    }

    let joined = segments.join("/");
    Ok(if absolute { format!("/{joined}") } else { joined })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapses_dot_and_parent_segments() {
        assert_eq!(normalize("./a/../b//c").unwrap(), "b/c");
    }

    #[test]
    fn collapses_repeated_separators() {
        assert_eq!(normalize("a//b///c/").unwrap(), "a/b/c");
    }

    #[test]
    fn preserves_absolute_path() {
        assert_eq!(normalize("/var//log/./app").unwrap(), "/var/log/app");
    }

    #[test]
    fn keeps_absolute_root() {
        assert_eq!(normalize("///").unwrap(), "/");
    }

    #[test]
    fn reduces_to_current_directory() {
        assert_eq!(normalize("a/..").unwrap(), ".");
    }

    #[test]
    fn keeps_nested_parent_within_bounds() {
        assert_eq!(normalize("a/b/../c").unwrap(), "a/c");
    }

    #[test]
    fn rejects_escape_above_relative_start() {
        assert_eq!(
            normalize("a/../../b").unwrap_err(),
            NormalizeError::Traversal { component: 2 }
        );
    }

    #[test]
    fn rejects_absolute_escape() {
        assert_eq!(
            normalize("/../etc").unwrap_err(),
            NormalizeError::Traversal { component: 1 }
        );
    }

    #[test]
    fn rejects_empty_input() {
        assert_eq!(normalize("").unwrap_err(), NormalizeError::EmptyPath);
    }

    #[test]
    fn keeps_single_component() {
        assert_eq!(normalize("build").unwrap(), "build");
    }

    #[test]
    fn handles_only_dot_segments() {
        assert_eq!(normalize("./.").unwrap(), ".");
    }
}

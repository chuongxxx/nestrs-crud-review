//! Source: src/util.ts.

/// Rust analogue of upstream `safeRequire`: execute a loader and convert panics
/// into `None`.
pub fn safe_require<T, F>(loader: F) -> Option<T>
where
    F: FnOnce() -> T + std::panic::UnwindSafe,
{
    std::panic::catch_unwind(loader).ok()
}

pub(crate) fn pluralize(name: &str) -> String {
    if name.ends_with('s') {
        name.to_owned()
    } else if name.ends_with('y') && name.len() > 1 {
        format!("{}ies", &name[..name.len() - 1])
    } else {
        format!("{name}s")
    }
}

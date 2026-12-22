mod managed;
mod priority;

pub use managed::{Lines, ManagedOptionExt, OVERRIDE_PRIORITY, RenderedValue, host_scope_allowed};

#[cfg(test)]
mod tests;

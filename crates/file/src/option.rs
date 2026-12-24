mod managed;
mod priority;

pub use managed::{Lines, ManagedOptionExt, OVERRIDE_PRIORITY, RenderedValue, host_scope_allowed};
pub use priority::apply_over;

#[cfg(test)]
mod tests;

use core::fmt::Write as _;

use drakeflake_state::ManagedState;

use crate::hub::Hub;

pub fn render(hub: &Hub, plan: &ManagedState) -> String {
    match hub.render_plan(plan) {
        Ok((path, rendered)) => {
            let mut out = format!("### {}\n{}", path.display(), rendered.entry);
            for part in &rendered.parts {
                write!(out, "\n### {}\n{}", part.path.display(), part.text).ok();
            }

            out
        }
        Err(errors) => {
            log::debug!("preview cannot render: {errors:?}");
            format!("# Cannot render:\n# {}", errors.messages().join("\n# "))
        }
    }
}

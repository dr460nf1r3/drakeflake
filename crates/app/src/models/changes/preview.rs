use drakeflake_plan::ManagedState;

use crate::hub::Hub;

pub fn render(hub: &Hub, plan: &ManagedState) -> String {
    match hub.render_plan(plan) {
        Ok((path, rendered)) => {
            let entry = format!("### {}\n{}", path.display(), rendered.entry);
            let parts = rendered
                .parts
                .iter()
                .map(|part| format!("### {}\n{}", part.path.display(), part.text));

            std::iter::once(entry)
                .chain(parts)
                .collect::<Vec<_>>()
                .join("\n")
        }
        Err(errors) => {
            log::debug!("preview cannot render: {errors:?}");
            format!("# Cannot render:\n# {}", errors.messages().join("\n# "))
        }
    }
}

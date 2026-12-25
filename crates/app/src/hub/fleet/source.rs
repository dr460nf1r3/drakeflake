use drakeflake_config::Fleet;
use drakeflake_flake::Nix;
use drakeflake_fleet_check::Programs;

use crate::hub::console::Console;

/// The programs of the Fleet page. The Console shows the build of an input.
pub fn programs<'a>(nix: &'a Nix, console: &'a Console, settings: &Fleet) -> Programs<'a> {
    Programs::new(nix, settings).around_build(|name, flake_dir, build| {
        let built = {
            let _activity = console.activity(
                "fleet-input",
                format!("Building {name} from the flake input…"),
            );

            console.log(format!(
                "Building the {name} input of {} with nix build. This can take some minutes.",
                flake_dir.display()
            ));

            build()?
        };

        if built.is_none() {
            console.log(format!(
                "The flake has no {name} input. Using {name} from PATH."
            ));
        }

        Ok(built)
    })
}

#[cfg(test)]
mod tests;

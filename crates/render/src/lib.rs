mod ids;
mod literal;
mod specialisation;

pub use ids::{HostName, OptionName, PackageAttr, UserName};
pub use literal::{
    NixValue, attr_separators, delimiters, is_identifier, render_attr_name, render_list,
    render_relative_path, render_string, render_value, split_option_name, wrap_expression,
};
pub use specialisation::{InvalidSpecialisation, SpecialisationName};

#[cfg(test)]
mod tests;

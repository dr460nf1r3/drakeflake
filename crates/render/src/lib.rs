mod ids;
mod literal;
mod percent;
mod shell;
mod specialisation;

pub use ids::{HostName, OptionName, PackageAttr, UserName};
pub use literal::{
    NixValue, attr_separators, delimiters, is_identifier, render_attr_name, render_list,
    render_relative_path, render_string, render_value, split_option_name, wrap_expression,
};
pub use percent::{percent_decode, percent_encode};
pub use shell::{shell_quote, shell_word};
pub use specialisation::{InvalidSpecialisation, SpecialisationName};

#[cfg(test)]
mod tests;

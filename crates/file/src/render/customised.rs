mod source;

use drakeflake_plan::HEADER;
use drakeflake_render::{
    NixValue, PackageAttr, render_attr_name, render_list, render_relative_path, render_string,
    render_value,
};
use drakeflake_state::{
    Argument, CustomScope, Customisation, Extra, ManagedState, Patch, Priority,
};
use drakeflake_validate::{parse_expression, parse_package};
use source::{kept_patches, source_lines};

use crate::error::{CustomisedError, FileError};
use crate::option::{Lines, ManagedOptionExt as _, RenderedValue};
use crate::rendered::RenderedFile;

pub const OVERLAYS_PATH: &str = "nixpkgs.overlays";
/// The attribute of `pkgs` that keeps the packages an overlay changes.
const UNCHANGED: &str = "drakeflakeUnchanged";
const CUSTOMISED: &str = "customised";
const PATCHES: &str = "patches";
const INNER: &str = "    ";

/// How the text of a patch gets into an expression.
#[derive(Debug, Clone, Copy)]
pub enum PatchText<'a> {
    /// From the generated files, whose folder is at `root` for the file that holds the expression.
    File {
        attr: &'a PackageAttr,
        root: &'a str,
    },
    /// Written into the expression.
    Inline,
    /// Enough to evaluate the package.
    Empty,
}

pub fn customised_packages(state: &ManagedState) -> impl Iterator<Item = NixValue> + '_ {
    in_scope(state, CustomScope::Package).map(|(attr, _)| reference(attr))
}

/// `attr` as the definition of the customised packages holds it, unless it is a plain package.
pub fn customised_package(state: &ManagedState, attr: &PackageAttr) -> Option<NixValue> {
    let custom = state.customised.get(attr)?;
    (custom.scope == CustomScope::Package).then(|| reference(attr))
}

fn reference(attr: &PackageAttr) -> NixValue {
    NixValue::Raw(format!(
        "lib.hiPrio {CUSTOMISED}.{}",
        render_attr_name(attr.as_str())
    ))
}

/// The definition of the packages that only this configuration installs.
pub fn customised_binding(state: &ManagedState, root: &str) -> Result<Option<String>, FileError> {
    let packages = in_scope(state, CustomScope::Package)
        .map(|(attr, custom)| {
            let text = customised(
                &package(attr)?,
                custom,
                PatchText::File { attr, root },
                INNER,
            )?;

            Ok(format!(
                "{INNER}{} = {text};\n",
                render_attr_name(attr.as_str())
            ))
        })
        .collect::<Result<String, FileError>>()?;

    Ok((!packages.is_empty()).then(|| format!("  {CUSTOMISED} = {{\n{packages}  }};")))
}

pub fn overlays(state: &ManagedState, root: &str) -> Result<Option<RenderedValue>, FileError> {
    let mut names = String::new();
    let mut changed = String::new();

    for (attr, custom) in in_scope(state, CustomScope::Overlay) {
        // The attribute of a set would replace the whole set.
        if attr.as_str().contains('.') {
            return Err(CustomisedError::OverlayOfSet(attr.clone()).into());
        }

        package(attr)?;
        let base = format!("prev.{attr}");
        let text = customised(&base, custom, PatchText::File { attr, root }, INNER)?;
        names.extend([" ", attr.as_str()]);
        changed.extend([INNER, attr.as_str(), " = ", &text, ";\n"]);
    }

    if !names.is_empty() && replaces_overlays(state) {
        let attrs = in_scope(state, CustomScope::Overlay).map(|(attr, _)| attr.clone());
        return Err(CustomisedError::OverlaysReplaced(attrs.collect()).into());
    }

    Ok((!names.is_empty()).then(|| RenderedValue {
        text: format!(
            "[\n  (pkgs: prev: {{\n{INNER}{UNCHANGED} = {{ inherit (prev){names}; }};\n{changed}  }})\n]"
        ),
        lines: Lines::Verbatim,
    }))
}

fn replaces_overlays(state: &ManagedState) -> bool {
    core::iter::once(state)
        .chain(state.specialisations.values())
        .filter_map(|state| state.options.get(OVERLAYS_PATH))
        .any(|option| option.effective_priority() == Priority::Replace)
}

pub fn patch_files(state: &ManagedState, folder: Option<&str>) -> Vec<RenderedFile> {
    state
        .customised
        .iter()
        .flat_map(|(attr, custom)| custom.patches.iter().map(move |patch| (attr, patch)))
        .map(|(attr, patch)| {
            let path = patch_path(attr, patch);

            RenderedFile {
                path: folder
                    .map_or_else(|| path.clone(), |folder| format!("{folder}/{path}"))
                    .into(),
                text: format!(
                    "{HEADER}# The patch {} of {attr}.\n{}\n",
                    patch.name,
                    render_string(&patch.text)
                ),
            }
        })
        .collect()
}

/// An expression for the package at `base`, with `pkgs`, `lib` and `config` in scope.
/// `indent` is that of the line it starts on.
pub fn customised(
    base: &str,
    custom: &Customisation,
    patches: PatchText<'_>,
    indent: &str,
) -> Result<String, FileError> {
    let arguments = custom
        .arguments
        .iter()
        .map(|(name, argument)| {
            argument_text(argument)
                .map(|value| format!("{indent}  {name} = {value};\n"))
                .map_err(|source| {
                    CustomisedError::Argument {
                        name: name.clone(),
                        source: Box::new(source),
                    }
                    .into()
                })
        })
        .collect::<Result<String, FileError>>()?;

    let package = if arguments.is_empty() {
        base.to_owned()
    } else {
        format!("{base}.override {{\n{arguments}{indent}}}")
    };

    if !custom.changes_the_build() {
        return Ok(package);
    }

    let build = build_changes(custom, patches, indent)?;

    Ok(if arguments.is_empty() {
        format!("{package}.overrideAttrs (old: {build})")
    } else {
        format!("({package}).overrideAttrs (old: {build})")
    })
}

fn build_changes(
    custom: &Customisation,
    patches: PatchText<'_>,
    indent: &str,
) -> Result<String, FileError> {
    let mut lines: Vec<String> = custom.source.iter().flat_map(source_lines).collect();
    let kept = kept_patches(&custom.dropped_patches);

    if custom.patches.is_empty() && !custom.dropped_patches.is_empty() {
        lines.push(format!("patches = {kept};"));
    }

    if !custom.patches.is_empty() {
        lines.push(format!("patches = {kept} ++ ["));
        lines.extend(
            custom
                .patches
                .iter()
                .map(|patch| format!("  {}", patch_value(patch, patches))),
        );
        lines.push("];".to_owned());
    }

    if custom.skip_tests {
        lines.extend(["doCheck = false;", "doInstallCheck = false;"].map(str::to_owned));
    }

    let mut compiler = String::new();

    for (extra, entries) in &custom.extras {
        let name = extra.as_str();
        let list = extra_list(*extra, entries)?;

        if *extra == Extra::CompilerFlags {
            compiler = compiler_flags(&list);
        } else {
            lines.push(format!("{name} = (old.{name} or [ ]) ++ {list};"));
        }
    }

    let body = lines.iter().fold(String::new(), |mut body, line| {
        body.extend([indent, "  ", line, "\n"]);
        body
    });

    Ok(format!("{{\n{body}{indent}}}{compiler}"))
}

/// Nix refuses a variable that is both in `env` and beside it.
fn compiler_flags(list: &str) -> String {
    let name = Extra::CompilerFlags.as_str();

    format!(
        " // (if old ? {name} then {{ {name} = toString ([ old.{name} ] ++ {list}); }} \
         else {{ env = (old.env or {{ }}) // {{ {name} = toString ([ (old.env.{name} or \"\") ] ++ {list}); }}; }})"
    )
}

fn extra_list(extra: Extra, entries: &[String]) -> Result<String, FileError> {
    let values = entries.iter().map(|entry| {
        if extra.holds_packages() {
            package(&entry.into()).map(NixValue::Raw)
        } else {
            Ok(NixValue::Str(entry.clone()))
        }
    });

    values
        .collect::<Result<Vec<_>, _>>()
        .map(|values| render_list(&values))
}

fn argument_text(argument: &Argument) -> Result<String, FileError> {
    let packages = |attrs: &[PackageAttr]| {
        attrs
            .iter()
            .map(|attr| package(attr).map(NixValue::Raw))
            .collect::<Result<Vec<_>, _>>()
            .map(NixValue::List)
    };

    let value = match argument {
        Argument::Switch(on) => NixValue::Bool(*on),
        Argument::Number(number) => NixValue::Int(*number),
        Argument::Text(text) => NixValue::Str(text.clone()),
        Argument::Texts(texts) => {
            NixValue::List(texts.iter().cloned().map(NixValue::Str).collect())
        }
        Argument::Package(attr) => NixValue::Raw(package(attr)?),
        Argument::Packages(attrs) => packages(attrs)?,
        Argument::Nothing => NixValue::Null,
        Argument::Expression(text) => {
            NixValue::Raw(parse_expression(text).map_err(FileError::Expression)?)
        }
    };

    Ok(render_value(&value))
}

pub fn package(attr: &PackageAttr) -> Result<String, FileError> {
    parse_package(attr.as_str()).map_err(|source| FileError::Package {
        attr: attr.clone(),
        source,
    })
}

fn patch_path(attr: &PackageAttr, patch: &Patch) -> String {
    format!("{PATCHES}/{attr}/{}.nix", patch.name)
}

fn patch_value(patch: &Patch, source: PatchText<'_>) -> String {
    let content = match source {
        PatchText::File { attr, root } => {
            let file = format!("{root}{}", patch_path(attr, patch));
            format!("(import {})", render_relative_path(&file))
        }
        PatchText::Inline => render_string(&patch.text),
        PatchText::Empty => render_string(""),
    };

    format!(
        "(pkgs.writeText {} {content})",
        render_string(patch.name.as_str())
    )
}

fn in_scope(
    state: &ManagedState,
    scope: CustomScope,
) -> impl Iterator<Item = (&PackageAttr, &Customisation)> {
    state
        .customised
        .iter()
        .filter(move |(_, custom)| custom.scope == scope)
}

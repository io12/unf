//! Command-line options

use std::path::PathBuf;

use convert_case::Case;

/// Case style for filenames
#[derive(clap::ValueEnum, Debug, Copy, Clone, Default, PartialEq, Eq)]
pub enum CaseStyle {
    /// snake_case (default)
    #[default]
    Snake,
    /// kebab-case
    Kebab,
    /// camelCase
    Camel,
    /// PascalCase
    Pascal,
}

impl From<CaseStyle> for Case<'_> {
    fn from(style: CaseStyle) -> Self {
        match style {
            CaseStyle::Snake => Case::Snake,
            CaseStyle::Kebab => Case::Kebab,
            CaseStyle::Camel => Case::Camel,
            CaseStyle::Pascal => Case::Pascal,
        }
    }
}

/// Parsed command-line arguments
#[derive(clap::Parser, Debug)]
#[command(about)]
pub struct Opts {
    /// The paths of filenames to unixize
    #[arg(required = true)]
    pub paths: Vec<PathBuf>,

    /// Program flags
    #[command(flatten)]
    pub flags: Flags,
}

/// Parsed command-line flags
#[derive(clap::Parser, Debug, Copy, Clone)]
#[command(about)]
pub struct Flags {
    /// Recursively unixize filenames in directories. If some of the specified
    /// paths are directories, unf will operate recursively on their contents.
    #[arg(long, short)]
    pub recursive: bool,

    /// Do not interactively prompt to rename each file.
    #[arg(long, short)]
    pub force: bool,

    /// Do not actually rename files. Only print the renames that would happen.
    #[arg(long, short, conflicts_with = "force")]
    pub dry_run: bool,

    /// Case style for filenames (snake, kebab, camel, pascal)
    #[arg(long, short, value_enum, default_value_t = CaseStyle::Snake)]
    pub case: CaseStyle,
}

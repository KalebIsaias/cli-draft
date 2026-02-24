use crate::error::CliError;
use console::Term;
use syntect::easy::HighlightLines;
use syntect::parsing::SyntaxSet;
use syntect::highlighting::{ThemeSet, Style};
use syntect::util::{LinesWithEndings, as_24_bit_terminal_escaped};
use std::io::Write;

/// Represents a result entity from the Graph DB
pub struct GraphResult {
    pub raw_json: String,
}

/// Functional pipeline to render the graph result
pub fn print_highlighted<'a, I>(results: I, no_color: bool) -> Result<(), CliError>
where
    I: Iterator<Item = &'a GraphResult>,
{
    let term = Term::stdout();
    let ps = SyntaxSet::load_defaults_newlines();
    let ts = ThemeSet::load_defaults();
    
    // Fallback to plain text if syntax not found
    let syntax = ps.find_syntax_by_extension("json").unwrap_or_else(|| ps.find_syntax_plain_text());
    let theme = &ts.themes["base16-ocean.dark"];

    let mut h = HighlightLines::new(syntax, theme);

    // Functional Pipeline: Iterate -> Format -> Print
    results
        .flat_map(|res| LinesWithEndings::from(&res.raw_json))
        .map(|line| -> Result<String, CliError> {
            if no_color {
                Ok(line.to_string())
            } else {
                let ranges: Vec<(Style, &str)> = h.highlight_line(line, &ps).map_err(|e| CliError::HighlightingError(e.to_string()))?;
                Ok(as_24_bit_terminal_escaped(&ranges[..], false))
            }
        })
        .try_for_each(|formatted_line_res| -> Result<(), CliError> {
            let formatted_line = formatted_line_res?;
            // Write formatted string to standard output (data-centric)
            term.write_line(&formatted_line).map_err(CliError::from)?;
            Ok(())
        })?;

    // Reset colors
    if !no_color {
        print!("\x1b[0m");
        std::io::stdout().flush().map_err(CliError::from)?;
    }

    Ok(())
}

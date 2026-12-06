use std::fmt;
use std::str::FromStr;

/// Argot (dialect, jargon or vernacular)
#[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Hash)]
pub enum Argot {
    /// Common, everyday
    Common,
    /// Taxonomy (biology) jargon
    Taxonomy,
    /// Medical jargon
    Medical,
    /// Scientific jargon
    Scientific,
    /// Computing jargon
    Computing,
    /// Legal jargon
    Legal,
    /// Offensive words
    Offensive,
    /// Literary (rarely used in everyday speech)
    Literary,
    /// Scottish dialect
    Scottish,
    /// Archaic (rarely used any more)
    Archaic,
}

impl FromStr for Argot {
    type Err = ();

    fn from_str(s: &str) -> Result<Argot, ()> {
        use Argot::*;
        match s {
            "common" => Ok(Common),
            "taxonomy" => Ok(Taxonomy),
            "medical" => Ok(Medical),
            "scientific" => Ok(Scientific),
            "computing" => Ok(Computing),
            "legal" => Ok(Legal),
            "offensive" => Ok(Offensive),
            "literary" => Ok(Literary),
            "scottish" => Ok(Scottish),
            "archaic" => Ok(Archaic),
            _ => Err(()),
        }
    }
}

impl fmt::Display for Argot {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
        use Argot::*;
        let argot = match self {
            Common => "common",
            Taxonomy => "taxonomy",
            Medical => "medical",
            Scientific => "scientific",
            Computing => "computing",
            Legal => "legal",
            Offensive => "offensive",
            Literary => "literary",
            Scottish => "scottish",
            Archaic => "archaic",
        };
        if let Some(width) = fmt.width() {
            write!(fmt, "{argot:width$}")
        } else {
            write!(fmt, "{argot}")
        }
    }
}

impl Argot {
    /// Get all argots
    pub fn all() -> &'static [Self] {
        use Argot::*;
        &[
            Common, Taxonomy, Medical, Scientific, Computing, Legal, Offensive,
            Literary, Scottish, Archaic,
        ]
    }

    /// Get argot CSV as a string slice
    pub const fn csv(self) -> &'static str {
        use Argot::*;
        match self {
            Common => include_str!("../res/common.csv"),
            Taxonomy => include_str!("../res/taxonomy.csv"),
            Medical => include_str!("../res/medical.csv"),
            Scientific => include_str!("../res/scientific.csv"),
            Computing => include_str!("../res/computing.csv"),
            Legal => include_str!("../res/legal.csv"),
            Offensive => include_str!("../res/offensive.csv"),
            Literary => include_str!("../res/literary.csv"),
            Scottish => include_str!("../res/scottish.csv"),
            Archaic => include_str!("../res/archaic.csv"),
        }
    }
}

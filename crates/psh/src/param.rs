//! Parameter expansion (XCU 2.6.2).

use psh_syntax::{Modifier, Parameter};

use crate::field::{Field, Origin};
use crate::shell::{Flow, Shell, unsupported};

/// Appends the expansion of `param` to `out`. `quoted` is true inside double quotes or a
/// here-document: the bytes are then not split and not pattern characters.
pub(crate) fn expand(
    sh: &mut Shell,
    src: &str,
    param: &Parameter,
    quoted: bool,
    out: &mut Field,
) -> Result<(), Flow> {
    let origin = if quoted { Origin::Quoted } else { Origin::Expanded };
    match &param.modifier {
        Modifier::Plain => {
            if let Some(value) = sh.param(&param.name) {
                out.push(&value, origin);
            }
            Ok(())
        }
        Modifier::Length => unsupported(src, param.span.start, "${#parameter}"),
        Modifier::Op { .. } => unsupported(src, param.span.start, "${parameter op word}"),
    }
}

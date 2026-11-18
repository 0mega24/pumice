use psh_syntax::{Modifier, ParamOp, Parameter, Span, Word};

use super::expand;
use crate::field::Field;
use crate::shell::{Flow, Shell};

fn parameter(name: &str, modifier: Modifier) -> Parameter {
    Parameter { span: Span::default(), name: name.to_owned(), modifier }
}

fn run(sh: &mut Shell, param: &Parameter) -> Result<Vec<u8>, Flow> {
    let mut out = Field::default();
    expand(sh, "", param, false, &mut out)?;
    Ok(out.into_bytes())
}

fn trim(op: ParamOp) -> Modifier {
    Modifier::Op { op, colon: false, word: Word { span: Span::default(), parts: Vec::new() } }
}

#[test]
fn nounset_makes_an_unset_parameter_an_error() {
    let mut sh = Shell::default();
    sh.options.nounset = true;
    let forms = [Modifier::Plain, Modifier::Length, trim(ParamOp::SmallestPrefix)];
    for modifier in forms {
        for name in ["nope", "1"] {
            let result = run(&mut sh, &parameter(name, modifier.clone()));
            assert_eq!(result, Err(Flow::Exit(2)), "{modifier:?} of the unset {name}");
        }
    }
}

#[test]
fn nounset_does_not_apply_to_at_and_star() {
    let mut sh = Shell::default();
    sh.options.nounset = true;
    for name in ["@", "*"] {
        assert_eq!(run(&mut sh, &parameter(name, Modifier::Plain)), Ok(Vec::new()), "${name}");
    }
}

#[test]
fn nounset_does_not_apply_to_the_forms_with_a_default() {
    let mut sh = Shell::default();
    sh.options.nounset = true;
    for op in [ParamOp::Default, ParamOp::Assign, ParamOp::Alternative] {
        assert_eq!(run(&mut sh, &parameter("nope", trim(op))), Ok(Vec::new()), "{op:?}");
    }
}

#[test]
fn an_unset_parameter_is_empty_without_nounset() {
    let mut sh = Shell::default();
    assert_eq!(run(&mut sh, &parameter("nope", Modifier::Plain)), Ok(Vec::new()), "plain");
    assert_eq!(run(&mut sh, &parameter("nope", Modifier::Length)), Ok(b"0".to_vec()), "length");
}

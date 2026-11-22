use psh_syntax::{Modifier, ParamOp, Parameter, Span, Word};

use super::expand_param;
use crate::expand::{Mode, Words};
use crate::shell::{Flow, Shell};

fn parameter(name: &str, modifier: Modifier) -> Parameter {
    Parameter { span: Span::default(), name: name.to_owned(), modifier }
}

fn run(sh: &mut Shell, param: &Parameter) -> Result<Vec<u8>, Flow> {
    let mut words = Words::default();
    expand_param(sh, "", param, (false, Mode::Single), &mut words)?;
    Ok(words.field.into_bytes())
}

fn trim(op: ParamOp) -> Modifier {
    Modifier::Op { op, colon: false, word: Word { span: Span::default(), parts: Vec::new() } }
}

#[test]
fn nounset_and_unset_parameters() {
    let err = Err(Flow::Exit(2));
    let empty = Ok(Vec::new());
    // nounset, name, modifier, result; each row has a fresh shell
    let mut cases = vec![
        (true, "@", Modifier::Plain, empty.clone()),
        (true, "*", Modifier::Plain, empty.clone()),
        (false, "nope", Modifier::Plain, empty.clone()),
        (false, "nope", Modifier::Length, Ok(b"0".to_vec())),
    ];
    for modifier in [Modifier::Plain, Modifier::Length, trim(ParamOp::SmallestPrefix)] {
        for name in ["nope", "1"] {
            cases.push((true, name, modifier.clone(), err.clone()));
        }
    }
    for op in [ParamOp::Default, ParamOp::Assign, ParamOp::Alternative] {
        cases.push((true, "nope", trim(op), empty.clone()));
    }
    for (nounset, name, modifier, want) in cases {
        let mut sh = Shell::default();
        sh.options.nounset = nounset;
        let got = run(&mut sh, &parameter(name, modifier.clone()));
        assert_eq!(got, want, "{modifier:?} of {name} with nounset {nounset}");
    }
}

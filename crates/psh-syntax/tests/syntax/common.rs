use psh_syntax::{
    AndOr, AndOrOp, ArrayItem, AssignmentValue, CaseItem, CaseTerminator, Command, CompoundCommand,
    CompoundKind, Join, List, ListItem, Modifier, ParamOp, Pipeline, Program, Redirect,
    RedirectKind, RedirectOp, ReplacePlace, SimpleCommand, SimpleItem, Span, Subscript,
    SyntaxError, Test, Token, TokenKind, Word, WordPart, parse, parse_arithmetic,
};

/// The text of `span` in `src`.
pub(crate) fn text(src: &str, span: Span) -> &str {
    src.get(span.start..span.end).expect("span must be in the source")
}

/// Asserts that the tokens cover `src` with no gap and no overlap.
pub(crate) fn assert_lossless(src: &str, tokens: &[Token]) {
    let mut pos = 0;
    for token in tokens {
        assert_eq!(token.span.start, pos, "token {token:?} must start where the last one ended");
        assert!(token.span.end > token.span.start, "token {token:?} must not be empty");
        pos = token.span.end;
    }
    assert_eq!(pos, src.len(), "tokens of {src:?} must reach the end of input");
}

/// Parses `src`, asserts that it has no error and is lossless, and gives the program.
pub(crate) fn parse_ok(src: &str) -> Program {
    let parse = parse(src);
    assert_lossless(src, &parse.tokens);
    assert!(parse.errors.is_empty(), "{src:?} must parse, got {:?}", parse.errors);
    parse.program
}

/// The tree of `src` as one line of S-expressions, then each error. Asserts that the tokens are
/// lossless.
pub(crate) fn show(src: &str) -> String {
    let parse = parse(src);
    assert_lossless(src, &parse.tokens);
    let tree = print(&parse.program);
    let errors = parse.errors.iter().map(error);
    std::iter::once(tree).filter(|t| !t.is_empty()).chain(errors).collect::<Vec<_>>().join(" ")
}

/// The word of the arithmetic text `text`, or its error.
pub(crate) fn show_arithmetic(text: &str) -> String {
    match parse_arithmetic(text, false) {
        Ok(word) => Printer::default().word(&word),
        Err(e) => error(&e),
    }
}

pub(crate) fn print(program: &Program) -> String {
    Printer::default().program(program)
}

/// `! line:column kind message`.
pub(crate) fn error(e: &SyntaxError) -> String {
    format!("! {}:{} {:?} {}", e.line, e.column, e.kind, e.message)
}

/// The tokens of `src` as `Kind:text`, separated by spaces. A blank prints as `_` for each space
/// and `\t` for each tab. A text with a blank, a quote or a backslash prints as a Rust string
/// literal.
pub(crate) fn tokens(src: &str) -> String {
    let parse = parse(src);
    assert_lossless(src, &parse.tokens);
    let shown: Vec<String> = parse
        .tokens
        .iter()
        .map(|t| match text(src, t.span) {
            s if t.kind == TokenKind::Blank => s.replace(' ', "_").replace('\t', "\\t"),
            s if s.contains(|c: char| c.is_whitespace() || c == '"' || c == '\\') => {
                format!("{:?}:{s:?}", t.kind)
            }
            s => format!("{:?}:{s}", t.kind),
        })
        .collect();
    shown.join(" ")
}

/// The source text of each node with `label` in `src`, in tree order. The labels are the ones
/// that the printer gives to [`Printer::mark`].
pub(crate) fn spans<'a>(src: &'a str, label: &str) -> Vec<&'a str> {
    let mut printer = Printer::default();
    printer.program(&parse(src).program);
    printer.spans.iter().filter(|(l, _)| *l == label).map(|(_, s)| text(src, *s)).collect()
}

/// Asserts `f(src) == want` for each row.
pub(crate) fn check(f: fn(&str) -> String, rows: &[(&str, &str)]) {
    for &(src, want) in rows {
        assert_eq!(f(src), want, "{src:?}");
    }
}

/// Asserts `spans(src, label) == want` for each row.
pub(crate) fn check_spans(rows: &[(&str, &str, &[&str])]) {
    for &(src, label, want) in rows {
        assert_eq!(spans(src, label), want, "{label} of {src:?}");
    }
}

/// `(head a b ..)`, or `(head)` when there are no items.
fn group(head: &str, items: impl IntoIterator<Item = String>) -> String {
    let mut out = format!("({head}");
    for item in items {
        out.push(' ');
        out.push_str(&item);
    }
    out + ")"
}

/// `t` as written when it has no blank, quote, bracket, `$` or backslash; else as a Rust string
/// literal.
fn literal(t: &str) -> String {
    let plain =
        !t.is_empty() && !t.contains(|c: char| c.is_whitespace() || "\"'\\()[]$`".contains(c));
    if plain { t.to_owned() } else { format!("{t:?}") }
}

/// Prints a tree and records the span of each node in tree order. A list, and-or list or
/// pipeline of one element prints as the element, and a word of one part as the part. Spans
/// inside backquotes are offsets into the backquote text, so they are not recorded.
#[derive(Default)]
struct Printer {
    spans: Vec<(&'static str, Span)>,
    in_backquote: usize,
}

impl Printer {
    fn mark(&mut self, label: &'static str, span: Span) {
        if self.in_backquote == 0 {
            self.spans.push((label, span));
        }
    }

    fn program(&mut self, program: &Program) -> String {
        self.mark("program", program.span);
        let lists: Vec<String> = program.commands.iter().map(|l| self.list(l)).collect();
        lists.join(" ")
    }

    fn list(&mut self, list: &List) -> String {
        self.mark("list", list.span);
        let mut items: Vec<String> = list.items.iter().map(|i| self.item(i)).collect();
        if items.len() == 1 { items.remove(0) } else { group(";", items) }
    }

    fn item(&mut self, item: &ListItem) -> String {
        self.mark("item", item.span);
        let and_or = self.and_or(&item.and_or);
        if item.asynchronous { group("&", [and_or]) } else { and_or }
    }

    /// Left to right: `a && b || c` is `(|| (&& a b) c)`.
    fn and_or(&mut self, and_or: &AndOr) -> String {
        self.mark("and-or", and_or.span);
        let mut out = self.pipeline(&and_or.first);
        for (op, pipeline) in &and_or.rest {
            let op = match op {
                AndOrOp::And => "&&",
                AndOrOp::Or => "||",
            };
            out = group(op, [out, self.pipeline(pipeline)]);
        }
        out
    }

    fn pipeline(&mut self, pipeline: &Pipeline) -> String {
        self.mark("pipe", pipeline.span);
        let mut commands: Vec<String> = pipeline.commands.iter().map(|c| self.command(c)).collect();
        for (command, join) in commands.iter_mut().skip(1).zip(&pipeline.joins) {
            if *join == Join::Data {
                *command = format!("|> {command}");
            }
        }
        let out = if commands.len() == 1 { commands.remove(0) } else { group("|", commands) };
        if pipeline.negated { group("!", [out]) } else { out }
    }

    fn command(&mut self, command: &Command) -> String {
        match command {
            Command::Simple(simple) => self.simple(simple),
            Command::Compound(compound) => self.compound(compound),
            Command::Function(f) => {
                self.mark("fn", f.span);
                self.mark("name", f.name_span);
                let label = if f.keyword { "function" } else { "fn" };
                group(label, [f.name.clone(), self.compound(&f.body)])
            }
        }
    }

    fn simple(&mut self, simple: &SimpleCommand) -> String {
        self.mark("cmd", simple.span);
        let items: Vec<String> = simple
            .items
            .iter()
            .map(|item| match item {
                SimpleItem::Assignment(a) => {
                    self.mark("=", a.span);
                    let target = match &a.subscript {
                        Some(subscript) => format!("{}[{}]", a.name, self.word(subscript)),
                        None => a.name.clone(),
                    };
                    let value = match &a.value {
                        AssignmentValue::Word(word) => self.word(word),
                        AssignmentValue::Array(items) => {
                            group("array", items.iter().map(|i| self.array_item(i)))
                        }
                    };
                    group(if a.append { "+=" } else { "=" }, [target, value])
                }
                SimpleItem::Word(word) => self.word(word),
                SimpleItem::Redirect(redirect) => self.redirect(redirect),
            })
            .collect();
        format!("[{}]", items.join(" "))
    }

    fn array_item(&mut self, item: &ArrayItem) -> String {
        let Some(key) = &item.key else { return self.word(&item.value) };
        let key = format!("[{}]", self.word(key));
        group(if item.append { "+=" } else { "=" }, [key, self.word(&item.value)])
    }

    fn redirect(&mut self, redirect: &Redirect) -> String {
        self.mark("redir", redirect.span);
        let fd = redirect.fd.map_or_default(|fd| fd.to_string());
        match &redirect.kind {
            RedirectKind::File(op, target) => {
                let op = match op {
                    RedirectOp::Input => "<",
                    RedirectOp::Output => ">",
                    RedirectOp::Append => ">>",
                    RedirectOp::Clobber => ">|",
                    RedirectOp::ReadWrite => "<>",
                    RedirectOp::DupInput => "<&",
                    RedirectOp::DupOutput => ">&",
                    RedirectOp::Both => "&>",
                    RedirectOp::AppendBoth => "&>>",
                };
                group(&format!("{fd}{op}"), [self.word(target)])
            }
            RedirectKind::HereString(word) => group(&format!("{fd}<<<"), [self.word(word)]),
            RedirectKind::HereDoc(doc) => {
                self.mark("delim", doc.delimiter_span);
                self.mark("body", doc.body_span);
                let dash = if doc.strip_tabs { "-" } else { "" };
                let quoted = if doc.quoted { "q" } else { "" };
                let body: Vec<String> = doc.body.iter().map(|p| self.part(p)).collect();
                let items = std::iter::once(literal(&doc.delimiter)).chain(body);
                group(&format!("{fd}<<{dash}{quoted}"), items)
            }
        }
    }

    /// The redirections follow the parts of the command.
    fn compound(&mut self, compound: &CompoundCommand) -> String {
        self.mark("compound", compound.span);
        let (head, mut items) = match &compound.kind {
            CompoundKind::BraceGroup(list) => ("brace", vec![self.list(list)]),
            CompoundKind::Always { body, always } => {
                ("always", vec![self.list(body), self.list(always)])
            }
            CompoundKind::Subshell(list) => ("sub", vec![self.list(list)]),
            CompoundKind::For(f) => {
                self.mark("name", f.name_span);
                let mut items = vec![f.name.clone()];
                if let Some(words) = &f.words {
                    items.push(group("in", words.iter().map(|w| self.word(w)).collect::<Vec<_>>()));
                }
                items.push(self.list(&f.body));
                ("for", items)
            }
            CompoundKind::Case(c) => {
                let mut items = vec![self.word(&c.subject)];
                items.extend(c.items.iter().map(|i| self.case_item(i)));
                ("case", items)
            }
            CompoundKind::If(i) => {
                let mut items = vec![self.list(&i.condition), self.list(&i.then_body)];
                for (condition, body) in &i.elifs {
                    items.push(group("elif", [self.list(condition), self.list(body)]));
                }
                if let Some(body) = &i.else_body {
                    items.push(group("else", [self.list(body)]));
                }
                ("if", items)
            }
            CompoundKind::While(l) => ("while", vec![self.list(&l.condition), self.list(&l.body)]),
            CompoundKind::Until(l) => ("until", vec![self.list(&l.condition), self.list(&l.body)]),
            CompoundKind::Arithmetic(text) => ("arith", vec![format!("{text:?}")]),
            CompoundKind::ArithmeticFor(f) => {
                let parts = [&f.init, &f.condition, &f.step].map(|part| format!("{part:?}"));
                ("arith-for", [parts.to_vec(), vec![self.list(&f.body)]].concat())
            }
            CompoundKind::Test(test) => ("cond", vec![self.test(test)]),
        };
        items.extend(compound.redirects.iter().map(|r| self.redirect(r)));
        group(head, items)
    }

    fn test(&mut self, test: &Test) -> String {
        match test {
            Test::List(groups) => {
                let one = |op, mut tests: Vec<_>| match tests.len() {
                    1 => tests.remove(0),
                    _ => group(op, tests),
                };
                let all =
                    groups.iter().map(|g| one("&&", g.iter().map(|t| self.test(t)).collect()));
                one("||", all.collect())
            }
            Test::Not(inner) => group("!", [self.test(inner)]),
            Test::Word(word) => self.word(word),
            Test::Unary(letter, word) => group(&format!("-{letter}"), [self.word(word)]),
            Test::Binary(left, op, right) => group(op, [self.word(left), self.word(right)]),
        }
    }

    /// `((pattern ..) body terminator)`.
    fn case_item(&mut self, item: &CaseItem) -> String {
        self.mark("case-item", item.span);
        let patterns: Vec<String> = item.patterns.iter().map(|w| self.word(w)).collect();
        let mut out = format!("(({})", patterns.join(" "));
        if let Some(body) = &item.body {
            out = format!("{out} {}", self.list(body));
        }
        match item.terminator {
            Some(CaseTerminator::Break) => out.push_str(" ;;"),
            Some(CaseTerminator::FallThrough) => out.push_str(" ;&"),
            Some(CaseTerminator::Continue) => out.push_str(" ;;&"),
            None => {}
        }
        out + ")"
    }

    fn word(&mut self, word: &Word) -> String {
        self.mark("word", word.span);
        if let [part] = word.parts.as_slice() {
            self.part(part)
        } else {
            self.parts("w", &word.parts)
        }
    }

    fn parts(&mut self, head: &str, parts: &[WordPart]) -> String {
        let parts: Vec<String> = parts.iter().map(|p| self.part(p)).collect();
        group(head, parts)
    }

    fn part(&mut self, part: &WordPart) -> String {
        match part {
            WordPart::Literal(span, t) => {
                self.mark("lit", *span);
                literal(t)
            }
            WordPart::Escaped(span, c) => {
                self.mark("esc", *span);
                format!("\\{c}")
            }
            WordPart::SingleQuoted(span, t) => {
                self.mark("sq", *span);
                format!("(sq {t:?})")
            }
            WordPart::DollarSingleQuoted(span, t) => {
                self.mark("dsq", *span);
                format!("(dsq {t:?})")
            }
            WordPart::DoubleQuoted(span, parts) => {
                self.mark("dq", *span);
                self.parts("dq", parts)
            }
            WordPart::Parameter(p) => {
                self.mark("param", p.span);
                let name = format!("{}{}", if p.indirect { "!" } else { "" }, p.name);
                let name = match &p.subscript {
                    None => name,
                    Some(Subscript::At) => format!("{name}@"),
                    Some(Subscript::Star) => format!("{name}*"),
                    Some(Subscript::Word(word)) => format!("{name}[{}]", self.word(word)),
                };
                let name = if p.flags.is_none() { name } else { format!("{:?}{name}", p.flags()) };
                match &p.modifier {
                    Modifier::Plain => format!("${name}"),
                    Modifier::Length => format!("($# {name})"),
                    Modifier::IsSet => format!("($+ {name})"),
                    Modifier::Keys => format!("($! {name})"),
                    Modifier::Op { op, colon, word } => {
                        let colon = if *colon { ":" } else { "" };
                        let op = match op {
                            ParamOp::Default => "-",
                            ParamOp::Assign => "=",
                            ParamOp::Error => "?",
                            ParamOp::Alternative => "+",
                            ParamOp::SmallestSuffix => "%",
                            ParamOp::LargestSuffix => "%%",
                            ParamOp::SmallestPrefix => "#",
                            ParamOp::LargestPrefix => "##",
                        };
                        group("$", [name, format!("{colon}{op}"), self.word(word)])
                    }
                    Modifier::Case { upper, all, pattern } => {
                        let op = if *upper { "^" } else { "," }.repeat(1 + usize::from(*all));
                        group("$", [name, op, self.word(pattern)])
                    }
                    Modifier::Transform(op) => group("$", [name, format!("@{op}")]),
                    Modifier::Replace { place, pattern, text } => {
                        let place = match place {
                            ReplacePlace::First => "$/",
                            ReplacePlace::All => "$//",
                            ReplacePlace::Start => "$/#",
                            ReplacePlace::End => "$/%",
                        };
                        group(place, [name, self.word(pattern), self.word(text)])
                    }
                    Modifier::Slice { offset, length } => {
                        let words = std::iter::once(offset).chain(length).map(|w| self.word(w));
                        group("$:", std::iter::once(name).chain(words.collect::<Vec<_>>()))
                    }
                }
            }
            WordPart::CommandSubstitution(span, program) => {
                self.mark("cs", *span);
                group("cs", Some(self.program(program)).filter(|p| !p.is_empty()))
            }
            WordPart::ProcessSubstitution(span, op, program) => {
                self.mark("ps", *span);
                let head = if *op == RedirectOp::Input { "ps<" } else { "ps>" };
                group(head, [self.program(program)])
            }
            WordPart::Backquoted(b) => {
                self.mark("bq", b.span);
                self.in_backquote += 1;
                let program = Some(self.program(&b.program)).filter(|p| !p.is_empty());
                self.in_backquote -= 1;
                group("bq", std::iter::once(format!("{:?}", b.text)).chain(program))
            }
            WordPart::Arithmetic(span, t) => {
                self.mark("ar", *span);
                format!("(ar {t:?})")
            }
        }
    }
}

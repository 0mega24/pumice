use crate::token::Span;

/// A sequence of complete commands (XCU 2.10.2 `program`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Program {
    /// From the first command to the end of the last one.
    pub span: Span,

    /// The complete commands, in source order.
    pub commands: Vec<List>,
}

/// And-or lists with their separators: a `complete_command`, a `compound_list` or a `term`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct List {
    /// From the first and-or list to its last separator.
    pub span: Span,

    /// The items, in source order.
    pub items: Vec<ListItem>,
}

/// One and-or list in a [`List`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListItem {
    /// The and-or list and its separator.
    pub span: Span,

    /// The commands.
    pub and_or: AndOr,

    /// True when the separator is `&`.
    pub asynchronous: bool,
}

/// Pipelines joined by `&&` and `||`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AndOr {
    /// From the first pipeline to the end of the last one.
    pub span: Span,

    /// The first pipeline.
    pub first: Pipeline,

    /// Each later pipeline with the operator before it.
    pub rest: Vec<(AndOrOp, Pipeline)>,
}

/// The operator between two pipelines of an [`AndOr`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AndOrOp {
    /// `&&`
    And,

    /// `||`
    Or,
}

/// Commands joined by `|`, with an optional `!` before them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pipeline {
    /// From `!` or the first command to the end of the last command.
    pub span: Span,

    /// True when the pipeline starts with the reserved word `!`.
    pub negated: bool,

    /// The commands, at least one.
    pub commands: Vec<Command>,
}

/// One command of a pipeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Assignments, words and redirections.
    Simple(SimpleCommand),

    /// A compound command and its redirections.
    Compound(CompoundCommand),

    /// `name() compound-command`.
    Function(FunctionDefinition),
}

/// A simple command (XCU 2.9.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimpleCommand {
    /// From the first item to the end of the last one.
    pub span: Span,

    /// The items in source order. Assignments come only before the first word.
    pub items: Vec<SimpleItem>,
}

/// One item of a [`SimpleCommand`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SimpleItem {
    /// `name=value` before the command name.
    Assignment(Assignment),

    /// The command name or an argument.
    Word(Word),

    /// A redirection.
    Redirect(Redirect),
}

/// A variable assignment `name=value`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assignment {
    /// The whole assignment word.
    pub span: Span,

    /// The variable name.
    pub name: String,

    /// The text after `=`. It can have no parts.
    pub value: Word,
}

/// A compound command (XCU 2.9.4) and the redirections after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompoundCommand {
    /// From the first reserved word or `(` to the end of the last redirection.
    pub span: Span,

    /// The command.
    pub kind: CompoundKind,

    /// The redirections after the command.
    pub redirects: Vec<Redirect>,
}

/// The kinds of compound command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompoundKind {
    /// `{ list; }`
    BraceGroup(List),

    /// `( list )`
    Subshell(List),

    /// `for name in words; do list; done`
    For(ForClause),

    /// `case word in ... esac`
    Case(CaseClause),

    /// `if list; then list; elif ...; else list; fi`
    If(IfClause),

    /// `while list; do list; done`
    While(LoopClause),

    /// `until list; do list; done`
    Until(LoopClause),
}

/// A `for` loop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForClause {
    /// The loop variable.
    pub name: String,

    /// The text of the loop variable.
    pub name_span: Span,

    /// The words after `in`, or `None` when there is no `in` and the loop uses `"$@"`.
    pub words: Option<Vec<Word>>,

    /// The commands between `do` and `done`.
    pub body: List,
}

/// A `case` command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseClause {
    /// The word after `case`.
    pub subject: Word,

    /// The items, in source order.
    pub items: Vec<CaseItem>,
}

/// One `pattern) list ;;` item of a `case` command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseItem {
    /// From the first pattern (or its `(`) to the terminator.
    pub span: Span,

    /// The patterns joined by `|`, at least one.
    pub patterns: Vec<Word>,

    /// The commands, or `None` when the item has none.
    pub body: Option<List>,

    /// The terminator, or `None` for a last item with no terminator.
    pub terminator: Option<CaseTerminator>,
}

/// The end of a [`CaseItem`] (XCU 2.9.4.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaseTerminator {
    /// `;;`: stop after this item.
    Break,

    /// `;&`: also run the body of the next item.
    FallThrough,
}

/// An `if` command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IfClause {
    /// The commands after `if`.
    pub condition: List,

    /// The commands after `then`.
    pub then_body: List,

    /// Each `elif` condition and its `then` body.
    pub elifs: Vec<(List, List)>,

    /// The commands after `else`.
    pub else_body: Option<List>,
}

/// A `while` or `until` loop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoopClause {
    /// The commands before `do`.
    pub condition: List,

    /// The commands between `do` and `done`.
    pub body: List,
}

/// A function definition (XCU 2.9.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionDefinition {
    /// From the name to the end of the body.
    pub span: Span,

    /// The function name.
    pub name: String,

    /// The text of the function name.
    pub name_span: Span,

    /// The function body.
    pub body: Box<CompoundCommand>,
}

/// A redirection (XCU 2.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Redirect {
    /// From the `IO_NUMBER` or operator to the end of the target word.
    pub span: Span,

    /// The file descriptor before the operator.
    pub fd: Option<u32>,

    /// The operator and its target.
    pub kind: RedirectKind,
}

/// The operator and target of a [`Redirect`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RedirectKind {
    /// An operator with a word target.
    File(RedirectOp, Word),

    /// `<<` or `<<-` with its body.
    HereDoc(HereDoc),
}

/// A redirection operator with a word target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RedirectOp {
    /// `<`
    Input,

    /// `>`
    Output,

    /// `>>`
    Append,

    /// `>|`
    Clobber,

    /// `<>`
    ReadWrite,

    /// `<&`
    DupInput,

    /// `>&`
    DupOutput,
}

/// A here-document (XCU 2.7.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HereDoc {
    /// The delimiter word after the operator.
    pub delimiter_span: Span,

    /// The delimiter after quote removal.
    pub delimiter: String,

    /// True when a part of the delimiter word is quoted. The body then has no expansions.
    pub quoted: bool,

    /// True for `<<-`: leading tabs are removed from the body lines and the end line.
    pub strip_tabs: bool,

    /// The body lines, from the line after the operator to the end line, the end line included.
    pub body_span: Span,

    /// The body after tab removal, without the end line.
    pub body: Vec<WordPart>,
}

/// A word: a sequence of parts with no blank between them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Word {
    /// The whole word.
    pub span: Span,

    /// The parts, in source order.
    pub parts: Vec<WordPart>,
}

/// One part of a [`Word`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WordPart {
    /// Literal text, line continuations removed.
    Literal(Span, String),

    /// A character quoted with a backslash.
    Escaped(Span, char),

    /// The text between single quotes.
    SingleQuoted(Span, String),

    /// The text between `$'` and `'`, escape sequences not yet decoded (XCU 2.2.4).
    DollarSingleQuoted(Span, String),

    /// The parts between double quotes.
    DoubleQuoted(Span, Vec<WordPart>),

    /// A parameter expansion.
    Parameter(Parameter),

    /// `$(..)`
    CommandSubstitution(Span, Program),

    /// A backquoted command substitution.
    Backquoted(Backquoted),

    /// `$((..))` with the text between the parentheses.
    Arithmetic(Span, String),
}

/// A parameter expansion (XCU 2.6.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    /// From `$` to the end of the name or to `}`.
    pub span: Span,

    /// The name: a variable name, digits, or one of `@ * # ? - $ ! 0`.
    pub name: String,

    /// What the expansion does with the value.
    pub modifier: Modifier,
}

/// The form of a [`Parameter`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Modifier {
    /// `$name` or `${name}`.
    Plain,

    /// `${#name}`.
    Length,

    /// `${name op word}`.
    Op {
        /// The operator.
        op: ParamOp,

        /// True when the operator starts with `:`.
        colon: bool,

        /// The word after the operator. It can have no parts.
        word: Word,
    },
}

/// A parameter expansion operator, without its `:`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamOp {
    /// `-`: use a default value.
    Default,

    /// `=`: assign a default value.
    Assign,

    /// `?`: error when unset.
    Error,

    /// `+`: use an alternative value.
    Alternative,

    /// `%`: remove the smallest suffix pattern.
    SmallestSuffix,

    /// `%%`: remove the largest suffix pattern.
    LargestSuffix,

    /// `#`: remove the smallest prefix pattern.
    SmallestPrefix,

    /// `##`: remove the largest prefix pattern.
    LargestPrefix,
}

/// A backquoted command substitution (XCU 2.6.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backquoted {
    /// From the opening to the closing backquote.
    pub span: Span,

    /// The text between the backquotes after backslash removal.
    pub text: String,

    /// The program parsed from `text`. Its spans are offsets into `text`.
    pub program: Program,
}

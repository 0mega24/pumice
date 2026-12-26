use std::rc::Rc;

use crate::token::Span;

/// A sequence of complete commands (XCU 2.10.2 `program`). `span` runs from the first command to
/// the end of the last one.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Program {
    pub span: Span,
    pub commands: Vec<List>,
}

/// And-or lists with their separators: a `complete_command`, a `compound_list` or a `term`. `span`
/// runs from the first and-or list to its last separator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct List {
    pub span: Span,
    pub items: Vec<ListItem>,
}

/// One and-or list with its separator, in a [`List`]. `asynchronous` is true when the separator is
/// `&`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListItem {
    pub span: Span,
    pub and_or: AndOr,
    pub asynchronous: bool,
}

/// Pipelines joined by `&&` and `||`. `span` runs from the first pipeline to the end of the last
/// one. `rest` has each later pipeline with the operator before it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AndOr {
    pub span: Span,
    pub first: Pipeline,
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

/// Commands joined by `|` or `|>`, with an optional `!` before them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pipeline {
    /// From `!` or the first command to the end of the last command.
    pub span: Span,

    /// True when the pipeline starts with the reserved word `!`.
    pub negated: bool,

    /// The commands, at least one.
    pub commands: Vec<Command>,

    /// The operator after each command but the last one.
    pub joins: Vec<Join>,
}

/// The operator between two commands of a [`Pipeline`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Join {
    /// `|`
    Pipe,

    /// `|>`, which is not an operator in posix mode.
    Data,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Assignments, words and redirections.
    Simple(SimpleCommand),

    /// A compound command and its redirections.
    Compound(CompoundCommand),

    /// `name() compound-command`.
    Function(FunctionDefinition),
}

impl Command {
    /// The source range of the whole command.
    #[must_use]
    pub const fn span(&self) -> Span {
        match self {
            Self::Simple(c) => c.span,
            Self::Compound(c) => c.span,
            Self::Function(f) => f.span,
        }
    }
}

/// A simple command (XCU 2.9.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimpleCommand {
    /// From the first item to the end of the last one.
    pub span: Span,

    /// The items in source order. Assignments come before the first word, and also after it when it
    /// is `declare`, `typeset`, `local`, `export` or `readonly`.
    pub items: Vec<SimpleItem>,
}

/// One item of a [`SimpleCommand`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SimpleItem {
    Assignment(Assignment),
    Word(Word),
    Redirect(Redirect),
}

/// A variable assignment `name=value`, `name[subscript]=value`, or with `append` one with `+=`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assignment {
    pub span: Span,
    pub name: String,
    pub subscript: Option<Word>,
    pub append: bool,
    pub value: AssignmentValue,
}

impl Assignment {
    /// True for a word with no subscript before it.
    #[must_use]
    pub const fn is_scalar(&self) -> bool {
        self.subscript.is_none() && matches!(self.value, AssignmentValue::Word(_))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssignmentValue {
    /// The text after `=`. It can have no parts.
    Word(Word),

    /// `(item...)`
    Array(Vec<ArrayItem>),
}

/// An item of an array literal: `value`, `[key]=value` or with `append` `[key]+=value`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArrayItem {
    pub key: Option<Word>,
    pub append: bool,
    pub value: Word,
}

/// A compound command (XCU 2.9.4) and the redirections after it. `span` runs from the first
/// reserved word or `(` to the end of the last redirection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompoundCommand {
    pub span: Span,
    pub kind: CompoundKind,
    pub redirects: Vec<Redirect>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompoundKind {
    /// `{ list; }`
    BraceGroup(List),

    /// `{ list } always { list }` (zsh): the second list runs after the first, however it ends.
    /// Boxed: a second list in the enum would deepen every compound frame.
    Always { body: List, always: Box<List> },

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

    /// `((text))`, with the text between the parentheses.
    Arithmetic(String),

    /// `for ((init; condition; step)) do list; done`
    ArithmeticFor(ArithmeticFor),

    /// `[[ test ]]`
    Test(Test),
}

/// The expression of `[[ ]]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Test {
    /// Groups joined by `||` of tests joined by `&&`, each at least one.
    List(Vec<Vec<Self>>),

    /// `! test`
    Not(Box<Self>),

    /// One word: true when it is not empty.
    Word(Word),

    /// `-f word`: the letter of the operator and its operand.
    Unary(char, Word),

    /// `left op right`
    Binary(Word, &'static str, Word),
}

/// A `for (( ; ; ))` loop: its three expressions as they are written, each of which can be empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArithmeticFor {
    pub init: String,
    pub condition: String,
    pub step: String,
    pub body: List,
}

/// A `for` loop. `words` is `None` when there is no `in`; the loop then uses `"$@"`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForClause {
    pub name: String,
    pub name_span: Span,
    pub words: Option<Vec<Word>>,
    pub body: List,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseClause {
    pub subject: Word,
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

    /// `;;&` of bash: also test the patterns of the next items.
    Continue,
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoopClause {
    /// The commands before `do`.
    pub condition: List,

    /// The commands between `do` and `done`.
    pub body: List,
}

/// A function definition (XCU 2.9.5). `span` runs from the name, or from the `keyword` `function`,
/// to the end of the body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionDefinition {
    pub span: Span,
    pub keyword: bool,
    pub name: String,
    pub name_span: Span,
    pub body: Rc<CompoundCommand>,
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

/// The operator and target of a [`Redirect`]. `HereDoc` is `<<` or `<<-` with its body, `HereString` is `<<<`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RedirectKind {
    File(RedirectOp, Word),
    HereString(Word),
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

    /// `&>`: standard output and standard error to the file.
    Both,

    /// `&>>`
    AppendBoth,
}

/// A here-document (XCU 2.7.4). `delimiter` is the delimiter after quote removal. `quoted` is true
/// when a part of the delimiter word is quoted; the body then has no expansions. `strip_tabs` is
/// true for `<<-`: leading tabs are removed from the body lines and the end line. `body_span`
/// covers the body lines, from the line after the operator to the end line, the end line included.
/// `body` is the body after tab removal, without the end line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HereDoc {
    pub delimiter_span: Span,
    pub delimiter: String,
    pub quoted: bool,
    pub strip_tabs: bool,
    pub body_span: Span,
    pub body: Vec<WordPart>,
}

/// A word: a sequence of parts with no blank between them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Word {
    pub span: Span,
    pub parts: Vec<WordPart>,
}

/// One part of a [`Word`]. `Literal` text has its line continuations removed. `DollarSingleQuoted`
/// is the text between `$'` and `'`, with the escape sequences not yet decoded (XCU 2.2.4).
/// `Arithmetic` is `$((..))` with the text between the parentheses. `ProcessSubstitution` is `<(..)`
/// (`Input`) or `>(..)` (`Output`). What can nest is shared, so that a copy does not walk the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WordPart {
    Literal(Span, String),
    Escaped(Span, char),
    SingleQuoted(Span, String),
    DollarSingleQuoted(Span, String),
    DoubleQuoted(Span, Vec<WordPart>),
    Parameter(Rc<Parameter>),
    CommandSubstitution(Span, Rc<Program>),
    ProcessSubstitution(Span, RedirectOp, Rc<Program>),
    Backquoted(Backquoted),
    Arithmetic(Span, String),
}

/// A parameter expansion (XCU 2.6.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    /// From `$` to the end of the name or to `}`.
    pub span: Span,

    /// The name: a variable name, digits, or one of `@ * # ? - $ ! 0`.
    pub name: String,

    /// The text in `[..]` after a variable name.
    pub subscript: Option<Subscript>,

    /// True for `${!name}`: the value names the parameter that expands, with the modifier.
    pub indirect: bool,

    /// What the expansion does with the value.
    pub modifier: Modifier,

    /// The zsh flags of `${(flags)name}`, in order. `Some` with no flag for `${()name}`.
    pub flags: Option<Vec<ParamFlag>>,
}

impl Parameter {
    /// The flags, none when there is no `(..)`.
    #[must_use]
    pub fn flags(&self) -> &[ParamFlag] {
        self.flags.as_deref().unwrap_or_default()
    }
}

/// A flag of `${(flags)name}` (zsh).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParamFlag {
    /// `j:x:` and `F` (with a newline): joins the elements.
    Join(String),

    /// `s:x:` and `f` (with a newline): splits the value.
    Split(String),

    /// `U`
    Upper,

    /// `L`
    Lower,

    /// `k`: the keys of an associative array.
    Keys,

    /// `v`: the values of an associative array.
    Values,

    /// `@`: in double quotes, one field for each element.
    Each,

    /// `q`: quotes for reuse as shell input.
    Quote,

    /// `Q`: removes one level of quotes.
    Unquote,

    /// A flag that psh does not know: an error when the expansion runs, so that zsh code in a
    /// branch that does not run still parses.
    Unknown(char),
}

/// The subscript of a [`Parameter`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Subscript {
    /// `[@]`
    At,

    /// `[*]`
    Star,

    /// `[word]`
    Word(Word),
}

/// The form of a [`Parameter`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Modifier {
    /// `$name` or `${name}`.
    Plain,

    /// `${#name}`.
    Length,

    /// `${!name[@]}` or `${!name[*]}`.
    Keys,

    /// `${+name}` (zsh): 1 when the parameter or element is set, else 0.
    IsSet,

    /// `${name op word}`.
    Op {
        op: ParamOp,

        /// True when the operator starts with `:`.
        colon: bool,

        /// The word after the operator. It can have no parts.
        word: Word,
    },

    /// `${name^pattern}` (`upper`) or `${name,pattern}`; with `all`, `^^` or `,,`. The word can have
    /// no parts.
    Case { upper: bool, all: bool, pattern: Word },

    /// `${name@op}` (bash): `Q` quote, `E` escapes, `P` prompt, `A` assignment, `a` attributes,
    /// `U` `u` `L` case, `K` `k` keys and values. Any other letter is an error when it runs.
    Transform(char),

    /// `${name/pattern/text}`. The words can have no parts.
    Replace { place: ReplacePlace, pattern: Word, text: Word },

    /// `${name:offset:length}`. The words are arithmetic and can have no parts.
    Slice { offset: Word, length: Option<Word> },
}

/// The matches that a [`Modifier::Replace`] replaces: the first one (`/`), all (`//`), or one at the
/// start (`/#`) or the end (`/%`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplacePlace {
    First,
    All,
    Start,
    End,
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

impl ParamOp {
    /// True when the word after the operator is a pattern.
    #[must_use]
    pub const fn is_pattern(self) -> bool {
        matches!(
            self,
            Self::SmallestSuffix | Self::LargestSuffix | Self::SmallestPrefix | Self::LargestPrefix
        )
    }
}

/// A backquoted command substitution (XCU 2.6.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backquoted {
    /// From the opening to the closing backquote.
    pub span: Span,

    /// The text between the backquotes after backslash removal.
    pub text: String,

    /// The program parsed from `text`. Its spans are offsets into `text`.
    pub program: Rc<Program>,
}

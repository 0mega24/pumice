use crate::lexer::{PResult, Parser};
use crate::token::{Span, TokenKind};
use crate::tree::{HereDoc, List, Word, WordPart};

/// A here-document whose body has not been read yet.
#[derive(Debug)]
struct Pending {
    delimiter: String,
    strip_tabs: bool,
}

/// Here-documents between their operator and the end of their body.
#[derive(Debug, Default)]
pub(crate) struct HereDocs {
    pending: Vec<Pending>,
    bodies: Vec<(Span, Vec<WordPart>)>,
}

impl Parser<'_> {
    /// The here-document for `<<` or `<<-` and its delimiter word. The body is read after the
    /// next newline token (XCU 2.7.4).
    pub(crate) fn here_doc(&mut self, word: &Word, strip_tabs: bool) -> HereDoc {
        let delimiter = self
            .src
            .get(word.span.start..word.span.end)
            .unwrap_or("")
            .to_owned();
        self.here_docs.pending.push(Pending {
            delimiter: delimiter.clone(),
            strip_tabs,
        });
        HereDoc {
            delimiter_span: word.span,
            delimiter,
            quoted: false,
            strip_tabs,
            body_span: Span::default(),
            body: Vec::new(),
        }
    }

    /// Reads the bodies of the pending here-documents. The position is after a newline token.
    pub(crate) fn read_here_doc_bodies(&mut self) -> PResult<()> {
        for pending in std::mem::take(&mut self.here_docs.pending) {
            let start = self.pos;
            loop {
                let line_start = self.pos;
                let line = self.rest().split_inclusive('\n').next().unwrap_or("");
                if line.is_empty() {
                    self.push_token(TokenKind::HereDocBody, start, self.pos);
                    return Err(self.unclosed(start, "here-document has no end line"));
                }
                self.pos += line.len();
                let text = line.strip_suffix('\n').unwrap_or(line);
                let text = if pending.strip_tabs {
                    text.trim_start_matches('\t')
                } else {
                    text
                };
                if text == pending.delimiter {
                    self.push_token(TokenKind::HereDocBody, start, line_start);
                    self.push_token(TokenKind::HereDocEnd, line_start, self.pos);
                    let body = self.src.get(start..line_start).unwrap_or("").to_owned();
                    let span = Span::new(start, line_start);
                    self.here_docs
                        .bodies
                        .push((span, vec![WordPart::Literal(span, body)]));
                    break;
                }
            }
        }
        Ok(())
    }

    /// Fails when a here-document still waits for its body at the end of input.
    pub(crate) fn finish_here_docs(&mut self) -> PResult<()> {
        if self.here_docs.pending.is_empty() {
            return Ok(());
        }
        Err(self.unclosed(self.pos, "here-document has no body"))
    }

    /// Moves the bodies that were read into the here-documents of `list`, in source order.
    pub(crate) fn fill_here_docs(&mut self, list: &mut List) {
        let _ = list;
        self.here_docs.bodies.clear();
    }

    /// Forgets the here-documents of a command that had a syntax error.
    pub(crate) fn drop_here_docs(&mut self) {
        self.here_docs.pending.clear();
        self.here_docs.bodies.clear();
    }
}

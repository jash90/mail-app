//! How much a browser would make of the markup of a mail.
//!
//! For most tags a parser looks through all elements that are open, and
//! formatting that nobody closed is opened again in every paragraph. That way
//! 74 KB of markup took four seconds and became a page of 196 MB. The parser
//! itself runs here, into a tree that keeps nothing but the numbers. Counting
//! tags instead would not do: which ones a parser ignores is for the writer of
//! the mail to choose.

use html5ever::driver::{ParseOpts, parse_fragment};
use html5ever::tendril::{StrTendril, TendrilSink};
use html5ever::tree_builder::{ElementFlags, NodeOrText, QuirksMode, TreeSink};
use html5ever::{Attribute, ExpandedName, QualName, local_name, ns};
use std::borrow::Cow;
use std::cell::Cell;
use std::rc::Rc;

/// WebKit and Chromium stop nesting elements at the same depth.
const MAX_DEPTH: usize = 512;

/// How many times longer than the mail its elements may become. Old mail
/// programs left formatting open, so two or three times is honest.
const MAX_GROWTH: usize = 10;

/// What a mail may have on top of that. Short ones can be badly broken, and a
/// page of a megabyte does no harm.
const SPARE: usize = 1024 * 1024;

/// Bytes between two looks at the numbers.
const STEP: usize = 1024;

pub fn is_reasonable(html: &str) -> bool {
    let max_size = html.len() * MAX_GROWTH + SPARE;
    // The same start as in ammonia
    let context = QualName::new(None, ns!(html), local_name!("div"));
    let options = ParseOpts::default();
    let mut parser = parse_fragment(Meter::default(), options, context, Vec::new(), false);
    let mut rest = html;
    while !rest.is_empty() {
        let (piece, others) = rest.split_at(rest.floor_char_boundary(STEP));
        parser.process(piece.into());
        let meter = &parser.tokenizer.sink.sink;
        if meter.depth.get() > MAX_DEPTH || meter.size.get() > max_size {
            return false;
        }
        rest = others;
    }
    true
}

#[derive(Default)]
struct Meter {
    /// Of the deepest element so far.
    depth: Cell<usize>,
    /// Of the tags of all elements, in bytes.
    size: Cell<usize>,
}

/// An element, a comment or the document.
struct Node {
    name: QualName,
    depth: Cell<usize>,
    is_integration_point: bool,
}

impl Node {
    fn new(name: QualName, is_integration_point: bool) -> Rc<Node> {
        Rc::new(Node {
            name,
            depth: Cell::new(0),
            is_integration_point,
        })
    }

    fn unnamed() -> Rc<Node> {
        Node::new(QualName::new(None, ns!(), local_name!("")), false)
    }
}

impl Meter {
    fn place(&self, node: NodeOrText<Rc<Node>>, depth: usize) {
        if let NodeOrText::AppendNode(node) = node {
            node.depth.set(depth);
            self.depth.set(self.depth.get().max(depth));
        }
    }
}

impl TreeSink for Meter {
    type Handle = Rc<Node>;
    type Output = ();
    type ElemName<'a> = ExpandedName<'a>;

    fn finish(self) {}

    fn get_document(&self) -> Rc<Node> {
        Node::unnamed()
    }

    fn elem_name<'a>(&'a self, node: &'a Rc<Node>) -> ExpandedName<'a> {
        node.name.expanded()
    }

    fn create_element(
        &self,
        name: QualName,
        attributes: Vec<Attribute>,
        flags: ElementFlags,
    ) -> Rc<Node> {
        let attributes = attributes.iter();
        let attributes: usize = attributes
            .map(|it| it.name.local.len() + it.value.len() + " =\"\"".len())
            .sum();
        let tags = 2 * name.local.len() + "<></>".len();
        self.size.set(self.size.get() + tags + attributes);
        Node::new(name, flags.mathml_annotation_xml_integration_point)
    }

    fn append(&self, parent: &Rc<Node>, child: NodeOrText<Rc<Node>>) {
        self.place(child, parent.depth.get() + 1);
    }

    fn append_before_sibling(&self, sibling: &Rc<Node>, child: NodeOrText<Rc<Node>>) {
        self.place(child, sibling.depth.get());
    }

    fn append_based_on_parent_node(
        &self,
        table: &Rc<Node>,
        _: &Rc<Node>,
        child: NodeOrText<Rc<Node>>,
    ) {
        self.place(child, table.depth.get());
    }

    fn get_template_contents(&self, template: &Rc<Node>) -> Rc<Node> {
        template.clone()
    }

    fn same_node(&self, a: &Rc<Node>, b: &Rc<Node>) -> bool {
        Rc::ptr_eq(a, b)
    }

    fn is_mathml_annotation_xml_integration_point(&self, node: &Rc<Node>) -> bool {
        node.is_integration_point
    }

    fn create_comment(&self, _: StrTendril) -> Rc<Node> {
        Node::unnamed()
    }

    fn create_pi(&self, _: StrTendril, _: StrTendril) -> Rc<Node> {
        Node::unnamed()
    }

    // None of the rest makes the page longer or deeper
    fn parse_error(&self, _: Cow<'static, str>) {}
    fn append_doctype_to_document(&self, _: StrTendril, _: StrTendril, _: StrTendril) {}
    fn set_quirks_mode(&self, _: QuirksMode) {}
    fn add_attrs_if_missing(&self, _: &Rc<Node>, _: Vec<Attribute>) {}
    fn remove_from_parent(&self, _: &Rc<Node>) {}
    fn reparent_children(&self, _: &Rc<Node>, _: &Rc<Node>) {}
}

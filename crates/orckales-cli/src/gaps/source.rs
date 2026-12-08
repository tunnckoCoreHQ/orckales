//! What the source of the package says without a build: its functions, the
//! functions that each one refers to, its probe calls, and the attributes
//! that hide code from cargo-mutants.
//!
//! The reading knows no types. It follows a reference that names its target
//! by a path: `helper(..)`, `module::helper(..)`, `Self::helper(..)`,
//! `self.helper(..)`, `Type::new(..)`, and a function passed by name. It
//! does not follow a method call on a value other than `self`, and it does
//! not follow a trait object.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use quote::ToTokens;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

/// The calls that only report to the oracle. A mutant in one of them
/// changes no behavior of production.
const PROBE_CALLS: [&str; 3] = [
    "orckales_core::probe",
    "orckales_core::work::add",
    "orckales_core::work::tick",
];

/// Lines of a file, from the first to the last, counted from 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lines {
    pub first: u32,
    pub last: u32,
}

impl Lines {
    fn of(span: proc_macro2::Span) -> Self {
        Self {
            first: span.start().line as u32,
            last: span.end().line as u32,
        }
    }

    pub fn holds(self, line: u32) -> bool {
        self.first <= line && line <= self.last
    }

    pub fn overlaps(self, other: Lines) -> bool {
        self.first <= other.last && other.first <= self.last
    }
}

/// A line and a column, both counted from 1, as cargo-mutants counts them.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Position {
    pub line: u32,
    pub column: u32,
}

impl Position {
    fn of(place: proc_macro2::LineColumn) -> Self {
        Self {
            line: place.line as u32,
            column: place.column as u32 + 1,
        }
    }
}

#[derive(Debug)]
pub struct Function {
    /// The file, relative to the package.
    pub file: String,
    /// The path in the file, as an `owns` entry writes it: `Memo::get`.
    pub path: String,
    pub lines: Lines,
    /// The name in the crate: `crate::memo::Memo::get`.
    name: String,
    /// The names in the crate that its body may refer to.
    refers: Vec<String>,
}

/// An attribute `mutants::skip` and the lines that it hides.
#[derive(Debug)]
pub struct Skip {
    pub file: String,
    pub line: u32,
    pub hides: Lines,
}

#[derive(Debug)]
struct Probe {
    file: String,
    from: Position,
    to: Position,
}

#[derive(Debug, Default)]
pub struct Source {
    pub functions: Vec<Function>,
    pub skips: Vec<Skip>,
    /// The files that are not Rust source as `syn` reads it, each with the
    /// reason.
    pub unread: Vec<(String, String)>,
    probes: Vec<Probe>,
}

impl Source {
    /// Reads every `.rs` file under `src` of the package at `package`, and
    /// the files `more`, which are relative to the package.
    pub fn read(package: &Path, more: &BTreeSet<&str>) -> Self {
        let mut files: BTreeSet<String> = more.iter().map(|file| file.to_string()).collect();
        collect_files(package, Path::new("src"), &mut files);

        let mut source = Self::default();
        for file in files {
            let Ok(text) = std::fs::read_to_string(package.join(&file)) else {
                continue;
            };
            match syn::parse_file(&text) {
                Ok(parsed) => Reader::new(&file, &mut source).visit_file(&parsed),
                Err(error) => source.unread.push((file, error.to_string())),
            }
        }

        source
    }

    /// The functions that `seeds` reach through the references this reading
    /// follows, and the seeds themselves.
    pub fn reached(&self, seeds: &BTreeSet<usize>) -> BTreeSet<usize> {
        let mut by_name: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for (index, function) in self.functions.iter().enumerate() {
            by_name.entry(&function.name).or_default().push(index);
        }

        let mut reached = seeds.clone();
        let mut waiting: Vec<usize> = seeds.iter().copied().collect();
        while let Some(index) = waiting.pop() {
            let targets = self.functions[index]
                .refers
                .iter()
                .filter_map(|name| by_name.get(name.as_str()))
                .flatten();
            for target in targets {
                if reached.insert(*target) {
                    waiting.push(*target);
                }
            }
        }

        reached
    }

    /// The function that holds `line` of `file`: the innermost one, when a
    /// function is inside another.
    pub fn function_at(&self, file: &str, line: u32) -> Option<&Function> {
        self.functions
            .iter()
            .filter(|function| function.file == file && function.lines.holds(line))
            .max_by_key(|function| function.lines.first)
    }

    /// Whether the code from `from` to `to` is all inside a call that only
    /// reports to the oracle. A mutant that replaces a whole function body
    /// starts at such a call and is not inside it.
    pub fn in_probe(&self, file: &str, from: Position, to: Position) -> bool {
        self.probes
            .iter()
            .any(|probe| probe.file == file && probe.from <= from && to <= probe.to)
    }
}

fn collect_files(package: &Path, directory: &Path, files: &mut BTreeSet<String>) {
    let Ok(entries) = std::fs::read_dir(package.join(directory)) else {
        return;
    };

    for entry in entries.flatten() {
        let path = directory.join(entry.file_name());
        if entry.path().is_dir() {
            collect_files(package, &path, files);
        } else if path.extension().is_some_and(|extension| extension == "rs")
            && let Some(file) = path.to_str()
        {
            files.insert(file.to_string());
        }
    }
}

/// The module that a file is, from its path: `src/lib.rs` is `crate`, and
/// `src/memo/store.rs` is `crate::memo::store`.
fn module_of(file: &str) -> Vec<String> {
    let inner = file.strip_prefix("src/").unwrap_or(file);
    let inner = inner.strip_suffix(".rs").unwrap_or(inner);

    let mut module = vec!["crate".to_string()];
    for part in inner.split('/') {
        if !matches!(part, "lib" | "main" | "mod") {
            module.push(part.to_string());
        }
    }

    module
}

/// The `use` items of one module: the names they bring in, and the modules
/// they bring in whole.
#[derive(Default)]
struct Uses {
    names: BTreeMap<String, Vec<String>>,
    globs: Vec<Vec<String>>,
}

impl Uses {
    fn of(items: &[syn::Item]) -> Self {
        let mut uses = Self::default();
        for item in items {
            if let syn::Item::Use(item) = item {
                uses.add(&item.tree, Vec::new());
            }
        }

        uses
    }

    fn add(&mut self, tree: &syn::UseTree, mut prefix: Vec<String>) {
        match tree {
            syn::UseTree::Path(path) => {
                prefix.push(path.ident.to_string());
                self.add(&path.tree, prefix);
            }
            syn::UseTree::Name(name) => {
                let name = name.ident.to_string();
                if name != "self" {
                    prefix.push(name);
                }
                if let Some(last) = prefix.last().cloned() {
                    self.names.insert(last, prefix);
                }
            }
            syn::UseTree::Rename(rename) => {
                let name = rename.ident.to_string();
                if name != "self" {
                    prefix.push(name);
                }
                self.names.insert(rename.rename.to_string(), prefix);
            }
            syn::UseTree::Glob(_) => self.globs.push(prefix),
            syn::UseTree::Group(group) => {
                for tree in &group.items {
                    self.add(tree, prefix.clone());
                }
            }
        }
    }
}

/// `path` from the crate root, when it starts with `crate`, `self`, or
/// `super`. Another path stays as it is written.
fn from_root(path: &[String], module: &[String]) -> Vec<String> {
    match path.first().map(String::as_str) {
        Some("self") => [module, &path[1..]].concat(),
        Some("super") => {
            let mut base = module.to_vec();
            let mut rest = path;
            while rest.first().is_some_and(|part| part == "super") {
                base.pop();
                rest = &rest[1..];
            }

            [base.as_slice(), rest].concat()
        }
        _ => path.to_vec(),
    }
}

/// The function that the reader is in.
struct Open {
    index: usize,
}

struct Reader<'a> {
    file: &'a str,
    source: &'a mut Source,
    /// The module, from the crate root, with the inline modules.
    module: Vec<String>,
    /// The inline modules and the type, as an `owns` entry writes them.
    container: Vec<String>,
    /// The type of the `impl` or the trait that the reader is in.
    self_type: Option<String>,
    uses: Vec<Uses>,
    open: Vec<Open>,
}

impl<'a> Reader<'a> {
    fn new(file: &'a str, source: &'a mut Source) -> Self {
        Self {
            file,
            source,
            module: module_of(file),
            container: Vec::new(),
            self_type: None,
            uses: Vec::new(),
            open: Vec::new(),
        }
    }

    /// The names in the crate that `path` may be, seen from this place.
    fn candidates(&self, path: &[String]) -> Vec<String> {
        let Some(first) = path.first() else {
            return Vec::new();
        };
        let join = |parts: Vec<String>| parts.join("::");
        let in_module = |parts: &[String]| [self.module.as_slice(), parts].concat();

        match first.as_str() {
            "crate" | "self" | "super" => vec![join(from_root(path, &self.module))],
            "Self" => match &self.self_type {
                Some(self_type) => {
                    let mut name = in_module(std::slice::from_ref(self_type));
                    name.extend_from_slice(&path[1..]);

                    vec![join(name)]
                }
                None => Vec::new(),
            },
            _ => {
                let mut names = Vec::new();
                let uses = self.uses.last();
                if let Some(full) = uses.and_then(|uses| uses.names.get(first)) {
                    let used = [full.as_slice(), &path[1..]].concat();
                    names.push(join(from_root(&used, &self.module)));
                    names.push(join(in_module(&used)));
                }
                names.push(join(in_module(path)));
                names.push(join(path.to_vec()));
                for glob in uses.map(|uses| uses.globs.as_slice()).unwrap_or_default() {
                    let through = [glob.as_slice(), path].concat();
                    names.push(join(from_root(&through, &self.module)));
                }

                names
            }
        }
    }

    fn refer(&mut self, names: Vec<String>) {
        if let Some(open) = self.open.last() {
            self.source.functions[open.index].refers.extend(names);
        }
    }

    fn function(&mut self, name: &syn::Ident, span: proc_macro2::Span) -> Open {
        let name = name.to_string();
        let mut path = self.container.clone();
        path.push(name.clone());
        let mut full = self.module.clone();
        full.extend(self.self_type.clone());
        full.push(name);

        self.source.functions.push(Function {
            file: self.file.to_string(),
            path: path.join("::"),
            lines: Lines::of(span),
            name: full.join("::"),
            refers: Vec::new(),
        });

        Open {
            index: self.source.functions.len() - 1,
        }
    }

    /// Notes a `mutants::skip` among `attributes`, which hides `span`.
    fn skip(&mut self, attributes: &[syn::Attribute], span: proc_macro2::Span) {
        for attribute in attributes.iter().filter(|one| is_skip(one)) {
            self.note_skip(attribute, Lines::of(span));
        }
    }

    fn note_skip(&mut self, attribute: &syn::Attribute, hides: Lines) {
        let line = attribute.span().start().line as u32;
        let known = self
            .source
            .skips
            .iter()
            .any(|skip| skip.file == self.file && skip.line == line);
        if known {
            return;
        }

        self.source.skips.push(Skip {
            file: self.file.to_string(),
            line,
            hides,
        });
    }

    /// Reads what is inside a type: an `impl` block or a trait.
    fn within_type(&mut self, name: String, last: String, read: impl FnOnce(&mut Self)) {
        let outer = self.self_type.replace(last);
        self.container.push(name);

        read(self);

        self.container.pop();
        self.self_type = outer;
    }
}

/// Whether the attribute holds `mutants::skip`, as `#[mutants::skip]` and
/// `#[cfg_attr(test, mutants::skip)]` do.
fn is_skip(attribute: &syn::Attribute) -> bool {
    let text: String = attribute
        .meta
        .to_token_stream()
        .to_string()
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();

    text.contains("mutants::skip")
}

fn segments(path: &syn::Path) -> Vec<String> {
    path.segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect()
}

/// The path of a type without its generic parameters, and its last name.
fn type_names(self_type: &syn::Type) -> Option<(String, String)> {
    match self_type {
        syn::Type::Path(path) => {
            let names = segments(&path.path);
            let last = names.last()?.clone();

            Some((names.join("::"), last))
        }
        syn::Type::Reference(reference) => type_names(&reference.elem),
        syn::Type::Paren(paren) => type_names(&paren.elem),
        syn::Type::Group(group) => type_names(&group.elem),
        _ => None,
    }
}

impl<'ast> Visit<'ast> for Reader<'_> {
    fn visit_file(&mut self, file: &'ast syn::File) {
        if let Some(attribute) = file.attrs.iter().find(|one| is_skip(one)) {
            let whole = Lines {
                first: 1,
                last: u32::MAX,
            };
            self.note_skip(attribute, whole);
        }

        self.uses.push(Uses::of(&file.items));
        visit::visit_file(self, file);
        self.uses.pop();
    }

    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        self.skip(&item.attrs, item.span());
        let Some((_, items)) = &item.content else {
            return;
        };

        let name = item.ident.to_string();
        self.module.push(name.clone());
        self.container.push(name);
        self.uses.push(Uses::of(items));

        visit::visit_item_mod(self, item);

        self.uses.pop();
        self.container.pop();
        self.module.pop();
    }

    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        self.skip(&item.attrs, item.span());
        let Some((name, last)) = type_names(&item.self_ty) else {
            return visit::visit_item_impl(self, item);
        };

        self.within_type(name, last, |reader| visit::visit_item_impl(reader, item));
    }

    fn visit_item_trait(&mut self, item: &'ast syn::ItemTrait) {
        self.skip(&item.attrs, item.span());
        let name = item.ident.to_string();

        self.within_type(name.clone(), name, |reader| {
            visit::visit_item_trait(reader, item);
        });
    }

    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        self.skip(&item.attrs, item.span());
        let open = self.function(&item.sig.ident, item.span());

        self.open.push(open);
        visit::visit_item_fn(self, item);
        self.open.pop();
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        self.skip(&item.attrs, item.span());
        let open = self.function(&item.sig.ident, item.span());

        self.open.push(open);
        visit::visit_impl_item_fn(self, item);
        self.open.pop();
    }

    fn visit_trait_item_fn(&mut self, item: &'ast syn::TraitItemFn) {
        self.skip(&item.attrs, item.span());
        if item.default.is_none() {
            return;
        }
        let open = self.function(&item.sig.ident, item.span());

        self.open.push(open);
        visit::visit_trait_item_fn(self, item);
        self.open.pop();
    }

    /// An attribute inside a function hides the lines of what it is on. The
    /// reading keeps its own line: the function that holds the line answers.
    fn visit_attribute(&mut self, attribute: &'ast syn::Attribute) {
        if is_skip(attribute) && !self.open.is_empty() {
            self.note_skip(attribute, Lines::of(attribute.span()));
        }
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let syn::Expr::Path(function) = &*call.func {
            let names = self.candidates(&segments(&function.path));
            if names
                .iter()
                .any(|name| PROBE_CALLS.contains(&name.as_str()))
            {
                self.source.probes.push(Probe {
                    file: self.file.to_string(),
                    from: Position::of(call.span().start()),
                    to: Position::of(call.span().end()),
                });
            }
        }

        visit::visit_expr_call(self, call);
    }

    fn visit_expr_path(&mut self, path: &'ast syn::ExprPath) {
        let names = self.candidates(&segments(&path.path));
        self.refer(names);

        visit::visit_expr_path(self, path);
    }

    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        let on_self =
            matches!(&*call.receiver, syn::Expr::Path(receiver) if receiver.path.is_ident("self"));
        if on_self && let Some(self_type) = self.self_type.clone() {
            let mut name = self.module.clone();
            name.push(self_type);
            name.push(call.method.to_string());
            self.refer(vec![name.join("::")]);
        }

        visit::visit_expr_method_call(self, call);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(files: &[(&str, &str)]) -> Source {
        let mut source = Source::default();
        for (file, text) in files {
            let parsed = syn::parse_file(text).expect("the sample is Rust");
            Reader::new(file, &mut source).visit_file(&parsed);
        }

        source
    }

    fn index(source: &Source, file: &str, path: &str) -> usize {
        source
            .functions
            .iter()
            .position(|function| function.file == file && function.path == path)
            .unwrap_or_else(|| panic!("no function {file}#{path}"))
    }

    fn reached(source: &Source, file: &str, path: &str) -> Vec<String> {
        let seeds = BTreeSet::from([index(source, file, path)]);

        source
            .reached(&seeds)
            .into_iter()
            .map(|index| {
                let function = &source.functions[index];
                format!("{}#{}", function.file, function.path)
            })
            .collect()
    }

    #[test]
    fn a_file_is_the_module_that_its_path_names() {
        assert_eq!(module_of("src/lib.rs"), ["crate"]);
        assert_eq!(module_of("src/main.rs"), ["crate"]);
        assert_eq!(module_of("src/memo.rs"), ["crate", "memo"]);
        assert_eq!(module_of("src/memo/mod.rs"), ["crate", "memo"]);
        assert_eq!(module_of("src/memo/store.rs"), ["crate", "memo", "store"]);
    }

    #[test]
    fn a_function_reaches_what_it_names_in_its_file() {
        let source = read(&[(
            "src/cart.rs",
            "
            pub struct Cart;
            impl Cart {
                pub fn total(&self) -> u64 { tax(self.subtotal()) + Self::fee() }
                fn subtotal(&self) -> u64 { 1 }
                fn fee() -> u64 { 2 }
                fn unused(&self) -> u64 { 3 }
            }
            fn tax(amount: u64) -> u64 { round(amount) }
            fn round(amount: u64) -> u64 { amount }
            fn alone() {}
            ",
        )]);

        assert_eq!(
            reached(&source, "src/cart.rs", "Cart::total"),
            [
                "src/cart.rs#Cart::total",
                "src/cart.rs#Cart::subtotal",
                "src/cart.rs#Cart::fee",
                "src/cart.rs#tax",
                "src/cart.rs#round",
            ]
        );
    }

    #[test]
    fn a_function_reaches_another_file_through_a_path_or_a_use() {
        let source = read(&[
            (
                "src/cart.rs",
                "
                use crate::money::{Money, round as nearest};
                use super::tax::*;
                pub fn total() -> u64 { nearest(Money::new().cents()) + rate() + crate::fees::flat() }
                pub fn by_value() -> Vec<u64> { vec![1].into_iter().map(nearest).collect() }
                ",
            ),
            (
                "src/money.rs",
                "
                pub struct Money;
                impl Money {
                    pub fn new() -> Self { Money }
                    pub fn cents(&self) -> u64 { 0 }
                }
                pub fn round(amount: u64) -> u64 { amount }
                ",
            ),
            ("src/tax.rs", "pub fn rate() -> u64 { 0 }"),
            ("src/fees.rs", "pub fn flat() -> u64 { 0 }\npub fn other() -> u64 { 0 }"),
        ]);

        // `cents` is a method call on a value, which needs a type to follow.
        assert_eq!(
            reached(&source, "src/cart.rs", "total"),
            [
                "src/cart.rs#total",
                "src/money.rs#Money::new",
                "src/money.rs#round",
                "src/tax.rs#rate",
                "src/fees.rs#flat",
            ]
        );
        assert_eq!(
            reached(&source, "src/cart.rs", "by_value"),
            ["src/cart.rs#by_value", "src/money.rs#round"]
        );
    }

    #[test]
    fn an_inline_module_and_a_trait_name_their_functions() {
        let source = read(&[(
            "src/lib.rs",
            "
            mod inner {
                pub fn helper() -> u64 { super::base() }
            }
            fn base() -> u64 { 0 }
            pub trait Shape {
                fn area(&self) -> u64 { self.side() * self.side() }
                fn side(&self) -> u64;
            }
            pub fn start() -> u64 { inner::helper() }
            ",
        )]);

        assert_eq!(
            reached(&source, "src/lib.rs", "start"),
            [
                "src/lib.rs#inner::helper",
                "src/lib.rs#base",
                "src/lib.rs#start"
            ]
        );
        // A trait method without a body is not a function with mutants.
        assert!(
            source
                .functions
                .iter()
                .all(|function| function.path != "Shape::side")
        );
        index(&source, "src/lib.rs", "Shape::area");
    }

    #[test]
    fn a_probe_call_is_found_through_its_import() {
        let text = "\
use orckales_core::{probe, work};

pub fn push(len: usize, cap: usize) {
    probe(\"full\", len == cap);
    work::add(len as u64 * 2);
    orckales_core::work::tick();
    other::probe(len == cap);
}
";
        let source = read(&[("src/lib.rs", text)]);
        // A place of one character, as the span of an operator is.
        let at = |line, column| {
            let from = Position { line, column };
            let to = Position {
                line,
                column: column + 1,
            };

            source.in_probe("src/lib.rs", from, to)
        };

        // `len == cap` in the probe call, and `*` in the work count.
        assert!(at(4, 23));
        assert!(at(5, 27));
        assert!(at(6, 5));
        // A function of another module with the same name is production.
        assert!(!at(7, 22));
        assert!(!at(3, 1));
        // The body of `push` starts at the probe call and ends after it.
        let body = (
            Position { line: 4, column: 5 },
            Position {
                line: 7,
                column: 30,
            },
        );
        assert!(!source.in_probe("src/lib.rs", body.0, body.1));
    }

    #[test]
    fn a_skip_attribute_hides_what_it_is_on() {
        let text = "\
#[mutants::skip]
fn hidden() -> u64 { 1 }

#[cfg_attr(test, mutants::skip)]
impl Memo {
    fn get(&self) -> u64 { 2 }
}

fn open() -> u64 {
    #[mutants::skip]
    let value = 3;
    value
}
";
        let source = read(&[("src/lib.rs", text)]);
        let skips: Vec<(u32, u32, u32)> = source
            .skips
            .iter()
            .map(|skip| (skip.line, skip.hides.first, skip.hides.last))
            .collect();

        assert_eq!(skips, [(1, 1, 2), (4, 4, 7), (10, 10, 10)]);
    }
}

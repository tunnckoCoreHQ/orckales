use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use quote::ToTokens;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

const PROBE_CALLS: [&str; 3] = [
    "orckales_core::probe",
    "orckales_core::work::add",
    "orckales_core::work::tick",
];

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

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Position {
    pub line: u32,
    pub column: u32,
}

impl Position {
    pub fn counted_from_one(line: u32, column: u32) -> Self {
        Self { line, column }
    }

    fn of(place: proc_macro2::LineColumn) -> Self {
        let column_counted_from_zero = place.column as u32;

        Self::counted_from_one(place.line as u32, column_counted_from_zero + 1)
    }
}

#[derive(Debug)]
pub struct Function {
    pub file: String,
    pub path: String,
    pub lines: Lines,
    name: String,
    refers: Vec<Reference>,
    /// For a function of an impl of a generic trait, such as `From<Error>`,
    /// the names that the first type argument of the trait can have.
    trait_argument: Vec<String>,
}

/// A reference from a function to the functions that `names` can name. A
/// qualified call `<Type as Trait<Argument>>::method` also gives the names
/// that `Argument` can have.
#[derive(Debug)]
struct Reference {
    names: Vec<String>,
    argument: Vec<String>,
}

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

/// The condition of a `cfg` attribute, as far as the features of the
/// package decide it.
#[derive(Debug)]
enum Cfg {
    Feature(String),
    /// A condition that the features do not decide, such as `unix`.
    Other,
    Not(Box<Cfg>),
    All(Vec<Cfg>),
    Any(Vec<Cfg>),
}

impl Cfg {
    fn of(attribute: &syn::Attribute) -> Option<Self> {
        if !attribute.path().is_ident("cfg") {
            return None;
        }

        let condition = attribute
            .parse_args::<syn::Meta>()
            .map_or(Cfg::Other, |meta| Cfg::of_meta(&meta));

        Some(condition)
    }

    fn of_meta(meta: &syn::Meta) -> Self {
        match meta {
            syn::Meta::NameValue(pair) if pair.path.is_ident("feature") => match &pair.value {
                syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(name),
                    ..
                }) => Cfg::Feature(name.value()),
                _ => Cfg::Other,
            },
            syn::Meta::List(list) => {
                let parser = Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated;
                let Ok(inner) = list.parse_args_with(parser) else {
                    return Cfg::Other;
                };
                let mut inner: Vec<Cfg> = inner.iter().map(Cfg::of_meta).collect();

                if list.path.is_ident("all") {
                    Cfg::All(inner)
                } else if list.path.is_ident("any") {
                    Cfg::Any(inner)
                } else if list.path.is_ident("not") && inner.len() == 1 {
                    Cfg::Not(Box::new(inner.remove(0)))
                } else {
                    Cfg::Other
                }
            }
            _ => Cfg::Other,
        }
    }

    /// Whether the condition holds in a build with `features`, or `None`
    /// when the features do not decide it.
    fn holds(&self, features: &BTreeSet<String>) -> Option<bool> {
        match self {
            Cfg::Feature(name) => Some(features.contains(name)),
            Cfg::Other => None,
            Cfg::Not(inner) => inner.holds(features).map(|holds| !holds),
            Cfg::All(conditions) => {
                let held: Vec<Option<bool>> = conditions
                    .iter()
                    .map(|condition| condition.holds(features))
                    .collect();
                if held.contains(&Some(false)) {
                    Some(false)
                } else if held.contains(&None) {
                    None
                } else {
                    Some(true)
                }
            }
            Cfg::Any(conditions) => {
                let held: Vec<Option<bool>> = conditions
                    .iter()
                    .map(|condition| condition.holds(features))
                    .collect();
                if held.contains(&Some(true)) {
                    Some(true)
                } else if held.contains(&None) {
                    None
                } else {
                    Some(false)
                }
            }
        }
    }
}

/// The lines of `file` that a `cfg` attribute with `cfg` is on.
#[derive(Debug)]
struct Gate {
    file: String,
    lines: Lines,
    cfg: Cfg,
}

#[derive(Debug, Default)]
pub struct Source {
    pub functions: Vec<Function>,
    pub skips: Vec<Skip>,
    pub unread: Vec<(String, String)>,
    probes: Vec<Probe>,
    gates: Vec<Gate>,
}

impl Source {
    pub fn read(package: &Path, more: &BTreeSet<&str>) -> Self {
        let mut files: BTreeSet<String> = more.iter().map(|file| file.to_string()).collect();
        collect_files(package, Path::new("src"), &mut files);

        Self::of(files.into_iter().filter_map(|file| {
            let text = std::fs::read_to_string(package.join(&file)).ok()?;

            Some((file, text))
        }))
    }

    pub fn of(texts: impl IntoIterator<Item = (String, String)>) -> Self {
        let mut source = Self::default();
        for (file, text) in texts {
            match syn::parse_file(&text) {
                Ok(parsed) => Reader::new(&file, &mut source).visit_file(&parsed),
                Err(error) => source.unread.push((file, error.to_string())),
            }
        }

        source
    }

    pub fn reached(&self, seeds: &BTreeSet<usize>) -> BTreeSet<usize> {
        let mut by_name: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for (index, function) in self.functions.iter().enumerate() {
            by_name.entry(&function.name).or_default().push(index);
        }

        let mut reached = seeds.clone();
        let mut waiting: Vec<usize> = seeds.iter().copied().collect();
        while let Some(index) = waiting.pop() {
            for reference in &self.functions[index].refers {
                for target in self.targets(reference, &by_name) {
                    if reached.insert(target) {
                        waiting.push(target);
                    }
                }
            }
        }

        reached
    }

    /// The functions that `reference` names. A qualified call goes only to
    /// the impls of the trait argument that it names, when the source has
    /// such an impl.
    fn targets(&self, reference: &Reference, by_name: &BTreeMap<&str, Vec<usize>>) -> Vec<usize> {
        let named: Vec<usize> = reference
            .names
            .iter()
            .filter_map(|name| by_name.get(name.as_str()))
            .flatten()
            .copied()
            .collect();
        let of_the_argument: Vec<usize> = named
            .iter()
            .copied()
            .filter(|target| {
                self.functions[*target]
                    .trait_argument
                    .iter()
                    .any(|name| reference.argument.contains(name))
            })
            .collect();

        if of_the_argument.is_empty() {
            named
        } else {
            of_the_argument
        }
    }

    /// Whether a `cfg` attribute takes `line` of `file` out of a build with
    /// `features`: the attribute is on that line, and the features make its
    /// condition false.
    pub fn not_built(&self, file: &str, line: u32, features: &BTreeSet<String>) -> bool {
        self.gates.iter().any(|gate| {
            gate.file == file && gate.lines.holds(line) && gate.cfg.holds(features) == Some(false)
        })
    }

    /// The function that holds `line` of `file`: the innermost one, when a
    /// function is inside another.
    pub fn function_at(&self, file: &str, line: u32) -> Option<&Function> {
        self.functions
            .iter()
            .filter(|function| function.file == file && function.lines.holds(line))
            .max_by_key(|function| function.lines.first)
    }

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

struct Open {
    index: usize,
}

struct Reader<'a> {
    file: &'a str,
    source: &'a mut Source,
    module: Vec<String>,
    container: Vec<String>,
    self_type: Option<String>,
    trait_argument: Vec<String>,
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
            trait_argument: Vec::new(),
            uses: Vec::new(),
            open: Vec::new(),
        }
    }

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

    /// The names that the type `of` can have, when it is a path.
    fn type_candidates(&self, of: &syn::Type) -> Vec<String> {
        type_path(of)
            .map(|path| self.candidates(&segments(path)))
            .unwrap_or_default()
    }

    /// The reference of a qualified path `<Type as Trait<Argument>>::method`:
    /// the `method` of `Type`, of `Trait`, and the names of `Argument`.
    fn qualified(&self, qself: &syn::QSelf, path: &syn::Path) -> Reference {
        let mut names = self.candidates(&segments(path));
        if let (Some(of_type), Some(method)) = (type_path(&qself.ty), path.segments.last()) {
            let mut call = segments(of_type);
            call.push(method.ident.to_string());
            names.extend(self.candidates(&call));
        }
        let argument = qself
            .position
            .checked_sub(1)
            .and_then(|last_of_the_trait| path.segments.iter().nth(last_of_the_trait))
            .and_then(first_type_argument)
            .map(|argument| self.type_candidates(argument))
            .unwrap_or_default();

        Reference { names, argument }
    }

    fn refer(&mut self, reference: Reference) {
        if let Some(open) = self.open.last() {
            self.source.functions[open.index].refers.push(reference);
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
            trait_argument: self.trait_argument.clone(),
        });

        Open {
            index: self.source.functions.len() - 1,
        }
    }

    /// Notes the `mutants::skip` and the `cfg` attributes of the item at
    /// `span`.
    fn attributes(&mut self, attributes: &[syn::Attribute], span: proc_macro2::Span) {
        let lines = Lines::of(span);
        for attribute in attributes {
            if is_skip(attribute) {
                self.note_skip(attribute, lines);
            }
            if let Some(cfg) = Cfg::of(attribute) {
                self.gate(cfg, lines);
            }
        }
    }

    fn gate(&mut self, cfg: Cfg, lines: Lines) {
        self.source.gates.push(Gate {
            file: self.file.to_string(),
            lines,
            cfg,
        });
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

    fn within_type(&mut self, name: String, last: String, read: impl FnOnce(&mut Self)) {
        let outer = self.self_type.replace(last);
        self.container.push(name);

        read(self);

        self.container.pop();
        self.self_type = outer;
    }
}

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

fn type_path(of: &syn::Type) -> Option<&syn::Path> {
    match of {
        syn::Type::Path(path) => Some(&path.path),
        syn::Type::Reference(reference) => type_path(&reference.elem),
        syn::Type::Paren(paren) => type_path(&paren.elem),
        syn::Type::Group(group) => type_path(&group.elem),
        _ => None,
    }
}

fn type_names(self_type: &syn::Type) -> Option<(String, String)> {
    let names = segments(type_path(self_type)?);
    let last = names.last()?.clone();

    Some((names.join("::"), last))
}

/// The first type argument of `segment`: `Error` in `From<Error>`.
fn first_type_argument(segment: &syn::PathSegment) -> Option<&syn::Type> {
    let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments else {
        return None;
    };

    arguments.args.iter().find_map(|argument| match argument {
        syn::GenericArgument::Type(of) => Some(of),
        _ => None,
    })
}

impl<'ast> Visit<'ast> for Reader<'_> {
    fn visit_file(&mut self, file: &'ast syn::File) {
        let whole = Lines {
            first: 1,
            last: u32::MAX,
        };
        if let Some(attribute) = file.attrs.iter().find(|one| is_skip(one)) {
            self.note_skip(attribute, whole);
        }
        for cfg in file.attrs.iter().filter_map(Cfg::of) {
            self.gate(cfg, whole);
        }

        self.uses.push(Uses::of(&file.items));
        visit::visit_file(self, file);
        self.uses.pop();
    }

    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        self.attributes(&item.attrs, item.span());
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
        self.attributes(&item.attrs, item.span());
        let Some((name, last)) = type_names(&item.self_ty) else {
            return visit::visit_item_impl(self, item);
        };
        let trait_argument = item
            .trait_
            .as_ref()
            .and_then(|(_, implemented, _)| implemented.segments.last())
            .and_then(first_type_argument)
            .map(|argument| self.type_candidates(argument))
            .unwrap_or_default();

        let outer = std::mem::replace(&mut self.trait_argument, trait_argument);
        self.within_type(name, last, |reader| visit::visit_item_impl(reader, item));
        self.trait_argument = outer;
    }

    fn visit_item_trait(&mut self, item: &'ast syn::ItemTrait) {
        self.attributes(&item.attrs, item.span());
        let name = item.ident.to_string();

        self.within_type(name.clone(), name, |reader| {
            visit::visit_item_trait(reader, item);
        });
    }

    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        self.attributes(&item.attrs, item.span());
        let open = self.function(&item.sig.ident, item.span());

        self.open.push(open);
        visit::visit_item_fn(self, item);
        self.open.pop();
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        self.attributes(&item.attrs, item.span());
        let open = self.function(&item.sig.ident, item.span());

        self.open.push(open);
        visit::visit_impl_item_fn(self, item);
        self.open.pop();
    }

    fn visit_trait_item_fn(&mut self, item: &'ast syn::TraitItemFn) {
        self.attributes(&item.attrs, item.span());
        if item.default.is_none() {
            return;
        }
        let open = self.function(&item.sig.ident, item.span());

        self.open.push(open);
        visit::visit_trait_item_fn(self, item);
        self.open.pop();
    }

    fn visit_attribute(&mut self, attribute: &'ast syn::Attribute) {
        let inside_a_function = !self.open.is_empty();
        if is_skip(attribute) && inside_a_function {
            let its_own_lines = Lines::of(attribute.span());
            self.note_skip(attribute, its_own_lines);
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
        let reference = match &path.qself {
            Some(qself) => self.qualified(qself, &path.path),
            None => Reference {
                names: self.candidates(&segments(&path.path)),
                argument: Vec::new(),
            },
        };
        self.refer(reference);

        visit::visit_expr_path(self, path);
    }

    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        let on_self =
            matches!(&*call.receiver, syn::Expr::Path(receiver) if receiver.path.is_ident("self"));
        if on_self && let Some(self_type) = self.self_type.clone() {
            let mut name = self.module.clone();
            name.push(self_type);
            name.push(call.method.to_string());
            self.refer(Reference {
                names: vec![name.join("::")],
                argument: Vec::new(),
            });
        }

        visit::visit_expr_method_call(self, call);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(files: &[(&str, &str)]) -> Source {
        let source = Source::of(
            files
                .iter()
                .map(|(file, text)| (file.to_string(), text.to_string())),
        );
        assert_eq!(source.unread, [], "the sample is Rust");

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
        let at = |line, column| {
            let from = Position { line, column };
            let to = Position {
                line,
                column: column + 1,
            };

            source.in_probe("src/lib.rs", from, to)
        };

        assert!(at(4, 23));
        assert!(at(5, 27));
        assert!(at(6, 5));
        assert!(!at(7, 22));
        assert!(!at(3, 1));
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

    #[test]
    fn a_cfg_attribute_takes_its_code_out_of_a_build_whose_features_make_it_false() {
        let text = "\
#[cfg(feature = \"passkey\")]
fn with_passkeys() -> u64 { 1 }

#[cfg(not(feature = \"passkey\"))]
fn no_passkeys() -> u64 { 2 }

#[cfg(all(feature = \"s3\", unix))]
fn s3_on_unix() -> u64 { 3 }

#[cfg(any(feature = \"s3\", windows))]
fn s3_or_windows() -> u64 { 4 }

#[cfg(unix)]
fn on_unix() -> u64 { 5 }

#[cfg(feature = \"passkey\")]
impl Vault {
    fn open(&self) -> u64 { 6 }
}
";
        let gated_file = "#![cfg(feature = \"passkey\")]\nfn seal() -> u64 { 7 }\n";
        let source = read(&[("src/lib.rs", text), ("src/passkey.rs", gated_file)]);
        let not_built = |features: &[&str]| {
            let features: BTreeSet<String> = features.iter().map(|one| one.to_string()).collect();
            let lines = [2, 5, 8, 11, 14, 18];
            let mut out: Vec<u32> = lines
                .into_iter()
                .filter(|line| source.not_built("src/lib.rs", *line, &features))
                .collect();
            if source.not_built("src/passkey.rs", 2, &features) {
                out.push(0);
            }

            out
        };

        assert_eq!(not_built(&[]), [2, 8, 18, 0]);
        assert_eq!(not_built(&["passkey", "s3"]), [5]);
        assert_eq!(not_built(&["passkey"]), [5, 8]);
    }

    #[test]
    fn a_qualified_call_reaches_only_the_impl_of_the_trait_argument_it_names() {
        let text = "\
use crate::Error;
use kessl_core::vault::Error as VaultError;
pub struct ApiError;
impl From<Error> for ApiError {
    fn from(_: Error) -> Self { ApiError }
}
impl From<kessl_core::vault::Error> for ApiError {
    fn from(_: kessl_core::vault::Error) -> Self { ApiError }
}
pub fn pair(error: VaultError) -> ApiError { <ApiError as From<VaultError>>::from(error) }
pub fn any(error: VaultError) -> ApiError { ApiError::from(error) }
pub fn other(error: std::io::Error) -> ApiError { <ApiError as From<std::io::Error>>::from(error) }
";
        let source = read(&[("src/api.rs", text)]);
        let reached_lines = |path: &str| -> Vec<u32> {
            let seeds = BTreeSet::from([index(&source, "src/api.rs", path)]);
            let mut lines: Vec<u32> = source
                .reached(&seeds)
                .into_iter()
                .map(|index| source.functions[index].lines.first)
                .collect();
            lines.sort();

            lines
        };

        assert_eq!(reached_lines("pair"), [8, 10]);
        assert_eq!(reached_lines("any"), [5, 8, 11]);
        // No impl has the argument that the call names, so it reaches every
        // `from`, as an unqualified call does.
        assert_eq!(reached_lines("other"), [5, 8, 12]);
    }
}

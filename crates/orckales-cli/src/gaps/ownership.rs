use std::collections::{BTreeMap, BTreeSet};

use orckales_core::evidence::{self, PropertyRecord};

use super::protocol::Stop;
use super::source::{Function, Skip, Source};
use super::workspace::Workspace;

#[derive(Debug)]
pub struct Entry<'a> {
    pub property: &'a str,
    pub file: String,
    pub path: Option<&'a str>,
}

impl Entry<'_> {
    fn names(&self, file: &str, function: Option<&str>) -> bool {
        self.file == file
            && match (self.path, function) {
                (None, _) => true,
                (Some(path), Some(function)) => within(path, function),
                (Some(_), None) => false,
            }
    }
}

pub struct Place<'a> {
    pub file: &'a str,
    pub line: u32,
    pub function: Option<&'a str>,
}

pub struct Hidden<'a> {
    pub owners: BTreeSet<&'a str>,
    pub function: Option<&'a str>,
}

pub struct Ownership<'a> {
    entries: &'a [Entry<'a>],
    source: &'a Source,
    reached: BTreeMap<&'a str, BTreeSet<usize>>,
}

pub fn entries<'a>(
    properties: &'a [PropertyRecord],
    workspace: &Workspace,
) -> Result<Vec<Entry<'a>>, Stop> {
    let mut entries = Vec::new();
    for property in properties {
        for written in &property.owns {
            let (file, path) = evidence::owns_entry(written);
            let named_by = format_args!("property \"{}\" owns", property.id);

            entries.push(Entry {
                property: &property.id,
                file: workspace.require_file(file, named_by)?,
                path,
            });
        }
    }

    Ok(entries)
}

impl<'a> Ownership<'a> {
    pub fn new(entries: &'a [Entry<'a>], source: &'a Source) -> Self {
        let mut named: BTreeMap<&str, BTreeSet<usize>> = BTreeMap::new();
        for entry in entries {
            let functions = source
                .functions
                .iter()
                .enumerate()
                .filter(|(_, function)| entry.names(&function.file, Some(&function.path)))
                .map(|(index, _)| index);
            named.entry(entry.property).or_default().extend(functions);
        }

        Self {
            entries,
            source,
            reached: named
                .into_iter()
                .map(|(property, named)| (property, source.reached(&named)))
                .collect(),
        }
    }

    pub fn owners(&self, place: &Place<'_>) -> BTreeSet<&'a str> {
        let by_entry = self
            .entries
            .iter()
            .filter(|entry| entry.names(place.file, place.function))
            .map(|entry| entry.property);
        let by_call = self
            .reached
            .iter()
            .filter(|(_, functions)| {
                self.functions(functions)
                    .any(|function| function.file == place.file && function.lines.holds(place.line))
            })
            .map(|(property, _)| *property);

        by_entry.chain(by_call).collect()
    }

    pub fn files(&self) -> BTreeSet<&'a str> {
        let reached = self
            .reached
            .values()
            .flat_map(|functions| self.functions(functions))
            .map(|function| function.file.as_str());

        self.entries
            .iter()
            .map(|entry| entry.file.as_str())
            .chain(reached)
            .collect()
    }

    pub fn hidden_by(&self, skip: &Skip) -> Option<Hidden<'a>> {
        let hidden: Vec<&'a Function> = self
            .source
            .functions
            .iter()
            .filter(|function| function.file == skip.file && function.lines.overlaps(skip.hides))
            .collect();
        let owners: BTreeSet<&str> = hidden
            .iter()
            .flat_map(|function| {
                self.owners(&Place {
                    file: &function.file,
                    line: function.lines.first,
                    function: Some(&function.path),
                })
            })
            .collect();
        if owners.is_empty() {
            return None;
        }

        let function = match hidden.as_slice() {
            [function] => Some(function.path.as_str()),
            _ => None,
        };

        Some(Hidden { owners, function })
    }

    pub fn paths_that_name_none_of(
        &self,
        places: &[Place<'_>],
        files: &BTreeSet<String>,
    ) -> Vec<&'a Entry<'a>> {
        self.entries
            .iter()
            .filter(|entry| entry.path.is_some() && files.contains(&entry.file))
            .filter(|entry| {
                !places
                    .iter()
                    .any(|place| entry.names(place.file, place.function))
            })
            .collect()
    }

    fn functions<'s>(
        &'s self,
        indexes: &'s BTreeSet<usize>,
    ) -> impl Iterator<Item = &'a Function> + 's {
        indexes.iter().map(|index| &self.source.functions[*index])
    }
}

fn within(path: &str, function: &str) -> bool {
    let path: Vec<&str> = path.split("::").collect();
    let function: Vec<&str> = function.split("::").collect();

    function
        .windows(path.len())
        .any(|window| window == path.as_slice())
}

#[cfg(test)]
mod tests {
    use super::super::workspace::tests::this_package;
    use super::*;

    const CART: &str = "\
pub fn total(prices: &[u64]) -> u64 {
    round(subtotal(prices))
}

fn subtotal(prices: &[u64]) -> u64 {
    prices.iter().sum()
}

#[mutants::skip]
fn tax(amount: u64) -> u64 {
    amount / 10
}

pub struct Cart;

impl Cart {
    pub fn count(&self) -> usize {
        0
    }
}
";
    const MONEY: &str = "\
pub fn round(amount: u64) -> u64 {
    amount - amount % 5
}

pub fn double(amount: u64) -> u64 {
    amount * 2
}
";

    fn source() -> Source {
        Source::of([
            (
                "src/cart.rs".to_string(),
                format!("use crate::money::round;\n{CART}"),
            ),
            ("src/money.rs".to_string(), MONEY.to_string()),
        ])
    }

    fn entry<'a>(property: &'a str, file: &str, path: Option<&'a str>) -> Entry<'a> {
        Entry {
            property,
            file: file.to_string(),
            path,
        }
    }

    fn owners(ownership: &Ownership<'_>, file: &str, line: u32, function: &str) -> Vec<String> {
        ownership
            .owners(&Place {
                file,
                line,
                function: Some(function),
            })
            .into_iter()
            .map(str::to_string)
            .collect()
    }

    fn names(path: &str, function: &str) -> bool {
        let source = source();
        let entries = [entry("named", "src/cart.rs", Some(path))];
        let ownership = Ownership::new(&entries, &source);

        !owners(&ownership, "src/cart.rs", 1, function).is_empty()
    }

    fn property(id: &str, owns: &[&str]) -> PropertyRecord {
        PropertyRecord {
            protocol: evidence::PROTOCOL,
            id: id.to_string(),
            package: "orckales-cli".to_string(),
            test: id.to_string(),
            file: "tests/oracle.rs".to_string(),
            statement: String::new(),
            authority: String::new(),
            limits: String::new(),
            owns: owns.iter().map(|entry| entry.to_string()).collect(),
            work: None,
            states: Vec::new(),
            measured: Vec::new(),
        }
    }

    #[test]
    fn an_owns_path_matches_whole_segments_in_order() {
        assert!(names("Memo", "Memo::get"));
        assert!(names("get", "Memo::get"));
        assert!(names("Memo::get", "Memo::get"));
        assert!(names("cache::Memo", "cache::Memo::get"));

        assert!(!names("Mem", "Memo::get"));
        assert!(!names("get::Memo", "Memo::get"));
        assert!(!names("Memo::forget", "Memo::get"));
    }

    #[test]
    fn an_owns_entry_names_a_file_of_the_package_however_its_path_is_written() {
        let workspace = this_package();
        let properties = [property(
            "main",
            &["./src/main.rs#run", "src/gaps/../main.rs"],
        )];

        let entries = entries(&properties, &workspace).unwrap_or_else(|_| panic!("refused"));

        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].file, "src/main.rs");
        assert_eq!(entries[0].path, Some("run"));
        assert_eq!(entries[1].file, "src/main.rs");
        assert_eq!(entries[1].path, None);
    }

    #[test]
    fn an_owns_entry_that_names_no_file_of_the_package_is_refused() {
        let workspace = this_package();
        let properties = [property("lost", &["src/nothing.rs#run"])];

        assert!(entries(&properties, &workspace).is_err());
    }

    #[test]
    fn a_property_answers_for_the_function_it_names_and_for_what_that_calls() {
        let source = source();
        let entries = [entry("cart-total", "src/cart.rs", Some("total"))];
        let ownership = Ownership::new(&entries, &source);

        assert_eq!(
            owners(&ownership, "src/cart.rs", 3, "total"),
            ["cart-total"]
        );
        assert_eq!(
            owners(&ownership, "src/cart.rs", 7, "subtotal"),
            ["cart-total"]
        );
        assert_eq!(
            owners(&ownership, "src/money.rs", 2, "round"),
            ["cart-total"]
        );

        assert!(owners(&ownership, "src/cart.rs", 12, "tax").is_empty());
        assert!(owners(&ownership, "src/money.rs", 6, "double").is_empty());
        assert_eq!(
            ownership.files(),
            BTreeSet::from(["src/cart.rs", "src/money.rs"])
        );
    }

    #[test]
    fn an_entry_without_a_path_owns_its_whole_file_and_a_type_owns_its_methods() {
        let source = source();
        let whole = [entry("cart", "src/cart.rs", None)];
        let of_type = [entry("cart-count", "src/cart.rs", Some("Cart"))];

        let ownership = Ownership::new(&whole, &source);
        assert_eq!(owners(&ownership, "src/cart.rs", 12, "tax"), ["cart"]);
        assert_eq!(
            ownership
                .owners(&Place {
                    file: "src/cart.rs",
                    line: 15,
                    function: None,
                })
                .len(),
            1
        );

        let ownership = Ownership::new(&of_type, &source);
        assert_eq!(
            owners(&ownership, "src/cart.rs", 19, "Cart::count"),
            ["cart-count"]
        );
        assert!(owners(&ownership, "src/cart.rs", 3, "total").is_empty());
    }

    #[test]
    fn two_properties_answer_for_code_that_both_reach() {
        let source = source();
        let entries = [
            entry("cart-total", "src/cart.rs", Some("total")),
            entry("money", "src/money.rs", None),
        ];
        let ownership = Ownership::new(&entries, &source);

        assert_eq!(
            owners(&ownership, "src/money.rs", 2, "round"),
            ["cart-total", "money"]
        );
        assert_eq!(owners(&ownership, "src/money.rs", 6, "double"), ["money"]);
    }

    #[test]
    fn a_skip_attribute_on_owned_code_is_named_with_its_owners() {
        let source = source();
        let reaches_no_tax = [entry("cart-total", "src/cart.rs", Some("total"))];
        let whole = [entry("cart", "src/cart.rs", None)];
        let skip = &source.skips[0];

        assert!(
            Ownership::new(&reaches_no_tax, &source)
                .hidden_by(skip)
                .is_none()
        );

        let hidden = Ownership::new(&whole, &source)
            .hidden_by(skip)
            .expect("the file is owned");
        assert_eq!(hidden.owners, BTreeSet::from(["cart"]));
        assert_eq!(hidden.function, Some("tax"));
    }

    #[test]
    fn a_path_that_names_no_mutant_is_found() {
        let source = source();
        let entries = [
            entry("cart-total", "src/cart.rs", Some("total")),
            entry("typo", "src/cart.rs", Some("totl")),
            entry("elsewhere", "src/money.rs", Some("nothing")),
            entry("cart", "src/cart.rs", None),
        ];
        let ownership = Ownership::new(&entries, &source);
        let places = [Place {
            file: "src/cart.rs",
            line: 3,
            function: Some("total"),
        }];
        let checked = BTreeSet::from(["src/cart.rs".to_string()]);

        let idle: Vec<&str> = ownership
            .paths_that_name_none_of(&places, &checked)
            .into_iter()
            .map(|entry| entry.property)
            .collect();

        assert_eq!(idle, ["typo"]);
    }
}

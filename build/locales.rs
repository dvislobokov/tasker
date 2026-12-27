//! Generate typed accessors. A missing key, invalid format, or changed argument
//! list is a build error, even when the host only speaks one language.
use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::path::PathBuf;

const LANGUAGES: [&str; 5] = ["en", "ru", "es", "it", "ja"];
type Messages = BTreeMap<String, String>;

fn read(code: &str) -> Messages {
    let path = format!("locales/{code}.json");
    let source = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&source).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn parameters(value: &str) -> Vec<usize> {
    let mut slots: Vec<_> = value
        .split('{')
        .skip(1)
        .map(|s| {
            s.split_once('}')
                .and_then(|(n, _)| n.parse().ok())
                .unwrap_or_else(|| panic!("Invalid placeholder in {value}"))
        })
        .collect();
    slots.sort_unstable();
    slots
}

pub fn generate() {
    println!("cargo:rerun-if-changed=locales");
    println!("cargo:rerun-if-changed=build/locales.rs");
    let translations = LANGUAGES.map(read);
    let english = &translations[0];
    for (code, messages) in LANGUAGES.iter().zip(&translations) {
        assert!(
            messages.keys().eq(english.keys()),
            "Keys differ between locales/{code}.json and en.json"
        );
    }

    let mut rust = String::new();
    for (key, original) in english {
        let args = parameters(original);
        assert!(
            args.iter().copied().eq(0..args.len()),
            "Use consecutive placeholders in {key}"
        );
        let values = translations.each_ref().map(|table| &table[key]);
        for (code, value) in LANGUAGES.iter().zip(values) {
            assert!(!value.trim().is_empty(), "Empty {code}.{key}");
            assert_eq!(
                parameters(value),
                args,
                "Check placeholders in {code}.{key}"
            );
        }
        let params = args
            .iter()
            .map(|n| format!("p{n}: impl std::fmt::Display"))
            .collect::<Vec<_>>()
            .join(", ");
        let result = if args.is_empty() {
            "&'static str"
        } else {
            "String"
        };
        writeln!(
            rust,
            "pub fn {key}({params}) -> {result} {{ match super::current() {{"
        )
        .unwrap();
        for (code, value) in LANGUAGES.iter().zip(values) {
            let variant = code[..1].to_uppercase() + &code[1..];
            write!(rust, "super::Language::{variant} => ").unwrap();
            if args.is_empty() {
                writeln!(rust, "{value:?},").unwrap();
            } else {
                let arguments = args
                    .iter()
                    .map(|n| format!("p{n}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                writeln!(rust, "format!({value:?}, {arguments}),").unwrap();
            }
        }
        rust.push_str("} }\n");
    }
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("messages.rs"), rust).unwrap();
}
